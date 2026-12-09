//! M1/R04 + M2/R06 — Free Play: 88-key visual + real-time SoundFont 2 audio.
//! DEC-01 (egui/eframe + wgpu), DEC-05 labels (English), ADR 0011 (R06.3):
//! explicit multi-device MIDI selection (no "MPK" hardcode), `AudioOutput`,
//! SPSC -> `RustySynthEngine` with async background SF2 loading.

use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use eframe::egui::{self, Align2, Color32, FontId, Rect, Stroke};
use rp_core::{MidiEvent, MidiMessage, MonotonicClock, PianoState};
use rp_midi::spsc::{self, SpscProducer};
use rp_midi::{MidiBackend, MidiPortInfo, MidirBackend};
use rp_render::{ActiveNotes, KeyboardLayout, is_black, note_name_english};
use rp_synth::{
    AsyncSoundFontLoad, AudioOutput, AudioOutputConfig, AudioTelemetry, CpalAudioOutput,
    MAX_SF2_BYTES, NullAudioOutput, NullSynth, RustySynthConfig, RustySynthEngine,
};

const SPSC_CAPACITY: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
struct CliOptions {
    check_gpu: bool,
    list_midi: bool,
    no_audio: bool,
    diag_baseline: bool,
    midi_port: Option<String>,
    soundfont: Option<PathBuf>,
}

fn parse_cli_args(args: &[String]) -> Result<CliOptions, String> {
    let mut opts = CliOptions {
        check_gpu: false,
        list_midi: false,
        no_audio: false,
        diag_baseline: false,
        midi_port: None,
        soundfont: None,
    };

    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--check-gpu" => opts.check_gpu = true,
            "--list-midi" => opts.list_midi = true,
            "--no-audio" => opts.no_audio = true,
            "--diag-baseline" => opts.diag_baseline = true,
            "--midi-port" => {
                idx += 1;
                let value = args
                    .get(idx)
                    .ok_or_else(|| "--midi-port requires a port ID or name".to_string())?;
                opts.midi_port = Some(value.clone());
            }
            "--soundfont" => {
                idx += 1;
                let value = args
                    .get(idx)
                    .ok_or_else(|| "--soundfont requires a .sf2 file path".to_string())?;
                opts.soundfont = Some(PathBuf::from(value));
            }
            other if other.starts_with("--midi-port=") => {
                opts.midi_port = Some(other["--midi-port=".len()..].to_string());
            }
            other if other.starts_with("--soundfont=") => {
                opts.soundfont = Some(PathBuf::from(&other["--soundfont=".len()..]));
            }
            _ => {}
        }
        idx += 1;
    }

    Ok(opts)
}

fn select_midi_port<'a>(
    ports: &'a [MidiPortInfo],
    requested: Option<&str>,
) -> Result<&'a MidiPortInfo, String> {
    if ports.is_empty() {
        return Err("No MIDI input ports found.".to_string());
    }
    let Some(query) = requested else {
        return Ok(&ports[0]);
    };

    if let Some(exact_id) = ports.iter().find(|p| p.id == query) {
        return Ok(exact_id);
    }
    if let Some(exact_name) = ports.iter().find(|p| p.name == query) {
        return Ok(exact_name);
    }
    let query_lower = query.to_ascii_lowercase();
    ports
        .iter()
        .find(|p| p.name.to_ascii_lowercase().contains(&query_lower))
        .ok_or_else(|| format!("MIDI input port '{query}' not found"))
}

struct MidiReaderHandle {
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<Option<SpscProducer>>>,
}

impl MidiReaderHandle {
    fn spawn(
        port_id: String,
        tx_ui: mpsc::Sender<Vec<MidiEvent>>,
        producer: SpscProducer,
        clock: MonotonicClock,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let join = thread::spawn(move || {
            let mut backend = MidirBackend::new(clock);
            if let Err(e) = backend.open_input(&port_id) {
                eprintln!("failed to open MIDI port '{port_id}': {e}");
                return Some(producer);
            }
            while !stop_bg.load(Ordering::Acquire) {
                match backend.drain_events() {
                    Ok(events) if !events.is_empty() => {
                        for event in &events {
                            let _ = producer.push(*event);
                        }
                        if tx_ui.send(events).is_err() {
                            break;
                        }
                    }
                    Ok(_) => {}
                    Err(_) => break,
                }
                thread::sleep(Duration::from_micros(500));
            }
            let _ = backend.close_input();
            Some(producer)
        });

        Self {
            stop,
            join: Some(join),
        }
    }

    fn shutdown(&mut self) -> Option<SpscProducer> {
        self.stop.store(true, Ordering::Release);
        if let Some(join) = self.join.take() {
            return join.join().ok().flatten();
        }
        None
    }
}

impl Drop for MidiReaderHandle {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

enum Sf2Status {
    None,
    Loading(String),
    Loaded(String),
    Error(String),
}

impl Sf2Status {
    fn label(&self) -> String {
        match self {
            Self::None => "NullSynth (silent)".to_string(),
            Self::Loading(name) => format!("Loading {name}..."),
            Self::Loaded(name) => name.clone(),
            Self::Error(err) => format!("SF2 error: {err}"),
        }
    }
}

struct FreePlayApp {
    layout: KeyboardLayout,
    active: ActiveNotes,
    piano: PianoState,
    ports: Vec<MidiPortInfo>,
    selected_port_idx: usize,
    midi_reader: Option<MidiReaderHandle>,
    clock: MonotonicClock,
    tx_ui: mpsc::Sender<Vec<MidiEvent>>,
    rx_ui: mpsc::Receiver<Vec<MidiEvent>>,
    audio_output: Box<dyn AudioOutput>,
    telemetry: Option<Arc<AudioTelemetry>>,
    sf2_loader: Option<AsyncSoundFontLoad>,
    sf2_status: Sf2Status,
    last_note: Option<String>,
}

impl Drop for FreePlayApp {
    fn drop(&mut self) {
        if let Some(ref telemetry) = self.telemetry {
            println!(
                "\n{}",
                telemetry
                    .snapshot()
                    .format_markdown("rp-freeplay live session")
            );
        }
    }
}

/// Headless smoke test: builds a wgpu Instance and lists available adapters.
/// Catches "no backend feature enabled" misconfiguration on any platform
/// (CI-runnable; does not require a GPU or display to succeed).
fn check_gpu() -> Result<(), String> {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    let adapters: Vec<_> = instance
        .enumerate_adapters(wgpu::Backends::all())
        .into_iter()
        .collect();
    println!("wgpu adapters available: {}", adapters.len());
    for (i, a) in adapters.iter().enumerate() {
        let info = a.get_info();
        println!("| {} | {} | {:?} |", i, info.name, info.backend);
    }
    if adapters.is_empty() {
        println!("No GPU adapter found (software/headless environment).");
    }
    Ok(())
}

fn open_audio_output(
    no_audio: bool,
    consumer: rp_midi::spsc::SpscConsumer,
    telemetry: Option<Arc<AudioTelemetry>>,
) -> Box<dyn AudioOutput> {
    if no_audio {
        return Box::new(NullAudioOutput::new(
            consumer,
            Box::new(NullSynth::new(48_000)),
        ));
    }
    let opened = match telemetry {
        Some(tel) => CpalAudioOutput::open_default_with_telemetry(
            consumer,
            Box::new(NullSynth::new(48_000)),
            AudioOutputConfig::default(),
            tel,
        ),
        None => CpalAudioOutput::open_default(
            consumer,
            Box::new(NullSynth::new(48_000)),
            AudioOutputConfig::default(),
        ),
    };
    match opened {
        Ok(cpal_out) => {
            let info = cpal_out.device_info();
            println!(
                "Audio output: {} ({} Hz, {} ch)",
                info.name, info.sample_rate, info.channels
            );
            Box::new(cpal_out)
        }
        Err(err) => {
            eprintln!(
                "Audio output unavailable ({err}); falling back to headless NullAudioOutput."
            );
            let (_prod, fallback_consumer) = spsc::new(SPSC_CAPACITY).expect("valid SPSC capacity");
            Box::new(NullAudioOutput::new(
                fallback_consumer,
                Box::new(NullSynth::new(48_000)),
            ))
        }
    }
}

fn main() -> eframe::Result {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_cli_args(&raw_args) {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("Argument error: {err}");
            std::process::exit(2);
        }
    };

    if opts.check_gpu {
        if let Err(e) = check_gpu() {
            eprintln!("GPU smoke test failed: {e}");
            std::process::exit(2);
        }
        return Ok(());
    }

    let ports = {
        let backend = MidirBackend::new(MonotonicClock::new());
        match backend.list_input_ports() {
            Ok(ports) => ports,
            Err(e) => {
                eprintln!("failed to list MIDI ports: {e}");
                return Ok(());
            }
        }
    };

    if opts.list_midi {
        println!("MIDI input ports ({}):", ports.len());
        for port in &ports {
            println!("  [{}] {}", port.id, port.name);
        }
        return Ok(());
    }

    if ports.is_empty() {
        eprintln!("No MIDI input ports found. Connect a controller and retry.");
        return Ok(());
    }

    let chosen = match select_midi_port(&ports, opts.midi_port.as_deref()) {
        Ok(port) => port,
        Err(err) => {
            eprintln!("{err}");
            for port in &ports {
                eprintln!("  available [{}]: {}", port.id, port.name);
            }
            return Ok(());
        }
    };
    let selected_port_idx = ports.iter().position(|p| p.id == chosen.id).unwrap_or(0);
    println!("Using MIDI input: [{}] {}", chosen.id, chosen.name);

    let clock = MonotonicClock::new();
    let telemetry = opts
        .diag_baseline
        .then(|| AudioTelemetry::new(clock.clone(), 48_000, 2));
    let (spsc_producer, spsc_consumer) = spsc::new(SPSC_CAPACITY).expect("valid SPSC capacity");
    let audio_output = open_audio_output(opts.no_audio, spsc_consumer, telemetry.clone());
    let (tx_ui, rx_ui) = mpsc::channel();
    let midi_reader = Some(MidiReaderHandle::spawn(
        chosen.id.clone(),
        tx_ui.clone(),
        spsc_producer,
        clock.clone(),
    ));

    let (sf2_loader, sf2_status) = if let Some(sf2_path) = opts.soundfont {
        let label = sf2_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("custom.sf2")
            .to_string();
        let loader = AsyncSoundFontLoad::spawn(sf2_path, None, MAX_SF2_BYTES);
        (Some(loader), Sf2Status::Loading(label))
    } else {
        (None, Sf2Status::None)
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 280.0])
            .with_title("La Rust Piano — Free Play (M2)"),
        ..Default::default()
    };

    eframe::run_native(
        "La Rust Piano Free Play",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(FreePlayApp {
                layout: KeyboardLayout::full_88(),
                active: ActiveNotes::default(),
                piano: PianoState::new(),
                ports,
                selected_port_idx,
                midi_reader,
                clock,
                tx_ui,
                rx_ui,
                audio_output,
                telemetry,
                sf2_loader,
                sf2_status,
                last_note: None,
            }))
        }),
    )
}

impl FreePlayApp {
    fn poll_sf2_loader(&mut self) {
        let Some(loader) = self.sf2_loader.as_ref() else {
            return;
        };
        let Some(result) = loader.try_take() else {
            return;
        };
        self.sf2_loader = None;
        match result {
            Ok(validated) => {
                let sample_rate = self.audio_output.device_info().sample_rate;
                let config = RustySynthConfig::new(sample_rate);
                match RustySynthEngine::from_soundfont(Arc::clone(&validated.sound_font), config) {
                    Ok(engine) => {
                        if let Err(err) = self.audio_output.swap_engine(Box::new(engine)) {
                            self.sf2_status = Sf2Status::Error(err.to_string());
                        } else {
                            let name = if validated.inspection.bank_name.is_empty() {
                                "SoundFont 2".to_string()
                            } else {
                                validated.inspection.bank_name
                            };
                            self.sf2_status = Sf2Status::Loaded(name);
                        }
                    }
                    Err(err) => {
                        self.sf2_status = Sf2Status::Error(err.to_string());
                    }
                }
            }
            Err(err) => {
                self.sf2_status = Sf2Status::Error(err.to_string());
            }
        }
    }

    fn switch_midi_port(&mut self, new_idx: usize) {
        if new_idx == self.selected_port_idx || new_idx >= self.ports.len() {
            return;
        }
        let Some(mut reader) = self.midi_reader.take() else {
            return;
        };
        let Some(producer) = reader.shutdown() else {
            return;
        };
        self.piano = PianoState::new();
        self.active = ActiveNotes::default();
        self.selected_port_idx = new_idx;
        let port = &self.ports[new_idx];
        self.midi_reader = Some(MidiReaderHandle::spawn(
            port.id.clone(),
            self.tx_ui.clone(),
            producer,
            self.clock.clone(),
        ));
    }
}

impl eframe::App for FreePlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_sf2_loader();

        while let Ok(events) = self.rx_ui.try_recv() {
            for mut event in events {
                event.message = event.message.normalize();
                self.piano.apply_event(event);
                match event.message {
                    MidiMessage::NoteOn { note, .. } => {
                        self.active.press(note.as_u8());
                        self.last_note = Some(note_name_english(note.as_u8()));
                    }
                    MidiMessage::NoteOff { note, .. } => {
                        self.active.release(note.as_u8());
                    }
                    MidiMessage::ControlChange { .. }
                    | MidiMessage::ProgramChange { .. }
                    | MidiMessage::PitchBend { .. } => {}
                }
            }
        }

        egui::TopBottomPanel::top("freeplay_toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("MIDI:");
                let mut next_idx = self.selected_port_idx;
                let current_name = self
                    .ports
                    .get(self.selected_port_idx)
                    .map_or("(none)", |p| p.name.as_str());
                egui::ComboBox::from_id_salt("midi_port_selector")
                    .selected_text(current_name)
                    .show_ui(ui, |ui| {
                        for (idx, port) in self.ports.iter().enumerate() {
                            ui.selectable_value(&mut next_idx, idx, &port.name);
                        }
                    });
                if next_idx != self.selected_port_idx {
                    self.switch_midi_port(next_idx);
                }

                ui.separator();
                let info = self.audio_output.device_info();
                ui.label(format!(
                    "Audio: {} @ {} Hz | SF2: {} | sounding: {} | last: {}",
                    info.name,
                    info.sample_rate,
                    self.sf2_status.label(),
                    self.piano.sounding_notes().len(),
                    self.last_note.as_deref().unwrap_or("-"),
                ));
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = ui.available_rect_before_wrap();
            let kb_w = f64::from(rect.width());
            let kb_h = f64::from(rect.height()) * 0.90;
            let kb_origin_y = f64::from(rect.min.y) + 8.0;
            let painter = ui.painter();
            let total = kb_w;

            // White keys first, black keys on top.
            for note in self.layout.low()..=self.layout.high() {
                if is_black(note) {
                    continue;
                }
                if let Some(r) = self.layout.key_rect(note, total, kb_h) {
                    let screen = Rect::from_min_size(
                        egui::pos2(
                            (f64::from(rect.left()) + r.x) as f32,
                            (kb_origin_y + r.y) as f32,
                        ),
                        egui::vec2(r.w as f32, r.h as f32),
                    );
                    let pressed = self.active.is_active(note);
                    painter.rect_filled(
                        screen,
                        2.0,
                        if pressed {
                            Color32::from_rgb(255, 170, 40)
                        } else {
                            Color32::WHITE
                        },
                    );
                    painter.rect_stroke(
                        screen,
                        0.0,
                        Stroke::new(1.0_f32, Color32::from_rgb(40, 40, 40)),
                        egui::StrokeKind::Inside,
                    );
                    if note % 12 == 0 {
                        painter.text(
                            egui::pos2(screen.center().x, screen.bottom() - 6.0),
                            Align2::CENTER_BOTTOM,
                            note_name_english(note),
                            FontId::proportional(10.0),
                            Color32::from_rgb(120, 120, 120),
                        );
                    }
                }
            }
            for note in self.layout.low()..=self.layout.high() {
                if !is_black(note) {
                    continue;
                }
                if let Some(r) = self.layout.key_rect(note, total, kb_h) {
                    let screen = Rect::from_min_size(
                        egui::pos2(
                            (f64::from(rect.left()) + r.x) as f32,
                            (kb_origin_y + r.y) as f32,
                        ),
                        egui::vec2(r.w as f32, r.h as f32),
                    );
                    let pressed = self.active.is_active(note);
                    painter.rect_filled(
                        screen,
                        2.0,
                        if pressed {
                            Color32::from_rgb(255, 170, 40)
                        } else {
                            Color32::from_rgb(35, 35, 35)
                        },
                    );
                }
            }
        });

        // ~120 Hz repaint ceiling keeps event latency well under one frame.
        ctx.request_repaint_after(Duration::from_millis(8));
    }
}

#[cfg(test)]
mod tests {
    use rp_midi::MidiPortInfo;

    use super::{parse_cli_args, select_midi_port};

    #[test]
    fn select_midi_port_defaults_to_first_without_mpk_bias() {
        let ports = vec![
            MidiPortInfo {
                id: "0".to_string(),
                name: "CASIO USB-MIDI".to_string(),
            },
            MidiPortInfo {
                id: "1".to_string(),
                name: "MPK Mini Mk II".to_string(),
            },
        ];

        let chosen = select_midi_port(&ports, None).expect("first port must be selected");
        assert_eq!(chosen.id, "0");
        assert_eq!(chosen.name, "CASIO USB-MIDI");

        let explicit = select_midi_port(&ports, Some("MPK")).expect("explicit match");
        assert_eq!(explicit.id, "1");

        let by_id = select_midi_port(&ports, Some("0")).expect("exact id match");
        assert_eq!(by_id.name, "CASIO USB-MIDI");
    }

    #[test]
    fn parse_cli_args_handles_port_soundfont_and_flags() {
        let args = vec![
            "--midi-port".to_string(),
            "CASIO".to_string(),
            "--soundfont=assets/soundfonts/FluidR3_GM.sf2".to_string(),
            "--no-audio".to_string(),
        ];
        let parsed = parse_cli_args(&args).expect("args must parse");
        assert_eq!(parsed.midi_port.as_deref(), Some("CASIO"));
        assert_eq!(
            parsed
                .soundfont
                .as_ref()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str()),
            Some("FluidR3_GM.sf2")
        );
        assert!(parsed.no_audio);
    }
}
