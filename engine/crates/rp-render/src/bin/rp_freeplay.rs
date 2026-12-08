//! M1/R04 — Free Play visual: 88-key window that lights up keys from real MIDI input.
//! DEC-01 spike (egui/eframe + wgpu), DEC-05 labels (English), D5: runs on bare metal only.

use std::env;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use eframe::egui::{self, Align2, Color32, FontId, Rect, Stroke};
use rp_core::{MidiMessage, MonotonicClock, PianoState};
use rp_midi::{MidiBackend, MidirBackend};
use rp_render::{ActiveNotes, KeyboardLayout, is_black, note_name_english};

struct FreePlayApp {
    layout: KeyboardLayout,
    active: ActiveNotes,
    piano: PianoState,
    rx: mpsc::Receiver<Vec<rp_core::MidiEvent>>,
    backend_name: String,
    last_note: Option<String>,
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

fn main() -> eframe::Result {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--check-gpu") {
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
    if ports.is_empty() {
        eprintln!("No MIDI input ports found. Connect a controller and retry.");
        return Ok(());
    }
    let chosen = ports
        .iter()
        .find(|p| p.name.contains("MPK"))
        .unwrap_or(&ports[0]);
    let port_id = chosen.id.clone();
    let backend_name = chosen.name.clone();
    println!("Using MIDI input: {backend_name}");

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut backend = MidirBackend::new(MonotonicClock::new());
        if let Err(e) = backend.open_input(&port_id) {
            eprintln!("failed to open MIDI port '{port_id}': {e}");
            return;
        }
        loop {
            match backend.drain_events() {
                Ok(events) if !events.is_empty() => {
                    if tx.send(events).is_err() {
                        break;
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
            thread::sleep(Duration::from_micros(500));
        }
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 260.0])
            .with_title("La Rust Piano — Free Play (M1)"),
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
                rx,
                backend_name,
                last_note: None,
            }))
        }),
    )
}

impl eframe::App for FreePlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(events) = self.rx.try_recv() {
            for event in events {
                self.piano.apply_event(event);
                match event.message.normalize() {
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

        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = ui.available_rect_before_wrap();
            let kb_w = f64::from(rect.width());
            let kb_h = f64::from(rect.height()) * 0.82 * 0.9;
            let kb_origin_y = f64::from(rect.min.y) + 30.0;
            let painter = ui.painter();
            let total = kb_w;

            // Header: backend, sounding count, queue health.
            painter.text(
                rect.min + egui::vec2(8.0, 6.0),
                Align2::LEFT_TOP,
                format!(
                    "MIDI: {} | sounding: {} | last: {}",
                    self.backend_name,
                    self.piano.sounding_notes().len(),
                    self.last_note.as_deref().unwrap_or("-"),
                ),
                FontId::proportional(14.0),
                Color32::GRAY,
            );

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
