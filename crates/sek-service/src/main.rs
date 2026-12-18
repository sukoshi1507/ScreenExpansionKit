//! screenexpansion-service: mirror the CardputerZero screen onto the external SPI screen.
//!
//! Runs as a user systemd service (outside the Gh0st OS app sandbox). It owns the EXT 5 V rail,
//! the SPI device and the DC/RST lines while it runs, and gives everything back when it stops.

use std::{
    process::ExitCode,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread::sleep,
    time::{Duration, Instant},
};

use sek_core::{
    fb::{FbSource, DEFAULT_FB},
    mirror::{Mirror, Step},
    panel::{Depth, Panel},
    power,
};

struct Args {
    speed: u32,
    depth: Depth,
    fps: f64,
    fb: String,
    manage_power: bool,
}

const USAGE: &str = "usage: screenexpansion-service [--speed HZ] [--depth 16|18] [--fps N] [--fb PATH] [--no-power]";

fn parse_args() -> Result<Args, String> {
    let mut a = Args {
        speed: 40_000_000,
        depth: Depth::Bits16,
        fps: 30.0,
        fb: DEFAULT_FB.into(),
        manage_power: true,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--speed" => {
                a.speed = value("--speed")?
                    .parse()
                    .map_err(|e| format!("--speed: {e}"))?
            }
            "--fps" => a.fps = value("--fps")?.parse().map_err(|e| format!("--fps: {e}"))?,
            "--fb" => a.fb = value("--fb")?,
            "--depth" => {
                a.depth = match value("--depth")?.as_str() {
                    "16" => Depth::Bits16,
                    "18" => Depth::Bits18,
                    other => return Err(format!("--depth must be 16 or 18, got {other}")),
                }
            }
            "--no-power" => a.manage_power = false,
            "-h" | "--help" => return Err(USAGE.into()),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    if !(a.fps > 0.0 && a.fps <= 120.0) {
        return Err("--fps must be between 0 and 120".into());
    }
    Ok(a)
}

fn run(args: &Args, stop: &AtomicBool) -> std::io::Result<()> {
    if args.manage_power {
        power::set_ext_5v(true)?;
        sleep(Duration::from_millis(500)); // let the module start
    }
    let fb = FbSource::open(&args.fb)?;
    let mut panel = Panel::open(args.speed, args.depth)?;
    panel.init()?;
    let mut mirror = Mirror::new(fb, panel)?;
    let g = mirror.source_geometry();
    eprintln!(
        "mirroring {}x{} -> 320x240, {} Hz SPI, {:?}",
        g.width, g.height, args.speed, args.depth
    );

    let period = Duration::from_secs_f64(1.0 / args.fps);
    let (mut updates, mut rows, mut report) = (0u32, 0usize, Instant::now());
    let result = loop {
        if stop.load(Ordering::Relaxed) {
            break Ok(());
        }
        let t = Instant::now();
        match mirror.step() {
            Ok(Step::Sent { rows: n }) => {
                updates += 1;
                rows += n;
            }
            Ok(Step::Idle) => {}
            Err(e) => break Err(e),
        }
        if report.elapsed() >= Duration::from_secs(30) {
            eprintln!("{updates} updates, {rows} rows in 30 s");
            (updates, rows, report) = (0, 0, Instant::now());
        }
        if let Some(rest) = period.checked_sub(t.elapsed()) {
            sleep(rest);
        }
    };
    // Give the port back: panel asleep first, then power.
    let _ = mirror.panel_mut().sleep_display();
    result
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };
    let stop = Arc::new(AtomicBool::new(false));
    for sig in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGINT] {
        if let Err(e) = signal_hook::flag::register(sig, Arc::clone(&stop)) {
            eprintln!("cannot install signal handler: {e}");
            return ExitCode::FAILURE;
        }
    }
    let result = run(&args, &stop);
    if args.manage_power {
        let _ = power::set_ext_5v(false);
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
