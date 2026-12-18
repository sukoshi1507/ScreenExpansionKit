// SPDX-License-Identifier: MIT
//! ScreenExpansionKit for the CardputerZero: switch the external screen's mirror on and off, start it at boot, free
//! the EXT port for something else, and watch the help (a small demo with its own music).
//!
//!   screenexpansion [--ppm OUT.ppm] [--demo home|help] [--t SECONDS] [--lang fr|en] [--music-wav OUT.wav]
//!
//! `--ppm` renders one frame to a file and exits (no display, no keyboard), to check the screens off the device.

mod app;
mod fb;
mod gh0st;
mod input;
mod screens;

use app::App;
use input::{KeyRouter, Keypad, Routed};
use sek_ui::{music, Canvas, Fonts, Lang, SCREEN_H, SCREEN_W};
use std::time::Instant;
use zerostack_cardputer3d::player::Player;

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn fail(msg: &str) -> ! {
    eprintln!("screenexpansion: {msg}");
    std::process::exit(1)
}

fn wav(pcm: &[i16]) -> Vec<u8> {
    let data: Vec<u8> = pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
    let mut out = Vec::with_capacity(44 + data.len());
    out.extend(b"RIFF");
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1, 0, 1, 0]);
    out.extend(music::SAMPLE_RATE.to_le_bytes());
    out.extend((music::SAMPLE_RATE * 2).to_le_bytes());
    out.extend([2, 0, 16, 0]);
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(out) = arg_value(&args, "--music-wav") {
        std::fs::write(&out, wav(music::pcm())).unwrap_or_else(|e| fail(&e.to_string()));
        return;
    }
    let lang = arg_value(&args, "--lang").map(|l| Lang::from_code(&l));
    let now = Instant::now();
    // Before anything starts a child: the shell link must not be inherited.
    let mut shell = gh0st::Shell::new(now);
    let mut app = App::new(lang, now);
    let mut fonts = Fonts::load(app.lang).unwrap_or_else(|e| fail(&e));
    let mut canvas = Canvas::new(SCREEN_W, SCREEN_H, 0);
    let mut player: Option<Player> = None;

    if let Some(out) = arg_value(&args, "--ppm") {
        if arg_value(&args, "--demo").as_deref() == Some("help") {
            app.open_help(
                now,
                arg_value(&args, "--t")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0.0),
            );
        }
        screens::render(&mut canvas, &fonts, &app, now);
        let mut file = format!("P6\n{SCREEN_W} {SCREEN_H}\n255\n").into_bytes();
        file.extend(canvas.to_rgba().chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
        std::fs::write(&out, file).unwrap_or_else(|e| fail(&e.to_string()));
        return;
    }

    let framebuffer =
        fb::Framebuffer::open(SCREEN_W as usize, SCREEN_H as usize).unwrap_or_else(|e| fail(&e));
    let mut keypads = Keypad::discover();
    if keypads.is_empty() {
        eprintln!("screenexpansion: no keyboard found in /dev/input (the screen still works)");
    }
    let mut router = KeyRouter::default();
    gh0st::catch_signals();
    while !app.want_quit && !gh0st::quit_requested() {
        let now = Instant::now();
        if shell.follow(now, &mut keypads, &mut router, Keypad::discover)
            == Some(gh0st::Change::Resume)
        {
            framebuffer.invalidate();
        }
        for kp in &mut keypads {
            for ev in kp.poll() {
                shell.touch(now);
                for r in router.on_event(ev, now) {
                    if let Routed::Down(key) = r {
                        app.on_key(key, now);
                    }
                }
            }
        }
        app.set_behind(shell.behind);
        app.tick(now);
        if app.music_stop || shell.behind {
            player = None;
            app.music_stop = false;
        }
        if let Some(at) = app.music_at.take() {
            player = Some(Player::lazy(music::pcm, music::SAMPLE_RATE, at));
        }
        shell.link.awake(app.keeps_awake());
        if !fonts.serves(app.lang) {
            if let Ok(f) = Fonts::load(app.lang) {
                fonts = f;
            }
        }
        if shell.frame(app.take_dirty(), now) {
            screens::render(&mut canvas, &fonts, &app, now);
            if let Err(e) = framebuffer.present(&canvas) {
                eprintln!("screenexpansion: framebuffer: {e}");
            }
        }
        shell.sleep(keypads.iter().map(Keypad::fd), now);
    }
    drop(player);
}
