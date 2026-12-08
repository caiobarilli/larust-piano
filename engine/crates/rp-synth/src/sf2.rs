//! Defensive SoundFont 2 (`.sf2`) validation, SHA-256 verification (`sha2`),
//! sidecar lookup, and off-thread loading (`ADR 0011` R06.2).
//!
//! Security model (`unsafe_code = "forbid"`):
//! 1. Hard size ceiling (`MAX_SF2_BYTES = 256 MiB`) enforced via both file
//!    metadata and `Read::take(max + 1)` to defeat TOCTOU/FIFO inputs.
//! 2. Streaming SHA-256 via `sha2` (zero custom cryptography) before parsing.
//! 3. Pure-Rust pre-allocation RIFF/`sfbk` structural validator that checks
//!    chunk alignment, rejects `.sf3`, rejects odd-sized `sdta`/`pdta` chunks
//!    (`sinshu/rustysynth#56`), bounds record counts (`#64`/`#57`), verifies
//!    UTF-8 fixed strings (`binary_reader.rs:115`), and validates `shdr` sample
//!    bounds **before** allocating any waveform PCM buffer.
//! 4. Off-thread loading under `std::panic::catch_unwind` — explicitly noting
//!    that `catch_unwind` handles unwind panics only and **does not** provide
//!    process isolation against OOM aborts, making layers 1–3 mandatory.

use std::fmt;
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// Hard v1 SoundFont size ceiling (`256 MiB`, `ADR 0011` R2-Q3).
pub const MAX_SF2_BYTES: u64 = 256 * 1024 * 1024;
/// Upper bound on records in any single `pdta` table (blocks metadata bombs).
pub const MAX_TABLE_RECORDS: usize = 65_536;
/// Upper bound on any single `INFO` subchunk (blocks `binary_reader.rs:96` OOM).
pub const MAX_INFO_CHUNK_BYTES: usize = 65_536;
/// Default relative sidecar directory beside the desktop executable.
pub const SIDECAR_DIR: &str = "assets/soundfonts";

/// Typed validation and loading errors for `.sf2` files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sf2Error {
    Io(String),
    FileTooLarge {
        actual: u64,
        max: u64,
    },
    Sha256Mismatch {
        expected: String,
        actual: String,
    },
    InvalidRiffHeader,
    UnsupportedSf3,
    TruncatedChunk {
        four_cc: [u8; 4],
    },
    OddSizedChunk {
        four_cc: [u8; 4],
        size: u32,
    },
    MissingRequiredList(&'static str),
    DuplicateChunk([u8; 4]),
    InvalidUtf8String {
        context: &'static str,
    },
    InfoChunkTooLarge {
        four_cc: [u8; 4],
        size: u32,
    },
    InvalidSampleData(&'static str),
    InvalidTableSize {
        table: &'static str,
        size: u32,
    },
    TooManyRecords {
        table: &'static str,
        count: usize,
    },
    InvalidTableIndex {
        table: &'static str,
        detail: &'static str,
    },
    InvalidSampleHeader {
        index: usize,
        detail: &'static str,
    },
    ParserError(String),
    ParserPanicked,
}

impl fmt::Display for Sf2Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "SF2 I/O error: {msg}"),
            Self::FileTooLarge { actual, max } => {
                write!(
                    f,
                    "SF2 file exceeds limit: {actual} bytes > max {max} bytes"
                )
            }
            Self::Sha256Mismatch { expected, actual } => {
                write!(f, "SF2 SHA-256 mismatch: expected {expected}, got {actual}")
            }
            Self::InvalidRiffHeader => write!(f, "invalid RIFF/sfbk header"),
            Self::UnsupportedSf3 => {
                write!(f, "SoundFont 3 (Ogg Vorbis compressed .sf3) is unsupported")
            }
            Self::TruncatedChunk { four_cc } => {
                write!(f, "truncated chunk '{}'", String::from_utf8_lossy(four_cc))
            }
            Self::OddSizedChunk { four_cc, size } => {
                write!(
                    f,
                    "odd-sized chunk '{}' ({size} B) rejected to avoid RIFF pad misalignment",
                    String::from_utf8_lossy(four_cc)
                )
            }
            Self::MissingRequiredList(name) => write!(f, "missing required LIST '{name}'"),
            Self::DuplicateChunk(four_cc) => {
                write!(f, "duplicate chunk '{}'", String::from_utf8_lossy(four_cc))
            }
            Self::InvalidUtf8String { context } => {
                write!(f, "invalid UTF-8 string in SF2 {context}")
            }
            Self::InfoChunkTooLarge { four_cc, size } => {
                write!(
                    f,
                    "INFO subchunk '{}' ({size} B) exceeds {MAX_INFO_CHUNK_BYTES} B limit",
                    String::from_utf8_lossy(four_cc)
                )
            }
            Self::InvalidSampleData(detail) => write!(f, "invalid sdta sample data: {detail}"),
            Self::InvalidTableSize { table, size } => {
                write!(f, "invalid pdta.{table} size ({size} B)")
            }
            Self::TooManyRecords { table, count } => {
                write!(
                    f,
                    "pdta.{table} has {count} records > max {MAX_TABLE_RECORDS}"
                )
            }
            Self::InvalidTableIndex { table, detail } => {
                write!(f, "invalid index in pdta.{table}: {detail}")
            }
            Self::InvalidSampleHeader { index, detail } => {
                write!(f, "invalid pdta.shdr[{index}]: {detail}")
            }
            Self::ParserError(msg) => write!(f, "SoundFont parser error: {msg}"),
            Self::ParserPanicked => write!(f, "SoundFont parser panicked on input"),
        }
    }
}

impl std::error::Error for Sf2Error {}

/// Metadata extracted during pre-allocation RIFF/`sfbk` validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sf2Inspection {
    pub file_size_bytes: u64,
    pub version_major: u16,
    pub version_minor: u16,
    pub bank_name: String,
    pub copyright: String,
    pub sample_count: u64,
    pub preset_count: usize,
    pub instrument_count: usize,
    pub sample_header_count: usize,
}

/// Computes lowercase hex SHA-256 of `bytes` using audited `sha2` (`MIT OR Apache-2.0`).
#[must_use]
pub fn sha256_hex_bytes(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    encode_hex_lower(&digest)
}

/// Streams SHA-256 of `path` using `Read::take(max_bytes + 1)` without loading
/// the file into memory. Rejects files exceeding `max_bytes`.
pub fn sha256_file_bounded(path: &Path, max_bytes: u64) -> Result<(String, u64), Sf2Error> {
    let meta = std::fs::metadata(path).map_err(|e| Sf2Error::Io(e.to_string()))?;
    if meta.len() > max_bytes {
        return Err(Sf2Error::FileTooLarge {
            actual: meta.len(),
            max: max_bytes,
        });
    }

    let file = File::open(path).map_err(|e| Sf2Error::Io(e.to_string()))?;
    let mut limited = file.take(max_bytes.saturating_add(1));
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 64 * 1024];
    let mut total: u64 = 0;

    loop {
        let n = limited
            .read(&mut buf)
            .map_err(|e| Sf2Error::Io(e.to_string()))?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > max_bytes {
            return Err(Sf2Error::FileTooLarge {
                actual: total,
                max: max_bytes,
            });
        }
        hasher.update(&buf[..n]);
    }

    let digest = hasher.finalize();
    Ok((encode_hex_lower(&digest), total))
}

fn encode_hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

fn read_exact_or_err<R: Read>(
    reader: &mut R,
    buf: &mut [u8],
    four_cc: [u8; 4],
) -> Result<(), Sf2Error> {
    reader.read_exact(buf).map_err(|e| {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            Sf2Error::TruncatedChunk { four_cc }
        } else {
            Sf2Error::Io(e.to_string())
        }
    })
}

fn read_u16_le(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn validate_cstr_utf8(raw: &[u8], context: &'static str) -> Result<String, Sf2Error> {
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    let s =
        std::str::from_utf8(&raw[..end]).map_err(|_| Sf2Error::InvalidUtf8String { context })?;
    Ok(s.to_string())
}

/// Validates RIFF/`sfbk` structure, sizes, alignment, UTF-8 strings, and sample
/// header bounds **without** allocating the `smpl` PCM waveform buffer.
pub fn validate_sf2_reader<R: Read + Seek>(
    reader: &mut R,
    file_len: u64,
    max_bytes: u64,
) -> Result<Sf2Inspection, Sf2Error> {
    if file_len > max_bytes {
        return Err(Sf2Error::FileTooLarge {
            actual: file_len,
            max: max_bytes,
        });
    }
    if file_len < 12 {
        return Err(Sf2Error::InvalidRiffHeader);
    }

    reader
        .seek(SeekFrom::Start(0))
        .map_err(|e| Sf2Error::Io(e.to_string()))?;

    let mut header = [0_u8; 12];
    read_exact_or_err(reader, &mut header, *b"RIFF")?;
    if &header[0..4] != b"RIFF" || &header[8..12] != b"sfbk" {
        return Err(Sf2Error::InvalidRiffHeader);
    }
    let riff_size = u64::from(read_u32_le(&header, 4));
    if riff_size < 4 || riff_size.saturating_add(8) > file_len {
        return Err(Sf2Error::TruncatedChunk { four_cc: *b"RIFF" });
    }
    let riff_end = 8 + riff_size;

    let mut saw_info = false;
    let mut saw_sdta = false;
    let mut saw_pdta = false;

    let mut version_major = 0_u16;
    let mut version_minor = 0_u16;
    let mut bank_name = String::new();
    let mut copyright = String::new();
    let mut sample_count: u64 = 0;
    let mut preset_count: usize = 0;
    let mut instrument_count: usize = 0;
    let mut sample_header_count: usize = 0;

    let mut pos: u64 = 12;
    while pos < riff_end {
        if pos + 8 > riff_end {
            return Err(Sf2Error::TruncatedChunk { four_cc: *b"LIST" });
        }
        let mut ch_hdr = [0_u8; 8];
        read_exact_or_err(reader, &mut ch_hdr, *b"LIST")?;
        let chunk_id: [u8; 4] = [ch_hdr[0], ch_hdr[1], ch_hdr[2], ch_hdr[3]];
        let chunk_size = read_u32_le(&ch_hdr, 4);
        let chunk_size_u64 = u64::from(chunk_size);
        let padded = chunk_size_u64 + (chunk_size_u64 & 1);
        let payload_start = pos + 8;
        let payload_end = payload_start.saturating_add(chunk_size_u64);
        if payload_end > riff_end {
            return Err(Sf2Error::TruncatedChunk { four_cc: chunk_id });
        }

        if &chunk_id == b"LIST" {
            if chunk_size_u64 < 4 {
                return Err(Sf2Error::TruncatedChunk { four_cc: *b"LIST" });
            }
            let mut list_type = [0_u8; 4];
            read_exact_or_err(reader, &mut list_type, *b"LIST")?;
            match &list_type {
                b"INFO" => {
                    if saw_info {
                        return Err(Sf2Error::DuplicateChunk(*b"INFO"));
                    }
                    saw_info = true;
                    let info = validate_info_list(reader, payload_start + 4, payload_end)?;
                    version_major = info.0;
                    version_minor = info.1;
                    bank_name = info.2;
                    copyright = info.3;
                }
                b"sdta" => {
                    if saw_sdta {
                        return Err(Sf2Error::DuplicateChunk(*b"sdta"));
                    }
                    saw_sdta = true;
                    sample_count =
                        validate_sdta_list(reader, payload_start + 4, payload_end, max_bytes)?;
                }
                b"pdta" => {
                    if !saw_sdta {
                        return Err(Sf2Error::MissingRequiredList("sdta (must precede pdta)"));
                    }
                    if saw_pdta {
                        return Err(Sf2Error::DuplicateChunk(*b"pdta"));
                    }
                    saw_pdta = true;
                    let pdta =
                        validate_pdta_list(reader, payload_start + 4, payload_end, sample_count)?;
                    preset_count = pdta.0;
                    instrument_count = pdta.1;
                    sample_header_count = pdta.2;
                }
                _ => {
                    reader
                        .seek(SeekFrom::Start(payload_end))
                        .map_err(|e| Sf2Error::Io(e.to_string()))?;
                }
            }
        }

        pos = payload_start.saturating_add(padded).min(riff_end);
        reader
            .seek(SeekFrom::Start(pos))
            .map_err(|e| Sf2Error::Io(e.to_string()))?;
    }

    if !saw_info {
        return Err(Sf2Error::MissingRequiredList("INFO"));
    }
    if !saw_sdta {
        return Err(Sf2Error::MissingRequiredList("sdta"));
    }
    if !saw_pdta {
        return Err(Sf2Error::MissingRequiredList("pdta"));
    }

    Ok(Sf2Inspection {
        file_size_bytes: file_len,
        version_major,
        version_minor,
        bank_name,
        copyright,
        sample_count,
        preset_count,
        instrument_count,
        sample_header_count,
    })
}

fn validate_info_list<R: Read + Seek>(
    reader: &mut R,
    start: u64,
    end: u64,
) -> Result<(u16, u16, String, String), Sf2Error> {
    let mut pos = start;
    let mut version_major = 0_u16;
    let mut version_minor = 0_u16;
    let mut bank_name = String::new();
    let mut copyright = String::new();

    while pos < end {
        if pos + 8 > end {
            return Err(Sf2Error::TruncatedChunk { four_cc: *b"INFO" });
        }
        let mut hdr = [0_u8; 8];
        read_exact_or_err(reader, &mut hdr, *b"INFO")?;
        let id: [u8; 4] = [hdr[0], hdr[1], hdr[2], hdr[3]];
        let size = read_u32_le(&hdr, 4);
        let size_u64 = u64::from(size);
        let payload_start = pos + 8;
        let payload_end = payload_start.saturating_add(size_u64);
        if payload_end > end {
            return Err(Sf2Error::TruncatedChunk { four_cc: id });
        }
        if (size as usize) > MAX_INFO_CHUNK_BYTES {
            return Err(Sf2Error::InfoChunkTooLarge { four_cc: id, size });
        }
        // rustysynth 1.3.8 does not skip RIFF odd pad bytes (#56).
        if !size.is_multiple_of(2) {
            return Err(Sf2Error::OddSizedChunk { four_cc: id, size });
        }

        let mut data = vec![0_u8; size as usize];
        read_exact_or_err(reader, &mut data, id)?;

        match &id {
            b"ifil" => {
                if data.len() != 4 {
                    return Err(Sf2Error::TruncatedChunk { four_cc: id });
                }
                version_major = read_u16_le(&data, 0);
                version_minor = read_u16_le(&data, 2);
                if version_major >= 3 {
                    return Err(Sf2Error::UnsupportedSf3);
                }
            }
            b"INAM" => {
                bank_name = validate_cstr_utf8(&data, "INFO.INAM")?;
            }
            b"ICOP" => {
                copyright = validate_cstr_utf8(&data, "INFO.ICOP")?;
            }
            b"isng" | b"ICMT" | b"IENG" | b"ISFT" | b"ICRD" | b"IPRD" | b"IROM" => {
                let _ = validate_cstr_utf8(&data, "INFO string")?;
            }
            _ => {}
        }

        pos = payload_end;
    }

    Ok((version_major, version_minor, bank_name, copyright))
}

fn validate_sdta_list<R: Read + Seek>(
    reader: &mut R,
    start: u64,
    end: u64,
    max_bytes: u64,
) -> Result<u64, Sf2Error> {
    let mut pos = start;
    let mut smpl_samples: Option<u64> = None;

    while pos < end {
        if pos + 8 > end {
            return Err(Sf2Error::TruncatedChunk { four_cc: *b"sdta" });
        }
        let mut hdr = [0_u8; 8];
        read_exact_or_err(reader, &mut hdr, *b"sdta")?;
        let id: [u8; 4] = [hdr[0], hdr[1], hdr[2], hdr[3]];
        let size = read_u32_le(&hdr, 4);
        let size_u64 = u64::from(size);
        let payload_start = pos + 8;
        let payload_end = payload_start.saturating_add(size_u64);
        if payload_end > end {
            return Err(Sf2Error::TruncatedChunk { four_cc: id });
        }
        if !size.is_multiple_of(2) {
            return Err(Sf2Error::OddSizedChunk { four_cc: id, size });
        }
        if size_u64 > max_bytes {
            return Err(Sf2Error::FileTooLarge {
                actual: size_u64,
                max: max_bytes,
            });
        }

        match &id {
            b"smpl" => {
                if smpl_samples.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                if size_u64 < 4 {
                    return Err(Sf2Error::InvalidSampleData("smpl shorter than 4 bytes"));
                }
                let mut magic = [0_u8; 4];
                read_exact_or_err(reader, &mut magic, id)?;
                if &magic == b"OggS" {
                    return Err(Sf2Error::UnsupportedSf3);
                }
                smpl_samples = Some(size_u64 / 2);
                // Seek past PCM data without allocating waveform memory.
                reader
                    .seek(SeekFrom::Start(payload_end))
                    .map_err(|e| Sf2Error::Io(e.to_string()))?;
            }
            b"sm24" => {
                reader
                    .seek(SeekFrom::Start(payload_end))
                    .map_err(|e| Sf2Error::Io(e.to_string()))?;
            }
            _ => {
                return Err(Sf2Error::InvalidSampleData("unknown chunk in sdta"));
            }
        }

        pos = payload_end;
    }

    smpl_samples.ok_or(Sf2Error::InvalidSampleData("missing smpl chunk"))
}

fn validate_pdta_list<R: Read + Seek>(
    reader: &mut R,
    start: u64,
    end: u64,
    smpl_samples: u64,
) -> Result<(usize, usize, usize), Sf2Error> {
    let mut pos = start;
    let mut phdr: Option<Vec<u8>> = None;
    let mut pbag: Option<Vec<u8>> = None;
    let mut pmod_count: Option<usize> = None;
    let mut pgen_count: Option<usize> = None;
    let mut inst: Option<Vec<u8>> = None;
    let mut ibag: Option<Vec<u8>> = None;
    let mut imod_count: Option<usize> = None;
    let mut igen_count: Option<usize> = None;
    let mut shdr: Option<Vec<u8>> = None;

    while pos < end {
        if pos + 8 > end {
            return Err(Sf2Error::TruncatedChunk { four_cc: *b"pdta" });
        }
        let mut hdr = [0_u8; 8];
        read_exact_or_err(reader, &mut hdr, *b"pdta")?;
        let id: [u8; 4] = [hdr[0], hdr[1], hdr[2], hdr[3]];
        let size = read_u32_le(&hdr, 4);
        let size_u64 = u64::from(size);
        let payload_start = pos + 8;
        let payload_end = payload_start.saturating_add(size_u64);
        if payload_end > end {
            return Err(Sf2Error::TruncatedChunk { four_cc: id });
        }
        if !size.is_multiple_of(2) {
            return Err(Sf2Error::OddSizedChunk { four_cc: id, size });
        }

        let (table_name, rec_size, min_recs): (&'static str, usize, usize) = match &id {
            b"phdr" => ("phdr", 38, 2),
            b"pbag" => ("pbag", 4, 1),
            b"pmod" => ("pmod", 10, 1),
            b"pgen" => ("pgen", 4, 1),
            b"inst" => ("inst", 22, 2),
            b"ibag" => ("ibag", 4, 1),
            b"imod" => ("imod", 10, 1),
            b"igen" => ("igen", 4, 1),
            b"shdr" => ("shdr", 46, 2),
            _ => {
                return Err(Sf2Error::InvalidTableSize {
                    table: "unknown",
                    size,
                });
            }
        };

        let size_usize = size as usize;
        if size_usize == 0 || !size_usize.is_multiple_of(rec_size) {
            return Err(Sf2Error::InvalidTableSize {
                table: table_name,
                size,
            });
        }
        let count = size_usize / rec_size;
        if count < min_recs {
            return Err(Sf2Error::InvalidTableSize {
                table: table_name,
                size,
            });
        }
        if count > MAX_TABLE_RECORDS {
            return Err(Sf2Error::TooManyRecords {
                table: table_name,
                count,
            });
        }

        match &id {
            b"phdr" => {
                if phdr.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                let mut data = vec![0_u8; size_usize];
                read_exact_or_err(reader, &mut data, id)?;
                phdr = Some(data);
            }
            b"pbag" => {
                if pbag.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                let mut data = vec![0_u8; size_usize];
                read_exact_or_err(reader, &mut data, id)?;
                pbag = Some(data);
            }
            b"pmod" => {
                if pmod_count.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                pmod_count = Some(count);
                reader
                    .seek(SeekFrom::Start(payload_end))
                    .map_err(|e| Sf2Error::Io(e.to_string()))?;
            }
            b"pgen" => {
                if pgen_count.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                pgen_count = Some(count);
                reader
                    .seek(SeekFrom::Start(payload_end))
                    .map_err(|e| Sf2Error::Io(e.to_string()))?;
            }
            b"inst" => {
                if inst.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                let mut data = vec![0_u8; size_usize];
                read_exact_or_err(reader, &mut data, id)?;
                inst = Some(data);
            }
            b"ibag" => {
                if ibag.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                let mut data = vec![0_u8; size_usize];
                read_exact_or_err(reader, &mut data, id)?;
                ibag = Some(data);
            }
            b"imod" => {
                if imod_count.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                imod_count = Some(count);
                reader
                    .seek(SeekFrom::Start(payload_end))
                    .map_err(|e| Sf2Error::Io(e.to_string()))?;
            }
            b"igen" => {
                if igen_count.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                igen_count = Some(count);
                reader
                    .seek(SeekFrom::Start(payload_end))
                    .map_err(|e| Sf2Error::Io(e.to_string()))?;
            }
            b"shdr" => {
                if shdr.is_some() {
                    return Err(Sf2Error::DuplicateChunk(id));
                }
                let mut data = vec![0_u8; size_usize];
                read_exact_or_err(reader, &mut data, id)?;
                shdr = Some(data);
            }
            _ => {}
        }

        pos = payload_end;
    }

    let phdr = phdr.ok_or(Sf2Error::MissingRequiredList("pdta.phdr"))?;
    let pbag = pbag.ok_or(Sf2Error::MissingRequiredList("pdta.pbag"))?;
    let _pmod = pmod_count.ok_or(Sf2Error::MissingRequiredList("pdta.pmod"))?;
    let pgen_n = pgen_count.ok_or(Sf2Error::MissingRequiredList("pdta.pgen"))?;
    let inst = inst.ok_or(Sf2Error::MissingRequiredList("pdta.inst"))?;
    let ibag = ibag.ok_or(Sf2Error::MissingRequiredList("pdta.ibag"))?;
    let _imod = imod_count.ok_or(Sf2Error::MissingRequiredList("pdta.imod"))?;
    let igen_n = igen_count.ok_or(Sf2Error::MissingRequiredList("pdta.igen"))?;
    let shdr = shdr.ok_or(Sf2Error::MissingRequiredList("pdta.shdr"))?;

    let pbag_n = pbag.len() / 4;
    let ibag_n = ibag.len() / 4;

    // Validate phdr names and monotonic bag indices.
    let preset_total = phdr.len() / 38;
    let mut prev_bag = 0_usize;
    for i in 0..preset_total {
        let off = i * 38;
        let _ = validate_cstr_utf8(&phdr[off..off + 20], "pdta.phdr name")?;
        let bag_ndx = usize::from(read_u16_le(&phdr, off + 24));
        if bag_ndx < prev_bag || bag_ndx >= pbag_n {
            return Err(Sf2Error::InvalidTableIndex {
                table: "phdr",
                detail: "bag index out of bounds or non-monotonic",
            });
        }
        prev_bag = bag_ndx;
    }

    // Validate pbag monotonic generator indices.
    let mut prev_gen = 0_usize;
    for i in 0..pbag_n {
        let gen_ndx = usize::from(read_u16_le(&pbag, i * 4));
        if gen_ndx < prev_gen || gen_ndx >= pgen_n {
            return Err(Sf2Error::InvalidTableIndex {
                table: "pbag",
                detail: "generator index out of bounds or non-monotonic",
            });
        }
        prev_gen = gen_ndx;
    }

    // Validate inst names and monotonic bag indices.
    let inst_total = inst.len() / 22;
    let mut prev_ibag = 0_usize;
    for i in 0..inst_total {
        let off = i * 22;
        let _ = validate_cstr_utf8(&inst[off..off + 20], "pdta.inst name")?;
        let bag_ndx = usize::from(read_u16_le(&inst, off + 20));
        if bag_ndx < prev_ibag || bag_ndx >= ibag_n {
            return Err(Sf2Error::InvalidTableIndex {
                table: "inst",
                detail: "bag index out of bounds or non-monotonic",
            });
        }
        prev_ibag = bag_ndx;
    }

    // Validate ibag monotonic generator indices.
    let mut prev_igen = 0_usize;
    for i in 0..ibag_n {
        let gen_ndx = usize::from(read_u16_le(&ibag, i * 4));
        if gen_ndx < prev_igen || gen_ndx >= igen_n {
            return Err(Sf2Error::InvalidTableIndex {
                table: "ibag",
                detail: "generator index out of bounds or non-monotonic",
            });
        }
        prev_igen = gen_ndx;
    }

    // Validate shdr names, sample rates, and waveform bounds (excluding terminal EOS).
    let shdr_total = shdr.len() / 46;
    for i in 0..(shdr_total - 1) {
        let off = i * 46;
        let _ = validate_cstr_utf8(&shdr[off..off + 20], "pdta.shdr name")?;
        let s_start = u64::from(read_u32_le(&shdr, off + 20));
        let s_end = u64::from(read_u32_le(&shdr, off + 24));
        let loop_start = u64::from(read_u32_le(&shdr, off + 28));
        let loop_end = u64::from(read_u32_le(&shdr, off + 32));
        let sample_rate = read_u32_le(&shdr, off + 36);
        let sample_type = read_u16_le(&shdr, off + 44);

        // SF3 Ogg Vorbis compressed sample flag bit (0x0010).
        if (sample_type & 0x0010) != 0 {
            return Err(Sf2Error::UnsupportedSf3);
        }
        if sample_rate == 0 {
            return Err(Sf2Error::InvalidSampleHeader {
                index: i,
                detail: "sample_rate is zero",
            });
        }
        if s_end <= s_start || s_end >= smpl_samples {
            return Err(Sf2Error::InvalidSampleHeader {
                index: i,
                detail: "start/end out of smpl bounds",
            });
        }
        if loop_start >= smpl_samples || loop_end >= smpl_samples {
            return Err(Sf2Error::InvalidSampleHeader {
                index: i,
                detail: "loop points out of smpl bounds",
            });
        }
    }
    // Validate terminal EOS name UTF-8 too.
    let eos_off = (shdr_total - 1) * 46;
    let _ = validate_cstr_utf8(&shdr[eos_off..eos_off + 20], "pdta.shdr EOS")?;

    Ok((preset_total - 1, inst_total - 1, shdr_total - 1))
}

/// Resolves a sidecar `.sf2` path completely offline:
/// 1. Explicit CLI/user path if provided and existing;
/// 2. `<exe_dir>/assets/soundfonts/<filename>`;
/// 3. `<cwd>/assets/soundfonts/<filename>`.
#[must_use]
pub fn resolve_sidecar_soundfont(explicit: Option<&Path>, filename: &str) -> Option<PathBuf> {
    if let Some(path) = explicit {
        return path.is_file().then(|| path.to_path_buf());
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        let candidate = exe_dir.join(SIDECAR_DIR).join(filename);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join(SIDECAR_DIR).join(filename);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Validates size, optional SHA-256, and RIFF/`sfbk` structure of `path` on disk
/// using a single open file handle to prevent path-swap TOCTOU races.
pub fn validate_sf2_file(
    path: &Path,
    expected_sha256: Option<&str>,
    max_bytes: u64,
) -> Result<(Sf2Inspection, String), Sf2Error> {
    let mut file = File::open(path).map_err(|e| Sf2Error::Io(e.to_string()))?;
    validate_open_sf2_file(&mut file, expected_sha256, max_bytes)
}

fn validate_open_sf2_file(
    file: &mut File,
    expected_sha256: Option<&str>,
    max_bytes: u64,
) -> Result<(Sf2Inspection, String), Sf2Error> {
    let meta = file.metadata().map_err(|e| Sf2Error::Io(e.to_string()))?;
    if meta.len() > max_bytes {
        return Err(Sf2Error::FileTooLarge {
            actual: meta.len(),
            max: max_bytes,
        });
    }

    file.seek(SeekFrom::Start(0))
        .map_err(|e| Sf2Error::Io(e.to_string()))?;
    let mut limited = (&*file).take(max_bytes.saturating_add(1));
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 64 * 1024];
    let mut actual_len: u64 = 0;

    loop {
        let n = limited
            .read(&mut buf)
            .map_err(|e| Sf2Error::Io(e.to_string()))?;
        if n == 0 {
            break;
        }
        actual_len = actual_len.saturating_add(n as u64);
        if actual_len > max_bytes {
            return Err(Sf2Error::FileTooLarge {
                actual: actual_len,
                max: max_bytes,
            });
        }
        hasher.update(&buf[..n]);
    }
    let actual_sha256 = encode_hex_lower(&hasher.finalize());

    if let Some(expected) = expected_sha256
        && !actual_sha256.eq_ignore_ascii_case(expected)
    {
        return Err(Sf2Error::Sha256Mismatch {
            expected: expected.to_ascii_lowercase(),
            actual: actual_sha256,
        });
    }

    file.seek(SeekFrom::Start(0))
        .map_err(|e| Sf2Error::Io(e.to_string()))?;
    let mut reader = BufReader::new(&*file);
    let inspection = validate_sf2_reader(&mut reader, actual_len, max_bytes)?;
    Ok((inspection, actual_sha256))
}

#[cfg(feature = "rustysynth")]
pub mod loader {
    use std::fs::File;
    use std::io::{BufReader, Read, Seek, SeekFrom};
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::mpsc::{self, Receiver, TryRecvError};
    use std::thread;

    use rustysynth::SoundFont;

    use super::{Sf2Error, Sf2Inspection, validate_open_sf2_file};

    /// Validated SoundFont ready to instantiate a `RustySynthEngine`.
    pub struct ValidatedSoundFont {
        pub sound_font: Arc<SoundFont>,
        pub inspection: Sf2Inspection,
        pub sha256: String,
    }

    /// Runs all pre-allocation validation layers, then parses with `rustysynth`
    /// under `catch_unwind` from the same open file handle (bounded by `Read::take`).
    ///
    /// Security caveat (`ADR 0011` Q4): `catch_unwind` catches Rust unwind
    /// panics only and is **not** OS process isolation against OOM aborts;
    /// `validate_open_sf2_file` (size cap + `Read::take` + RIFF/`sfbk` validation)
    /// MUST always execute before calling `SoundFont::new`.
    pub fn load_validated_soundfont(
        path: &Path,
        expected_sha256: Option<&str>,
        max_bytes: u64,
    ) -> Result<ValidatedSoundFont, Sf2Error> {
        let mut file = File::open(path).map_err(|e| Sf2Error::Io(e.to_string()))?;
        let (inspection, sha256) = validate_open_sf2_file(&mut file, expected_sha256, max_bytes)?;
        file.seek(SeekFrom::Start(0))
            .map_err(|e| Sf2Error::Io(e.to_string()))?;
        let mut reader = BufReader::new((&file).take(inspection.file_size_bytes));

        let parsed = catch_unwind(AssertUnwindSafe(|| SoundFont::new(&mut reader)))
            .map_err(|_| Sf2Error::ParserPanicked)?
            .map_err(|e| Sf2Error::ParserError(e.to_string()))?;

        Ok(ValidatedSoundFont {
            sound_font: Arc::new(parsed),
            inspection,
            sha256,
        })
    }

    /// Non-blocking handle for background SoundFont loading on app startup so
    /// the UI remains responsive at 60 fps (`NullSynth` active until ready).
    pub struct AsyncSoundFontLoad {
        rx: Receiver<Result<ValidatedSoundFont, Sf2Error>>,
    }

    impl AsyncSoundFontLoad {
        /// Spawns a dedicated worker thread to validate and load `path`.
        #[must_use]
        pub fn spawn(path: PathBuf, expected_sha256: Option<String>, max_bytes: u64) -> Self {
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                let outcome =
                    load_validated_soundfont(&path, expected_sha256.as_deref(), max_bytes);
                if tx.send(outcome).is_err() {
                    // Receiver was dropped before background load completed; discard cleanly.
                }
            });
            Self { rx }
        }

        /// Polls without blocking; returns `Some(Result)` once loading finishes.
        pub fn try_take(&self) -> Option<Result<ValidatedSoundFont, Sf2Error>> {
            match self.rx.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(Err(Sf2Error::ParserPanicked)),
            }
        }
    }
}
