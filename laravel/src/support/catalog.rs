pub const CATALOG_DISK: &str = "catalog";
pub const MAX_MIDI_BYTES: usize = 1_048_576;
pub const ALLOWED_LICENSES: &[&str] = &["CC0-1.0", "PDM-1.0"];
pub const ALLOWED_STATUSES: &[&str] = &["draft", "published", "archived"];
pub const MIN_DIFFICULTY_TIER: i16 = 1;
pub const MAX_DIFFICULTY_TIER: i16 = 5;

pub fn is_allowed_license(spdx: &str) -> bool {
    ALLOWED_LICENSES.contains(&spdx)
}

pub fn is_valid_sha256_hex(value: &str) -> bool {
    if value.len() != 64 {
        return false;
    }

    for byte in value.bytes() {
        if !byte.is_ascii_hexdigit() || byte.is_ascii_uppercase() {
            return false;
        }
    }

    true
}

pub fn is_safe_storage_key(key: &str) -> bool {
    if key.is_empty() || key.starts_with('/') {
        return false;
    }
    if key.contains('\\') || key.contains(':') || key.contains('\0') {
        return false;
    }

    key.split('/')
        .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

pub fn has_valid_smf_header(bytes: &[u8]) -> bool {
    if bytes.len() < 14 || &bytes[0..4] != b"MThd" {
        return false;
    }

    let header_len = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    if header_len != 6 {
        return false;
    }

    let format = u16::from_be_bytes([bytes[8], bytes[9]]);
    let track_count = u16::from_be_bytes([bytes[10], bytes[11]]);
    let division = u16::from_be_bytes([bytes[12], bytes[13]]);

    matches!(format, 0 | 1) && track_count > 0 && division > 0
}

pub fn matches_etag_header(header_value: Option<&str>, expected_etag: &str) -> bool {
    let Some(raw) = header_value else {
        return false;
    };

    raw.split(',').any(|candidate| {
        let trimmed = candidate.trim();
        let weak_match = trimmed.strip_prefix("W/") == Some(expected_etag);
        trimmed == "*" || trimmed == expected_etag || weak_match
    })
}
