// SPDX-License-Identifier: MIT
//! The help: a 55 second demoscene in five scenes, set to [`crate::music`] (32 bars, 140 BPM). The star is the 3D kit.
//! Title - open the lid - the seven wires - the mirror - free the port.

use crate::kit::{Face, Kit};
use crate::{music, Canvas, Fonts, Lang, SCREEN_H, SCREEN_W};
use zerostack_cardputer3d::demo::fx::{background, copper, fade, panel, wave_glyphs, wipe};
use zerostack_cardputer3d::demo::scope::scope;
use zerostack_cardputer3d::demo::starfield::Starfield;
use zerostack_cardputer3d::demo::tesseract::tesseract;
use zerostack_cardputer3d::demo::tunnel::Tunnel;
use zerostack_cardputer3d::demo::Timeline;
use zerostack_cardputer3d::{hsv, mix, smooth, v3, Camera, Rgb, Scene, Xf};

pub const SCENE_BARS: [u32; 5] = [4, 8, 8, 8, 4];
pub const SCENES: usize = 5;
const TIMELINE: Timeline = Timeline::new(music::BPM, &SCENE_BARS);

/// The whole show, in seconds.
pub fn length() -> f32 {
    TIMELINE.length()
}
/// The scene playing at `t` and the time since it began.
pub fn scene_at(t: f32) -> (usize, f32) {
    TIMELINE.scene_at(t)
}
/// The start of the next (`dir` > 0) or previous scene.
pub fn jump(t: f32, dir: i32) -> f32 {
    TIMELINE.jump(t, dir)
}
/// 1 on the beat, dying away fast.
fn kick(t: f32) -> f32 {
    (-TIMELINE.beat_phase(t) * 7.0).exp()
}

const ORANGE: Rgb = 0xff8a1f;
const CYAN: Rgb = 0x38d6ff;
const WHITE: Rgb = 0xf4f1ea;
const OK_GREEN: Rgb = 0x5df08a;
/// The seven wires of the ribbon: (name, header pin).
const WIRES: [(&str, &str); 7] = [
    ("SCK", "7 - G11"),
    ("MOSI", "9 - G10"),
    ("CS", "13 - G7"),
    ("DC", "5 - G22"),
    ("RST", "1 - G26"),
    ("5V", "6"),
    ("GND", "4"),
];

struct Words {
    title: &'static str,
    sub: &'static str,
    steps: [&'static str; 4],
    wires: &'static str,
    mirror: &'static str,
    spec: &'static str,
    free: &'static str,
    free2: &'static str,
    greets: &'static str,
}

fn words(lang: Lang) -> Words {
    match lang {
        Lang::Fr => Words {
            title: "SCREEN EXPANSION KIT",
            sub: "un deuxième écran pour le Zero",
            steps: [
                "Ouvrez le rabat",
                "Lancez le miroir dans l'appli",
                "Le 5 V du port EXT s'allume",
                "L'écran externe s'affiche",
            ],
            wires: "Nappe déjà reliée à EXT",
            mirror: "Votre écran, en grand",
            spec: "320x240 - SPI 50 MHz - Rust",
            free: "Port libre",
            free2: "5 V coupé : branchez un LoRa",
            greets: "   Salut à zerostack, Gh0st OS, M5Stack et à tous les bidouilleurs...   ",
        },
        Lang::En => Words {
            title: "SCREEN EXPANSION KIT",
            sub: "a second screen for the Zero",
            steps: [
                "Open the lid",
                "Start the mirror in the app",
                "The EXT port 5 V switches on",
                "The external screen lights up",
            ],
            wires: "Ribbon already on EXT",
            mirror: "Your screen, bigger",
            spec: "320x240 - SPI 50 MHz - Rust",
            free: "Port free",
            free2: "5 V cut: plug in a LoRa module",
            greets: "   Greetings to zerostack, Gh0st OS, M5Stack and all the tinkerers...   ",
        },
    }
}

fn camera(yaw: f32, dist: f32, pivot_x: f32) -> Camera {
    Camera {
        yaw,
        pitch: -0.40,
        pivot: v3(pivot_x, 0.7, 0.0),
        dist,
        focal: 165.0,
        cx: 160.0,
        cy: 92.0,
    }
}

fn shadow_text(
    c: &mut Canvas,
    f: &Fonts,
    s: &str,
    x: i32,
    y: i32,
    px: u32,
    bold: bool,
    col: Rgb,
) -> i32 {
    f.draw(c, s, x + 1, y + 1, px, bold, 0x000000);
    f.draw(c, s, x, y, px, bold, col)
}

fn wave_text(
    c: &mut Canvas,
    f: &Fonts,
    text: &str,
    x: i32,
    y: i32,
    px: u32,
    t: f32,
    amp: f32,
    hue0: f32,
) -> i32 {
    let (glyphs, width) = wave_glyphs(text, x, y, t, amp, hue0, |s| f.width(s, px, true));
    for g in &glyphs {
        f.draw(c, &g.ch, g.x + 1, g.y + 1, px, true, 0x000000);
        f.draw(c, &g.ch, g.x, g.y, px, true, g.color);
    }
    width
}

/// A scrolling line along the bottom.
fn scroller(c: &mut Canvas, f: &Fonts, text: &str, t: f32, y: i32) {
    c.fill_rect(0, y - 2, SCREEN_W, 17, 0x05060f);
    let w = f.width(text, 11, true);
    let x = SCREEN_W - ((t * 60.0) as i32).rem_euclid(w + SCREEN_W);
    wave_text(c, f, text, x, y, 11, t, 2.5, 0.1);
}

/// One view of the kit: camera, opening, what the screen shows, the unit's LED, and the time (for the idle bob).
struct Shot {
    yaw: f32,
    dist: f32,
    pivot_x: f32,
    open: f32,
    face: Face,
    led: Rgb,
    t: f32,
}

fn draw_kit(c: &mut Canvas, shot: &Shot, tex: Option<&Canvas>) {
    let mut scene = Scene::new(camera(shot.yaw, shot.dist, shot.pivot_x));
    let kit = Kit::default();
    let unit = Xf::at(v3(0.0, (shot.t * 2.0).sin() * 0.04, 0.0));
    let lid = kit.draw(&mut scene, &unit, shot.open, shot.face, shot.led);
    scene.paint(c);
    // The real screen shows the mirror: the picture is put on the model's screen once the model is painted.
    if let Some(tex) = tex {
        if kit.screen_faces_camera(&scene.cam, &lid) {
            let q = kit.screen_quad(&lid).map(|p| {
                let (x, y) = scene.cam.project(scene.cam.view(p));
                (x as f32, y as f32)
            });
            blit_quad(c, tex, q);
        }
    }
}

/// Pastes `src` on the quadrilateral `q` (top-left, top-right, bottom-right, bottom-left) of `dst`, with the
/// perspective of a flat picture: the plane-to-plane map of a pinhole camera is a homography.
fn blit_quad(dst: &mut Canvas, src: &Canvas, q: [(f32, f32); 4]) {
    let [(x0, y0), (x1, y1), (x2, y2), (x3, y3)] = q;
    let (sx, sy) = (x0 - x1 + x2 - x3, y0 - y1 + y2 - y3);
    let (dx1, dx2, dy1, dy2) = (x1 - x2, x3 - x2, y1 - y2, y3 - y2);
    let den = dx1 * dy2 - dx2 * dy1;
    if den.abs() < 1e-6 && (sx != 0.0 || sy != 0.0) {
        return;
    }
    let (g, h) = if sx == 0.0 && sy == 0.0 {
        (0.0, 0.0)
    } else {
        ((sx * dy2 - dx2 * sy) / den, (dx1 * sy - sx * dy1) / den)
    };
    // unit square -> quad: x = (a u + b v + c) / (g u + h v + 1), y = (d u + e v + f) / (g u + h v + 1)
    let (a, b, cc) = (x1 - x0 + g * x1, x3 - x0 + h * x3, x0);
    let (d, e, ff) = (y1 - y0 + g * y1, y3 - y0 + h * y3, y0);
    // inverse of [[a b c] [d e f] [g h 1]] (adjugate; the scale cancels in u/w, v/w)
    let m = [
        [e - ff * h, cc * h - b, b * ff - cc * e],
        [ff * g - d, a - cc * g, cc * d - a * ff],
        [d * h - e * g, b * g - a * h, a * e - b * d],
    ];
    let xs = [x0, x1, x2, x3];
    let ys = [y0, y1, y2, y3];
    let lo = |v: &[f32; 4]| v.iter().cloned().fold(f32::MAX, f32::min).floor() as i32;
    let hi = |v: &[f32; 4]| v.iter().cloned().fold(f32::MIN, f32::max).ceil() as i32;
    let (sw, sh) = (src.w as f32, src.h as f32);
    for py in lo(&ys).max(0)..=hi(&ys).min(dst.h - 1) {
        for px in lo(&xs).max(0)..=hi(&xs).min(dst.w - 1) {
            let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
            let w = m[2][0] * fx + m[2][1] * fy + m[2][2];
            if w.abs() < 1e-9 {
                continue;
            }
            let u = (m[0][0] * fx + m[0][1] * fy + m[0][2]) / w;
            let v = (m[1][0] * fx + m[1][1] * fy + m[1][2]) / w;
            if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
                if let Some(col) = src.get((u * sw) as i32, (v * sh) as i32) {
                    dst.set(px, py, col);
                }
            }
        }
    }
}

/// What the external screen shows at `t`: the whole demo frame (without the footer), centred in 320x240 like the
/// real mirror does (35 black lines above and below).
fn mirror_texture(f: &Fonts, lang: Lang, t: f32, pcm: &[i16], depth: u32) -> Canvas {
    let mut inner = Canvas::new(SCREEN_W, SCREEN_H, 0);
    draw_at(&mut inner, f, lang, t, pcm, depth);
    let mut tex = Canvas::new(SCREEN_W, 240, 0);
    for y in 0..SCREEN_H {
        for x in 0..SCREEN_W {
            if let Some(col) = inner.get(x, y) {
                tex.set(x, y + (240 - SCREEN_H) / 2, col);
            }
        }
    }
    tex
}

/// Draws the frame at `t` seconds of the show (wrapped). `pcm` feeds the oscilloscope.
pub fn draw(c: &mut Canvas, f: &Fonts, lang: Lang, t: f32, pcm: &[i16]) {
    draw_at(c, f, lang, t, pcm, 1);
}

/// `depth` is how many times the demo shows itself on the kit's screen (the screen mirrors the screen, which shows the
/// demo...): 0 draws stand-in bars instead.
fn draw_at(c: &mut Canvas, f: &Fonts, lang: Lang, t: f32, pcm: &[i16], depth: u32) {
    let w = words(lang);
    let t = t.rem_euclid(length());
    let (scene, local) = scene_at(t);
    let bar = TIMELINE.bar();
    let k = kick(t);
    let shows_mirror = scene == 3 || (scene == 1 && local >= 6.0 * bar);
    let tex = (depth > 0 && shows_mirror).then(|| mirror_texture(f, lang, t, pcm, depth - 1));
    let tex = tex.as_ref();
    let screen = |t: f32| {
        if tex.is_some() {
            Face::Glow(0x000000)
        } else {
            Face::Mirror { t }
        }
    };
    match scene {
        0 => {
            Starfield {
                count: 140,
                speed: 0.35,
                centre: (160, 85),
                sky: 0x03040c,
                star: WHITE,
            }
            .draw(c, t);
            for i in 0..3 {
                copper(c, 100 + i * 5, 3, t + i as f32 * 0.2);
            }
            draw_kit(
                c,
                &Shot {
                    yaw: 0.5 + local * 0.5,
                    dist: 8.6 - smooth(0.0, 4.0 * bar, local) * 1.4,
                    pivot_x: 0.0,
                    open: 0.0,
                    face: Face::Off,
                    led: ORANGE,
                    t,
                },
                None,
            );
            let x = (SCREEN_W - f.width(w.title, 18, true)) / 2;
            wave_text(
                c,
                f,
                w.title,
                x,
                8 + (6.0 * (1.0 - smooth(0.0, bar, local))) as i32,
                18,
                t,
                4.0,
                0.0,
            );
            shadow_text(
                c,
                f,
                w.sub,
                (SCREEN_W - f.width(w.sub, 12, false)) / 2,
                34,
                12,
                false,
                CYAN,
            );
        }
        1 => {
            // The lid opens over the first four bars, the steps follow every two.
            Tunnel::new(SCREEN_W, SCREEN_H, 4).draw(c, t, 0.6);
            fade(c, 0.55, 0x02030a);
            let open = smooth(0.3 * bar, 2.0 * bar, local);
            let face = if local >= 6.0 * bar {
                screen(t)
            } else {
                Face::Off
            };
            let led = if local >= 4.0 * bar { OK_GREEN } else { ORANGE };
            draw_kit(
                c,
                &Shot {
                    yaw: 0.6 + smooth(0.0, 4.0 * bar, local) * 1.9,
                    dist: 8.0,
                    pivot_x: -0.9,
                    open,
                    face,
                    led,
                    t,
                },
                tex,
            );
            let step = ((local / (2.0 * bar)) as usize).min(3);
            panel(c, 188, 18, 124, 70, CYAN);
            wave_text(
                c,
                f,
                &format!("{}", step + 1),
                196,
                20,
                26,
                t,
                3.0,
                step as f32 * 0.2,
            );
            for (i, line) in f
                .wrap(w.steps[step], 12, true, 84)
                .iter()
                .take(3)
                .enumerate()
            {
                shadow_text(c, f, line, 226, 24 + i as i32 * 15, 12, true, WHITE);
            }
        }
        2 => {
            background(c, t, 0.58, k);
            draw_kit(
                c,
                &Shot {
                    yaw: 2.5,
                    dist: 9.0,
                    pivot_x: 1.3,
                    open: 1.0,
                    face: Face::Glow(0x103a22),
                    led: ORANGE,
                    t,
                },
                None,
            );
            panel(c, 8, 8, 150, 142, ORANGE);
            shadow_text(c, f, w.wires, 16, 12, 12, true, ORANGE);
            let shown = ((local / (0.5 * bar)) as usize).min(7);
            for (i, (name, pin)) in WIRES.iter().enumerate().take(shown) {
                let y = 32 + i as i32 * 16;
                let hue = hsv(0.08 + i as f32 * 0.13, 0.6, 1.0);
                if shown == 7 && (local / TIMELINE.beat()) as usize % 7 == i {
                    c.fill_rect(14, y - 1, 140, 15, mix(hue, 0x000000, 0.7));
                }
                c.fill_rect(16, y + 2, 6, 9, hue);
                shadow_text(c, f, name, 28, y, 12, true, hue);
                shadow_text(c, f, pin, 76, y, 11, false, WHITE);
            }
        }
        3 => {
            Tunnel::new(SCREEN_W, SCREEN_H, 4).draw(c, t, 0.12);
            fade(c, 0.7, 0x02030a);
            tesseract(c, t, 258, 52, 30.0 + 6.0 * k, 0.55);
            draw_kit(
                c,
                &Shot {
                    yaw: 2.6 + (t * 0.3).sin() * 0.25,
                    dist: 7.0,
                    pivot_x: -1.0,
                    open: 1.0,
                    face: screen(t),
                    led: ORANGE,
                    t,
                },
                tex,
            );
            shadow_text(c, f, w.mirror, 8, 8, 14, true, WHITE);
            shadow_text(c, f, w.spec, 8, 26, 10, false, CYAN);
            scope(c, pcm, music::SAMPLE_RATE, t, 8, 132, 304, 30, 0.1);
        }
        _ => {
            background(c, t, 0.9, k);
            draw_kit(
                c,
                &Shot {
                    yaw: 0.7 + local * 0.4,
                    dist: 8.0,
                    pivot_x: 0.0,
                    open: 1.0 - smooth(2.0 * bar, 4.0 * bar, local) * 0.6,
                    face: Face::Off,
                    led: 0x000000,
                    t,
                },
                None,
            );
            shadow_text(
                c,
                f,
                w.free,
                (SCREEN_W - f.width(w.free, 20, true)) / 2,
                10,
                20,
                true,
                mix(ORANGE, WHITE, k),
            );
            shadow_text(
                c,
                f,
                w.free2,
                (SCREEN_W - f.width(w.free2, 12, false)) / 2,
                36,
                12,
                false,
                CYAN,
            );
            scroller(c, f, w.greets, local, 150);
        }
    }
    // Wipe between scenes, and fade the loop in and out.
    let edge = 0.6;
    if local < edge && scene > 0 {
        wipe(c, 1.0 - local / edge, 0x02030a);
    }
    if t < 0.5 {
        fade(c, 1.0 - t / 0.5, 0x000000);
    } else if t > length() - 0.5 {
        fade(c, 1.0 - (length() - t) / 0.5, 0x000000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scenes_add_up_to_the_music() {
        assert_eq!(SCENE_BARS.iter().sum::<u32>() as usize, music::BARS);
        assert_eq!(SCENE_BARS.len(), SCENES);
        assert!((length() - music::BARS as f32 * 4.0 * 60.0 / music::BPM).abs() < 1e-3);
    }

    #[test]
    fn jumping_goes_to_scene_starts_and_wraps() {
        let t = jump(0.0, 1);
        assert_eq!(scene_at(t).0, 1);
        assert_eq!(scene_at(jump(length() - 1.0, 1)).0, 0);
        assert_eq!(scene_at(jump(0.2, -1)).0, SCENES - 1);
    }

    #[test]
    fn the_wires_are_the_seven_of_the_ribbon() {
        assert_eq!(WIRES.len(), 7);
        assert!(WIRES.iter().any(|(n, _)| *n == "GND"));
    }
}
