//! M1/R04 + M2/R06 + ADR 0012 Inc. 2 — Free Play: 88-key visual + real-time SoundFont 2 audio.
//!
//! Architecture (`ADR 0006`, `ADR 0008`, `ADR 0011`, `ADR 0012` Inc. 2):
//! - Opens cleanly without any physical MIDI device connected (virtual keyboard mode).
//! - Direct `midir` callback -> wait-free `SpscProducer` (`DEFAULT_CAPACITY = 2048`),
//!   eliminating the `500 us` polling thread and intermediate `mpsc` before audio.
//! - Dual SPSC rings (`midi` + `ui`) merged on one channel via `NoteSourceMask`
//!   (`BIT_MIDI | BIT_MOUSE`) with persistent producer ownership and lossless fallback.
//! - Mouse click & glissando via pure `KeyboardLayout::hit_test` (black-key priority,
//!   vertical Y -> velocity `1..=127`, guaranteed `NoteOff` on release/leave/blur).
//! - Accessible velocity feedback via `PianoState` (color + proportional intensity bar
//!   + numeric readout) and event-driven repaint (zero idle 120 Hz GPU burn).
//! - Preserves Increment 1 `--diag-baseline` wait-free `AudioTelemetry`.

use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use eframe::egui::{self, Align2, Color32, FontId, Rect, Stroke};
use rp_core::{
    Channel, Clock, ControlValue, MAX_VELOCITY_FLOOR, MidiEvent, MidiMessage, MonotonicClock, Note,
    Pedal, PianoState, SharedVelocityConfig, Velocity, VelocityConfig, VelocityCurve,
};
use rp_midi::spsc::{self, SpscConsumer, SpscProducer};
use rp_midi::{MidiPortInfo, MidirDirectInput};
use rp_render::{KeyboardLayout, is_black, note_name_english};
use rp_synth::{
    AsyncSoundFontLoad, AudioOutput, AudioOutputConfig, AudioTelemetry, CpalAudioOutput,
    MAX_GAIN_DB, MAX_SF2_BYTES, MIN_GAIN_DB, MasterGainControl, NullAudioOutput, NullSynth,
    RustySynthConfig, RustySynthEngine, format_db, linear_to_db, resolve_sidecar_soundfont,
};

const SPSC_CAPACITY: usize = spsc::DEFAULT_CAPACITY;
const UI_EVENT_CHANNEL_CAPACITY: usize = 2048;
const SIDECAR_CANDIDATES: [&str; 2] = ["MuseScore_General.sf2", "FluidR3_GM.sf2"];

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

fn resolve_initial_soundfont(explicit: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(path) = explicit {
        return Some(path);
    }
    for filename in SIDECAR_CANDIDATES {
        if let Some(found) = resolve_sidecar_soundfont(None, filename) {
            return Some(found);
        }
    }
    None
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
    piano: PianoState,
    ports: Vec<MidiPortInfo>,
    selected_port_idx: Option<usize>,
    midi_connection: Option<MidirDirectInput>,
    /// Persistent ownership of the MIDI ring producer whenever no port is open.
    midi_producer_parked: Option<SpscProducer>,
    /// Dedicated UI -> Audio SPSC producer for virtual mouse keys and port-switch recovery.
    ui_producer: SpscProducer,
    recovery_epoch: u64,
    clock: MonotonicClock,
    tx_ui: mpsc::SyncSender<(u64, MidiEvent)>,
    rx_ui: mpsc::Receiver<(u64, MidiEvent)>,
    wake_ui: Arc<dyn Fn() + Send + Sync>,
    audio_output: Box<dyn AudioOutput>,
    gain_control: Arc<MasterGainControl>,
    gain_db: f32,
    last_peak_linear: f32,
    velocity_cfg: VelocityConfig,
    shared_velocity_cfg: Arc<SharedVelocityConfig>,
    telemetry: Option<Arc<AudioTelemetry>>,
    sf2_loader: Option<AsyncSoundFontLoad>,
    sf2_status: Sf2Status,
    mouse_note: Option<u8>,
    last_note: Option<(String, u8)>,
    midi_status_note: Option<String>,
}

impl Drop for FreePlayApp {
    fn drop(&mut self) {
        if let Some(conn) = self.midi_connection.take() {
            self.midi_producer_parked = Some(conn.close());
        }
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
fn check_gpu() -> Result<(), String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let mut fut = std::pin::pin!(instance.enumerate_adapters(wgpu::Backends::all()));
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    let adapters = loop {
        match fut.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(adapters) => break adapters,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    };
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

fn open_audio_output_dual(
    no_audio: bool,
    midi_consumer: SpscConsumer,
    ui_consumer: SpscConsumer,
    gain_control: Arc<MasterGainControl>,
    velocity_config: Arc<SharedVelocityConfig>,
    telemetry: Option<Arc<AudioTelemetry>>,
) -> Box<dyn AudioOutput> {
    if no_audio {
        return Box::new(NullAudioOutput::new_dual(
            midi_consumer,
            ui_consumer,
            Box::new(NullSynth::new(48_000)),
        ));
    }
    match CpalAudioOutput::open_default_dual_with_controls(
        midi_consumer,
        ui_consumer,
        Box::new(NullSynth::new(48_000)),
        AudioOutputConfig::default(),
        Some(gain_control),
        Some(velocity_config),
        telemetry,
    ) {
        Ok(cpal_out) => {
            let info = cpal_out.device_info();
            println!(
                "Audio output: {} ({} Hz, {} ch)",
                info.name, info.sample_rate, info.channels
            );
            Box::new(cpal_out)
        }
        Err((err, returned_midi_consumer, returned_ui_consumer)) => {
            eprintln!(
                "Audio output unavailable ({err}); falling back to headless NullAudioOutput \
                 (preserving live SPSC consumers)."
            );
            Box::new(NullAudioOutput::new_dual(
                returned_midi_consumer,
                returned_ui_consumer,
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

    let ports = match MidirDirectInput::list_input_ports() {
        Ok(ports) => ports,
        Err(e) => {
            eprintln!("Warning: failed to enumerate MIDI ports ({e}); starting in virtual mode.");
            Vec::new()
        }
    };

    if opts.list_midi {
        println!("MIDI input ports ({}):", ports.len());
        for port in &ports {
            println!("  [{}] {}", port.id, port.name);
        }
        return Ok(());
    }

    let (initial_port_idx, initial_status_note) = if ports.is_empty() {
        println!("No MIDI input ports found; starting in virtual keyboard mode.");
        (None, Some("Virtual keyboard (no MIDI device)".to_string()))
    } else {
        match select_midi_port(&ports, opts.midi_port.as_deref()) {
            Ok(port) => {
                let idx = ports.iter().position(|p| p.id == port.id).unwrap_or(0);
                println!("Using MIDI input: [{}] {}", port.id, port.name);
                (Some(idx), None)
            }
            Err(err) => {
                eprintln!("{err}; starting in virtual keyboard mode.");
                for port in &ports {
                    eprintln!("  available [{}]: {}", port.id, port.name);
                }
                (None, Some(err))
            }
        }
    };

    let clock = MonotonicClock::new();
    let gain_control = MasterGainControl::new();
    let shared_velocity_cfg = Arc::new(SharedVelocityConfig::default());
    let telemetry = opts
        .diag_baseline
        .then(|| AudioTelemetry::new(clock.clone(), 48_000, 2));
    let (midi_producer, midi_consumer) = spsc::new(SPSC_CAPACITY).expect("valid SPSC capacity");
    let (ui_producer, ui_consumer) = spsc::new(SPSC_CAPACITY).expect("valid SPSC capacity");
    let audio_output = open_audio_output_dual(
        opts.no_audio,
        midi_consumer,
        ui_consumer,
        Arc::clone(&gain_control),
        Arc::clone(&shared_velocity_cfg),
        telemetry.clone(),
    );
    let (tx_ui, rx_ui) = mpsc::sync_channel(UI_EVENT_CHANNEL_CAPACITY);

    let resolved_sf2 = resolve_initial_soundfont(opts.soundfont);
    let (sf2_loader, sf2_status) = if let Some(sf2_path) = resolved_sf2 {
        let label = sf2_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("custom.sf2")
            .to_string();
        println!("Loading SoundFont: {}", sf2_path.display());
        let loader = AsyncSoundFontLoad::spawn(sf2_path, None, MAX_SF2_BYTES);
        (Some(loader), Sf2Status::Loading(label))
    } else {
        (None, Sf2Status::None)
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 300.0])
            .with_title("La Rust Piano — Free Play (M2)"),
        ..Default::default()
    };

    eframe::run_native(
        "La Rust Piano Free Play",
        options,
        Box::new(move |cc| {
            let egui_ctx = cc.egui_ctx.clone();
            let wake_ui: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
                egui_ctx.request_repaint();
            });

            let mut app = FreePlayApp {
                layout: KeyboardLayout::full_88(),
                piano: PianoState::new(),
                ports,
                selected_port_idx: None,
                midi_connection: None,
                midi_producer_parked: Some(midi_producer),
                ui_producer,
                recovery_epoch: 0,
                clock,
                tx_ui,
                rx_ui,
                wake_ui,
                audio_output,
                gain_control,
                gain_db: 0.0,
                last_peak_linear: 0.0,
                velocity_cfg: VelocityConfig::default(),
                shared_velocity_cfg,
                telemetry,
                sf2_loader,
                sf2_status,
                mouse_note: None,
                last_note: None,
                midi_status_note: initial_status_note,
            };
            if let Some(idx) = initial_port_idx {
                app.switch_midi_port(Some(idx));
            }
            Ok(Box::new(app))
        }),
    )
}

impl FreePlayApp {
    fn emit_ui_audio_message(&mut self, message: MidiMessage) {
        let raw_event = MidiEvent::new(self.clock.now_us(), message);
        let _ = self.ui_producer.push(raw_event);
        let mapped = self.velocity_cfg.map_event(raw_event);
        self.piano.apply_event(mapped);
        if let MidiMessage::NoteOn { note, velocity, .. } = mapped.message.normalize() {
            self.last_note = Some((note_name_english(note.as_u8()), velocity.as_u8()));
        }
    }

    fn release_mouse_note(&mut self) {
        if let Some(note_raw) = self.mouse_note.take()
            && let (Ok(channel), Ok(note), Ok(zero)) =
                (Channel::new(0), Note::new(note_raw), Velocity::new(0))
        {
            self.emit_ui_audio_message(MidiMessage::NoteOff {
                channel,
                note,
                velocity: zero,
            });
        }
    }

    fn send_all_notes_off_to_audio(&mut self) {
        if let (Ok(ch0), Ok(zero)) = (Channel::new(0), ControlValue::new(0)) {
            let _ = self.ui_producer.push(MidiEvent::new(
                self.clock.now_us(),
                MidiMessage::ControlChange {
                    channel: ch0,
                    controller: Pedal::CC_SUSTAIN,
                    value: zero,
                },
            ));
            let _ = self.ui_producer.push(MidiEvent::new(
                self.clock.now_us(),
                MidiMessage::ControlChange {
                    channel: ch0,
                    controller: Pedal::CC_ALL_NOTES_OFF,
                    value: zero,
                },
            ));
        }
    }

    fn refresh_midi_ports(&mut self) {
        let current_name = self
            .selected_port_idx
            .and_then(|idx| self.ports.get(idx))
            .map(|p| p.name.clone());
        match MidirDirectInput::list_input_ports() {
            Ok(new_ports) => {
                self.ports = new_ports;
                if let Some(name) = current_name {
                    let matched = self.ports.iter().position(|p| p.name == name);
                    if matched.is_none() && self.midi_connection.is_some() {
                        self.switch_midi_port(None);
                        self.midi_status_note = Some("MIDI device disconnected".to_string());
                    } else {
                        self.selected_port_idx = matched;
                    }
                } else {
                    self.midi_status_note = if self.ports.is_empty() {
                        Some("Virtual keyboard (no MIDI device)".to_string())
                    } else {
                        None
                    };
                }
            }
            Err(err) => {
                self.midi_status_note = Some(format!("MIDI refresh error: {err}"));
            }
        }
    }

    fn switch_midi_port(&mut self, next_idx: Option<usize>) {
        if next_idx == self.selected_port_idx
            && (next_idx.is_none() == self.midi_connection.is_none())
        {
            return;
        }
        if let Some(idx) = next_idx
            && idx >= self.ports.len()
        {
            return;
        }

        self.release_mouse_note();
        self.recovery_epoch = self.recovery_epoch.saturating_add(1);
        self.send_all_notes_off_to_audio();

        if let Some(conn) = self.midi_connection.take() {
            self.midi_producer_parked = Some(conn.close());
        }
        self.piano = PianoState::new();
        self.selected_port_idx = None;

        let Some(idx) = next_idx else {
            self.midi_status_note = Some("Virtual keyboard".to_string());
            return;
        };

        let Some(producer) = self.midi_producer_parked.take() else {
            self.midi_status_note = Some("MIDI producer unavailable".to_string());
            return;
        };
        let port = &self.ports[idx];
        match MidirDirectInput::open(
            &port.id,
            producer,
            self.clock.clone(),
            self.recovery_epoch,
            Some(self.tx_ui.clone()),
            Some(Arc::clone(&self.wake_ui)),
        ) {
            Ok(conn) => {
                self.midi_connection = Some(conn);
                self.selected_port_idx = Some(idx);
                self.midi_status_note = None;
            }
            Err((err, returned_producer)) => {
                self.midi_producer_parked = Some(returned_producer);
                self.midi_status_note = Some(format!("Failed to open '{}': {err}", port.name));
            }
        }
    }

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
}

fn velocity_key_color(velocity: u8, held: bool, is_black_key: bool) -> Color32 {
    let t = (f32::from(velocity) / 127.0).clamp(0.0, 1.0);
    if !held {
        // Sustained-only (pedal) tint: softer blue-teal hue to distinguish from held keys.
        return if is_black_key {
            Color32::from_rgb(70, 130, 180)
        } else {
            Color32::from_rgb(155, 205, 240)
        };
    }
    let r = (210.0 + 45.0 * t).round() as u8;
    let g = (215.0 - 115.0 * t).round() as u8;
    let b = (110.0 - 80.0 * t).round() as u8;
    if is_black_key {
        Color32::from_rgb(r.saturating_sub(20), g.saturating_sub(20), b)
    } else {
        Color32::from_rgb(r, g, b)
    }
}

impl eframe::App for FreePlayApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_sf2_loader();

        while let Ok((epoch, raw_event)) = self.rx_ui.try_recv() {
            if epoch != self.recovery_epoch {
                continue;
            }
            let mut event = self.velocity_cfg.map_event(raw_event);
            event.message = event.message.normalize();
            self.piano.apply_event(event);
            if let MidiMessage::NoteOn { note, velocity, .. } = event.message {
                self.last_note = Some((note_name_english(note.as_u8()), velocity.as_u8()));
            }
        }

        let polled_peak = self.gain_control.take_peak_linear();
        if polled_peak > 0.0 {
            self.last_peak_linear = polled_peak;
        } else {
            self.last_peak_linear *= 0.85;
            if self.last_peak_linear < 1e-4 {
                self.last_peak_linear = 0.0;
            }
        }

        egui::Panel::top("freeplay_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("MIDI:");
                let mut next_idx = self.selected_port_idx;
                let current_name = self
                    .selected_port_idx
                    .and_then(|idx| self.ports.get(idx))
                    .map_or("(None — virtual)", |p| p.name.as_str());
                egui::ComboBox::from_id_salt("midi_port_selector")
                    .selected_text(current_name)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut next_idx, None, "(None — virtual)");
                        for (idx, port) in self.ports.iter().enumerate() {
                            ui.selectable_value(&mut next_idx, Some(idx), &port.name);
                        }
                    });
                if next_idx != self.selected_port_idx {
                    self.switch_midi_port(next_idx);
                }
                if ui.button("Refresh").clicked() {
                    self.refresh_midi_ports();
                }

                ui.separator();
                let info = self.audio_output.device_info();
                let last_label = match &self.last_note {
                    Some((name, vel)) => format!("{name} (v={vel})"),
                    None => "-".to_string(),
                };
                let pedals = self.piano.pedals();
                let sus_tag = if pedals.sustain { " [SUS]" } else { "" };
                ui.label(format!(
                    "Audio: {} @ {} Hz | SF2: {} | sounding: {}{} | last: {}",
                    info.name,
                    info.sample_rate,
                    self.sf2_status.label(),
                    self.piano.sounding_notes().len(),
                    sus_tag,
                    last_label,
                ));
                if let Some(ref note) = self.midi_status_note {
                    ui.separator();
                    ui.label(note);
                }
            });

            ui.horizontal(|ui| {
                ui.label("Master Gain:");
                let slider = egui::Slider::new(&mut self.gain_db, MIN_GAIN_DB..=MAX_GAIN_DB)
                    .fixed_decimals(1)
                    .suffix(" dB");
                if ui.add(slider).changed() {
                    self.gain_control.set_gain_db(self.gain_db);
                }
                if ui.button("0 dB").clicked() {
                    self.gain_db = 0.0;
                    self.gain_control.set_gain_db(0.0);
                }

                ui.separator();
                let peak_db = linear_to_db(f64::from(self.last_peak_linear));
                let clips = self.gain_control.clip_samples();
                ui.label(format!("Peak: {} dBFS", format_db(peak_db)));
                if clips > 0 {
                    ui.colored_label(Color32::from_rgb(220, 45, 45), format!("CLIP: {clips}"));
                    if ui.button("Reset clip").clicked() {
                        self.gain_control.reset_clip_counter();
                    }
                } else {
                    ui.label("Clip: 0");
                }

                ui.separator();
                ui.label("Velocity:");
                let mut curve = self.velocity_cfg.curve;
                egui::ComboBox::from_id_salt("velocity_curve_selector")
                    .selected_text(curve.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut curve,
                            VelocityCurve::Neutral,
                            VelocityCurve::Neutral.label(),
                        );
                        ui.selectable_value(
                            &mut curve,
                            VelocityCurve::MiniKeys,
                            VelocityCurve::MiniKeys.label(),
                        );
                    });
                let mut min_vel = self.velocity_cfg.min_velocity;
                ui.label("Min Vel:");
                ui.add(
                    egui::DragValue::new(&mut min_vel)
                        .range(0..=MAX_VELOCITY_FLOOR)
                        .speed(0.2),
                );
                if curve != self.velocity_cfg.curve || min_vel != self.velocity_cfg.min_velocity {
                    self.velocity_cfg = VelocityConfig::new(curve, min_vel);
                    self.shared_velocity_cfg.store(self.velocity_cfg);
                }
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            let rect = ui.available_rect_before_wrap();
            let kb_w = f64::from(rect.width());
            let kb_h = f64::from(rect.height()) * 0.90;
            let kb_origin_x = f64::from(rect.left());
            let kb_origin_y = f64::from(rect.min.y) + 8.0;

            // Mouse interaction: click, glissando, vertical Y -> velocity, guaranteed NoteOff.
            let (focused, primary_down, pointer_pos) = ui.ctx().input(|i| {
                (
                    i.focused,
                    i.pointer.primary_down(),
                    i.pointer.interact_pos(),
                )
            });

            if !focused || !primary_down {
                self.release_mouse_note();
            } else if let Some(pos) = pointer_pos {
                let local_x = f64::from(pos.x) - kb_origin_x;
                let local_y = f64::from(pos.y) - kb_origin_y;
                if let Some(hit) = self.layout.hit_test(local_x, local_y, kb_w, kb_h) {
                    if self.mouse_note != Some(hit.note) {
                        self.release_mouse_note();
                        if let (Ok(ch0), Ok(note), Ok(vel)) = (
                            Channel::new(0),
                            Note::new(hit.note),
                            Velocity::new(hit.velocity),
                        ) {
                            self.mouse_note = Some(hit.note);
                            self.emit_ui_audio_message(MidiMessage::NoteOn {
                                channel: ch0,
                                note,
                                velocity: vel,
                            });
                        }
                    }
                } else {
                    self.release_mouse_note();
                }
            } else {
                self.release_mouse_note();
            }

            let painter = ui.painter();

            // White keys first, black keys on top.
            for note in self.layout.low()..=self.layout.high() {
                if is_black(note) {
                    continue;
                }
                if let Some(r) = self.layout.key_rect(note, kb_w, kb_h) {
                    let screen = Rect::from_min_size(
                        egui::pos2((kb_origin_x + r.x) as f32, (kb_origin_y + r.y) as f32),
                        egui::vec2(r.w as f32, r.h as f32),
                    );
                    let note_typed = Note::new(note).ok();
                    let vel = note_typed
                        .and_then(|n| self.piano.note_velocity(n))
                        .map_or(0, Velocity::as_u8);
                    let held = note_typed.is_some_and(|n| self.piano.is_physically_held(n));

                    let fill = if vel > 0 {
                        velocity_key_color(vel, held, false)
                    } else {
                        Color32::WHITE
                    };
                    painter.rect_filled(screen, 2.0, fill);

                    // Accessible geometric intensity bar (does not rely solely on color).
                    if vel > 0 {
                        let frac = f32::from(vel) / 127.0;
                        let bar_h = (screen.height() * frac).max(4.0);
                        let bar_rect = Rect::from_min_max(
                            egui::pos2(screen.left() + 2.0, screen.bottom() - bar_h),
                            egui::pos2(screen.right() - 2.0, screen.bottom() - 1.0),
                        );
                        painter.rect_filled(
                            bar_rect,
                            1.0,
                            Color32::from_rgba_unmultiplied(40, 20, 0, 55),
                        );
                        painter.line_segment(
                            [
                                egui::pos2(bar_rect.left(), bar_rect.top()),
                                egui::pos2(bar_rect.right(), bar_rect.top()),
                            ],
                            Stroke::new(2.0_f32, Color32::from_rgb(30, 30, 30)),
                        );
                    }

                    painter.rect_stroke(
                        screen,
                        0.0,
                        Stroke::new(1.0_f32, Color32::from_rgb(40, 40, 40)),
                        egui::StrokeKind::Inside,
                    );
                    if note.is_multiple_of(12) {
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
                if let Some(r) = self.layout.key_rect(note, kb_w, kb_h) {
                    let screen = Rect::from_min_size(
                        egui::pos2((kb_origin_x + r.x) as f32, (kb_origin_y + r.y) as f32),
                        egui::vec2(r.w as f32, r.h as f32),
                    );
                    let note_typed = Note::new(note).ok();
                    let vel = note_typed
                        .and_then(|n| self.piano.note_velocity(n))
                        .map_or(0, Velocity::as_u8);
                    let held = note_typed.is_some_and(|n| self.piano.is_physically_held(n));

                    let fill = if vel > 0 {
                        velocity_key_color(vel, held, true)
                    } else {
                        Color32::from_rgb(35, 35, 35)
                    };
                    painter.rect_filled(screen, 2.0, fill);

                    // Accessible geometric intensity bar for black keys.
                    if vel > 0 {
                        let frac = f32::from(vel) / 127.0;
                        let bar_h = (screen.height() * frac).max(4.0);
                        let bar_rect = Rect::from_min_max(
                            egui::pos2(screen.left() + 1.5, screen.bottom() - bar_h),
                            egui::pos2(screen.right() - 1.5, screen.bottom() - 1.0),
                        );
                        painter.line_segment(
                            [
                                egui::pos2(bar_rect.left(), bar_rect.top()),
                                egui::pos2(bar_rect.right(), bar_rect.top()),
                            ],
                            Stroke::new(2.0_f32, Color32::WHITE),
                        );
                    }
                }
            }
        });

        // Event-driven repaint (ADR 0012 Inc. 2): only poll periodically while an
        // async SoundFont load is in flight; otherwise stay idle until MIDI or UI events.
        if self.sf2_loader.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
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
            "--diag-baseline".to_string(),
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
        assert!(parsed.diag_baseline);
    }
}
