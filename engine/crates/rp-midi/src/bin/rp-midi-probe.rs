use std::env;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use rp_core::{Clock, MonotonicClock, PianoState};
use rp_midi::{DynamicLevel, MidiBackend, MidirBackend, VelocityCollector};

const POLL_INTERVAL: Duration = Duration::from_micros(500);

fn usage() {
    eprintln!(
        "rp-midi-probe — La Rust Piano MIDI diagnostics & calibration CLI\n\
         \n\
         Usage:\n\
         \x20 rp-midi-probe --list\n\
         \x20 rp-midi-probe --monitor <port-index-or-name>\n\
         \x20 rp-midi-probe --capture <port-index-or-name> [--count 200]\n\
         \x20 rp-midi-probe --velocity-profile <port-index-or-name> [--dynamic pp|mf|ff|all] [--attacks 100]\n\
         \x20 rp-midi-probe --bench-timer [--seconds 10] [--sleep-us 1000]"
    );
}

fn percentile(sorted: &[u64], pct: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((pct / 100.0) * (sorted.len() - 1) as f64).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn cmd_list() -> Result<(), String> {
    let backend = MidirBackend::new(MonotonicClock::new());
    let ports = backend
        .list_input_ports()
        .map_err(|e| format!("failed to list MIDI ports: {e}"))?;
    if ports.is_empty() {
        println!("No MIDI input ports found.");
        return Ok(());
    }
    println!("| ID | Port Name |");
    println!("| --- | --- |");
    for p in ports {
        println!("| {} | {} |", p.id, p.name);
    }
    Ok(())
}

fn cmd_monitor(port: &str) -> Result<(), String> {
    let mut backend = MidirBackend::new(MonotonicClock::new());
    backend
        .open_input(port)
        .map_err(|e| format!("failed to open MIDI port '{port}': {e}"))?;
    let mut piano = PianoState::new();
    println!("Monitoring MIDI port '{port}' (Ctrl+C to stop)...");

    loop {
        let events = backend
            .drain_events()
            .map_err(|e| format!("MIDI input error: {e}"))?;
        for event in events {
            piano.apply_event(event);
            let chord = piano
                .active_chord()
                .map(|c| {
                    c.notes()
                        .iter()
                        .map(|n| n.as_u8().to_string())
                        .collect::<Vec<_>>()
                        .join("+")
                })
                .unwrap_or_else(|| "-".to_string());
            let stats = backend.stats();
            println!(
                "t={}us | {:?} | sounding={} | chord={} | sustain={} | drops={} | ignored={}",
                event.timestamp_us.as_micros(),
                event.message,
                piano.sounding_notes().len(),
                chord,
                piano.pedals().sustain,
                stats.dropped_events,
                stats.ignored_messages
            );
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn cmd_capture(port: &str, target_count: usize) -> Result<(), String> {
    if target_count == 0 {
        return Err("--count must be >= 1".to_string());
    }
    let mut backend = MidirBackend::new(MonotonicClock::new());
    backend
        .open_input(port)
        .map_err(|e| format!("failed to open MIDI port '{port}': {e}"))?;
    let mut piano = PianoState::new();
    let mut timestamps_us: Vec<u64> = Vec::with_capacity(target_count);

    println!("Capturing {target_count} MIDI events from '{port}' — play notes, chords, and CC...");
    while timestamps_us.len() < target_count {
        let events = backend
            .drain_events()
            .map_err(|e| format!("MIDI input error: {e}"))?;
        for event in events {
            piano.apply_event(event);
            timestamps_us.push(event.timestamp_us.as_micros());
            if timestamps_us.len() >= target_count {
                break;
            }
        }
        thread::sleep(POLL_INTERVAL);
    }

    let stats = backend.stats();
    let _ = backend.close_input();

    let mut deltas: Vec<u64> = timestamps_us
        .windows(2)
        .map(|w| w[1].saturating_sub(w[0]))
        .collect();
    deltas.sort_unstable();

    let span_us = timestamps_us
        .last()
        .copied()
        .unwrap_or(0)
        .saturating_sub(timestamps_us.first().copied().unwrap_or(0));

    println!("\n### Capture Summary (`rp-midi-probe`)");
    println!("| Metric | Value |");
    println!("| --- | --- |");
    println!("| Port | `{port}` |");
    println!("| Captured events | {} |", timestamps_us.len());
    println!("| Total span (ms) | {:.2} |", span_us as f64 / 1000.0);
    println!("| Queue received_events | {} |", stats.received_events);
    println!("| Queue dropped_events | {} |", stats.dropped_events);
    println!("| Ignored messages | {} |", stats.ignored_messages);
    println!(
        "| Inter-event delta min / p50 / p95 / p99 / max (us) | {} / {} / {} / {} / {} |",
        deltas.first().copied().unwrap_or(0),
        percentile(&deltas, 50.0),
        percentile(&deltas, 95.0),
        percentile(&deltas, 99.0),
        deltas.last().copied().unwrap_or(0)
    );
    println!(
        "\nNote: Inter-event deltas measure human/controller event spacing, not physical USB-to-app latency.\n\
         Note: dropped_events == 0 confirms zero software queue drops, not absence of hardware/driver drops."
    );
    Ok(())
}

fn cmd_bench_timer(seconds: u64, sleep_us: u64) -> Result<(), String> {
    if seconds == 0 || sleep_us == 0 {
        return Err("--seconds and --sleep-us must be >= 1".to_string());
    }
    let clock = MonotonicClock::new();
    let sleep_dur = Duration::from_micros(sleep_us);
    let end_us = clock
        .now_us()
        .saturating_add(seconds.saturating_mul(1_000_000));
    let mut overshoots_us: Vec<u64> = Vec::new();

    while clock.now_us() < end_us {
        let before = clock.now_us();
        thread::sleep(sleep_dur);
        let actual = clock.now_us().saturating_sub(before);
        overshoots_us.push(actual.saturating_sub(sleep_us));
    }

    let n = overshoots_us.len();
    let sum: f64 = overshoots_us.iter().map(|&v| v as f64).sum();
    let mean = if n > 0 { sum / n as f64 } else { 0.0 };
    let variance = if n > 0 {
        overshoots_us
            .iter()
            .map(|&v| {
                let d = v as f64 - mean;
                d * d
            })
            .sum::<f64>()
            / n as f64
    } else {
        0.0
    };

    overshoots_us.sort_unstable();

    println!("### Timer Wakeup Jitter Benchmark (`rp-midi-probe`)");
    println!("| Metric | Value |");
    println!("| --- | --- |");
    println!("| OS | `{}` ({}) |", env::consts::OS, env::consts::ARCH);
    println!("| Duration (s) | {seconds} |");
    println!("| Target sleep (us) | {sleep_us} |");
    println!("| Samples | {n} |");
    println!("| Mean overshoot (us) | {:.2} |", mean);
    println!("| Stddev (us) | {:.2} |", variance.sqrt());
    println!("| Variance (us^2) | {:.2} |", variance);
    println!(
        "| Overshoot p50 / p95 / p99 / max (us) | {} / {} / {} / {} |",
        percentile(&overshoots_us, 50.0),
        percentile(&overshoots_us, 95.0),
        percentile(&overshoots_us, 99.0),
        overshoots_us.last().copied().unwrap_or(0)
    );
    println!(
        "\nNote (D13): Windows timeBeginPeriod ON/OFF toggle is pending a safe abstraction \
         (workspace enforces unsafe_code = \"forbid\")."
    );
    Ok(())
}

fn parse_u64_flag(args: &[String], flag: &str, default: u64) -> Result<u64, String> {
    if let Some(pos) = args.iter().position(|a| a == flag) {
        let raw = args
            .get(pos + 1)
            .ok_or_else(|| format!("missing value for {flag}"))?;
        raw.parse::<u64>()
            .map_err(|_| format!("invalid integer for {flag}: {raw}"))
    } else {
        Ok(default)
    }
}

fn parse_str_flag(args: &[String], flag: &str) -> Result<Option<String>, String> {
    if let Some(pos) = args.iter().position(|a| a == flag) {
        let raw = args
            .get(pos + 1)
            .ok_or_else(|| format!("missing value for {flag}"))?;
        Ok(Some(raw.clone()))
    } else {
        Ok(None)
    }
}

fn cmd_velocity_profile(port: &str, dynamic_arg: &str, attacks: usize) -> Result<(), String> {
    if attacks == 0 {
        return Err("--attacks must be >= 1".to_string());
    }
    if attacks < 100 {
        eprintln!(
            "Warning: ADR 0012 baseline requires >= 100 attacks per dynamic (requested: {attacks})."
        );
    }

    let phases: Vec<DynamicLevel> = if dynamic_arg.eq_ignore_ascii_case("all") {
        vec![DynamicLevel::Pp, DynamicLevel::Mf, DynamicLevel::Ff]
    } else {
        vec![DynamicLevel::parse(dynamic_arg)?]
    };

    let mut backend = MidirBackend::new(MonotonicClock::new());
    backend
        .open_input(port)
        .map_err(|e| format!("failed to open MIDI port '{port}': {e}"))?;

    for phase in phases {
        // Drain any stale events before starting this dynamic phase.
        let _ = backend.drain_events();
        let mut collector = VelocityCollector::with_capacity(attacks);
        println!(
            "\n>>> Play {attacks} attacks at {} on '{port}' (raw MIDI velocity, no curve)...",
            phase.as_str()
        );
        while collector.len() < attacks {
            let events = backend
                .drain_events()
                .map_err(|e| format!("MIDI input error: {e}"))?;
            for event in events {
                if let Some(vel) = collector.record_message(event.message) {
                    if collector.len().is_multiple_of(10) || collector.len() == attacks {
                        println!(
                            "  [{}/{}] last raw velocity = {vel}",
                            collector.len(),
                            attacks
                        );
                    }
                    if collector.len() >= attacks {
                        break;
                    }
                }
            }
            thread::sleep(POLL_INTERVAL);
        }
        let summary = collector.summarize();
        println!("\n{}", summary.format_markdown(port, phase));
    }

    let _ = backend.close_input();
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--list") => cmd_list(),
        Some("--monitor") => {
            let port = args
                .get(2)
                .ok_or_else(|| "missing <port> for --monitor".to_string())?;
            cmd_monitor(port)
        }
        Some("--capture") => {
            let port = args
                .get(2)
                .ok_or_else(|| "missing <port> for --capture".to_string())?;
            let count = parse_u64_flag(&args[3..], "--count", 200)? as usize;
            cmd_capture(port, count)
        }
        Some("--velocity-profile") => {
            let port = args
                .get(2)
                .ok_or_else(|| "missing <port> for --velocity-profile".to_string())?;
            let dynamic =
                parse_str_flag(&args[3..], "--dynamic")?.unwrap_or_else(|| "all".to_string());
            let attacks = parse_u64_flag(&args[3..], "--attacks", 100)? as usize;
            cmd_velocity_profile(port, &dynamic, attacks)
        }
        Some("--bench-timer") => {
            let seconds = parse_u64_flag(&args[2..], "--seconds", 10)?;
            let sleep_us = parse_u64_flag(&args[2..], "--sleep-us", 1000)?;
            cmd_bench_timer(seconds, sleep_us)
        }
        _ => {
            usage();
            Err("invalid or missing command".to_string())
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
