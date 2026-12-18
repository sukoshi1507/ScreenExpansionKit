//! Renders the kit closed, half open and open, side by side, to a PPM: `cargo run -p sek-ui --example kit_preview -- out.ppm [yaw]`
use sek_ui::kit::{Face, Kit};
use zerostack_cardputer3d::{demo::fx::background, v3, Camera, Pixels, Scene, Xf};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "kit.ppm".into());
    let yaw: f32 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.6);
    let kit = Kit::default();
    let mut sheet = Pixels::new(960, 170, 0);
    for (i, open) in [0.0f32, 0.5, 1.0].into_iter().enumerate() {
        let mut px = Pixels::new(320, 170, 0);
        background(&mut px, 1.0, 0.6, 0.0);
        let cam = Camera {
            yaw,
            pitch: -0.40,
            pivot: v3(0.0, 0.7, 0.0),
            dist: 8.0,
            focal: 160.0,
            cx: 160.0,
            cy: 90.0,
        };
        let mut scene = Scene::new(cam);
        kit.draw(
            &mut scene,
            &Xf::at(v3(0.0, 0.0, 0.0)),
            open,
            Face::Mirror { t: 1.0 },
            0xffb02e,
        );
        scene.paint(&mut px);
        for y in 0..170 {
            for x in 0..320 {
                if let Some(c) = px.get(x, y) {
                    use zerostack_cardputer3d::Surface;
                    sheet.set(x + i as i32 * 320, y, c);
                }
            }
        }
    }
    std::fs::write(out, sheet.to_ppm()).unwrap();
}
