//! Renders the app icon (the open kit on a dark tile) to a PPM: `cargo run -p sek-ui --example icon -- out.ppm [size]`
use sek_ui::kit::{Face, Kit};
use zerostack_cardputer3d::{v3, Camera, Pixels, Scene, Xf};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "icon.ppm".into());
    let n: i32 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(128);
    let mut px = Pixels::new(n, n, 0x0b1020);
    let k = n as f32 / 128.0;
    let cam = Camera {
        yaw: 2.55,
        pitch: -0.38,
        pivot: v3(0.0, 0.9, 0.0),
        dist: 7.2,
        focal: 150.0 * k,
        cx: n as f32 / 2.0,
        cy: n as f32 * 0.52,
    };
    let mut scene = Scene::new(cam);
    Kit::default().draw(
        &mut scene,
        &Xf::at(v3(0.0, 0.0, 0.0)),
        1.0,
        Face::Mirror { t: 1.0 },
        0xffb02e,
    );
    scene.paint(&mut px);
    let mut file = format!("P6\n{n} {n}\n255\n").into_bytes();
    for y in 0..n {
        for x in 0..n {
            let c = px.get(x, y).unwrap_or(0);
            file.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
    }
    std::fs::write(out, file).expect("write");
}
