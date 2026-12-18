//! Renders frames of the help demo into a PPM sheet: `cargo run -p sek-ui --example demo_preview -- out.ppm T1 T2 ...`
use sek_ui::{demo, music, Canvas, Fonts, Lang, SCREEN_H, SCREEN_W};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "demo.ppm".into());
    let times: Vec<f32> = args.filter_map(|s| s.parse().ok()).collect();
    let times = if times.is_empty() {
        vec![3.0, 9.0, 20.0, 31.0, 42.0, 53.0]
    } else {
        times
    };
    let fonts = Fonts::load(Lang::Fr).expect("fonts");
    let pcm = music::pcm();
    let cols = 3usize;
    let rows = times.len().div_ceil(cols);
    let (w, h) = (SCREEN_W as usize, SCREEN_H as usize);
    let mut sheet = vec![0u8; cols * w * rows * h * 3];
    for (i, t) in times.iter().enumerate() {
        let mut c = Canvas::new(SCREEN_W, SCREEN_H, 0);
        demo::draw(&mut c, &fonts, Lang::Fr, *t, pcm);
        let rgba = c.to_rgba();
        let (ox, oy) = ((i % cols) * w, (i / cols) * h);
        for y in 0..h {
            for x in 0..w {
                let s = (y * w + x) * 4;
                let d = ((oy + y) * cols * w + ox + x) * 3;
                sheet[d..d + 3].copy_from_slice(&rgba[s..s + 3]);
            }
        }
    }
    let mut file = format!("P6\n{} {}\n255\n", cols * w, rows * h).into_bytes();
    file.extend(sheet);
    std::fs::write(out, file).expect("write");
}
