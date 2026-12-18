//! Times the help demo's frames per scene: `cargo run --release -p sek-ui --example demo_bench`
use sek_ui::{demo, music, Canvas, Fonts, Lang, SCREEN_H, SCREEN_W};
use std::time::Instant;

fn main() {
    let fonts = Fonts::load(Lang::Fr).expect("fonts");
    let pcm = music::pcm();
    let mut c = Canvas::new(SCREEN_W, SCREEN_H, 0);
    let len = demo::length();
    let n = 120;
    for scene in 0..demo::SCENES {
        let start = [0.0, 6.9, 20.6, 34.3, 48.0][scene];
        let span = [6.9, 13.7, 13.7, 13.7, 6.9][scene];
        let (mut total, mut worst) = (0.0f64, 0.0f64);
        for i in 0..n {
            let t = (start + span * (i as f32 + 0.5) / n as f32).min(len);
            let s = Instant::now();
            demo::draw(&mut c, &fonts, Lang::Fr, t, pcm);
            let _ = c.to_rgb565();
            let ms = s.elapsed().as_secs_f64() * 1000.0;
            total += ms;
            worst = worst.max(ms);
        }
        println!(
            "scene {}: {:.1} ms average, {:.1} ms worst",
            scene + 1,
            total / n as f64,
            worst
        );
    }
}
