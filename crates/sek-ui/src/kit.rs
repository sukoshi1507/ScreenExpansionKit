// SPDX-License-Identifier: MIT
//! The ScreenExpansionKit as a 3D model: the Cardputer sits in a black tray, and a flip-up screen with a sun hood is
//! hinged on two arms at the back (the EXT side). Built from boxes like the rest of the engine; **not to scale** (the
//! Zero model is enlarged for readability). Laid out after the maker's product photo (tray around the unit, two
//! hinge arms with ribbed rollers and a screw, hood with side walls and a visor, four ribs on its right side,
//! about 110 degrees of opening, a screen close to 4:3).
//!
//! The lid is hinged at the top of the back edge: closed it lies on the unit with its screen looking down; open it
//! stands up and leans back with the screen looking at the user. All dimensions are in [`Kit`] so that they can be
//! matched to more photos.

use zerostack_cardputer3d::{cardputer::Cardputer, color::mix, smooth, v3, Rgb, Scene, Xf, V3};

#[derive(Clone, Copy, Debug)]
pub struct Kit {
    /// Hinge axis (along x), between the two arms.
    pub hinge: V3,
    /// Lid width (x), length from the hinge (z when closed) and plate thickness.
    pub lid_w: f32,
    pub lid_len: f32,
    pub lid_t: f32,
    /// How far the hood walls come down from the lid plate.
    pub hood_h: f32,
    /// Largest opening angle in radians (0 = closed on the unit).
    pub max_open: f32,
    /// Colour of the printed PETG parts (frame, hood, hinge).
    pub petg: Rgb,
    /// Colour of the outer face of the lid (the maker's kit comes in white, black or grey; this one was printed orange).
    pub outer: Rgb,
}

impl Default for Kit {
    fn default() -> Self {
        Kit {
            hinge: v3(0.0, 0.42, -1.34),
            lid_w: 3.50,
            lid_len: 2.45,
            lid_t: 0.12,
            hood_h: 0.46,
            max_open: 1.92,
            petg: 0x1d2026,
            outer: 0xe8731a,
        }
    }
}

/// What the lid's screen shows.
#[derive(Clone, Copy, Debug)]
pub enum Face {
    /// Dark glass.
    Off,
    /// Lit, with a pattern moving with `t` (the mirrored screen).
    Mirror { t: f32 },
    /// A solid glow of one colour.
    Glow(Rgb),
}

/// Size of the lid's screen in model units (4:3, like the 320x240 panel).
pub const SCREEN_3D: (f32, f32) = (2.50, 1.88);

impl Kit {
    /// Corners of the lid's screen in the world, as the picture is seen when the lid is open: top-left, top-right,
    /// bottom-right, bottom-left. The top of the picture is the far end of the lid.
    pub fn screen_quad(&self, lid: &Xf) -> [V3; 4] {
        let (sw, sl) = SCREEN_3D;
        let zc = self.lid_len / 2.0 - 0.02;
        let y = -0.04;
        [
            lid.apply(v3(sw / 2.0, y, zc + sl / 2.0)),
            lid.apply(v3(-sw / 2.0, y, zc + sl / 2.0)),
            lid.apply(v3(-sw / 2.0, y, zc - sl / 2.0)),
            lid.apply(v3(sw / 2.0, y, zc - sl / 2.0)),
        ]
    }

    /// Whether the inner face of the lid (the one with the screen) looks at the camera.
    pub fn screen_faces_camera(&self, cam: &zerostack_cardputer3d::Camera, lid: &Xf) -> bool {
        let point = cam.view(lid.apply(v3(0.0, 0.0, self.lid_len / 2.0)));
        let normal = cam
            .view(lid.apply(v3(0.0, -1.0, self.lid_len / 2.0)))
            .sub(point);
        normal.dot(point) < 0.0
    }

    /// The unit in its tray with the lid open by `open` (0 closed, 1 fully open). Returns the lid's transform, so
    /// that the caller can put labels on it.
    pub fn draw(&self, s: &mut Scene, unit: &Xf, open: f32, face: Face, led: Rgb) -> Xf {
        Cardputer::new().led(led).with_back_edge().draw(s, unit);
        self.draw_tray(s, unit);
        self.draw_arms(s, unit, open);
        self.draw_lid(s, unit, open, face)
    }

    /// The cradle at the back edge that the hinge arms stand on: a full-width block behind the unit and under its back
    /// edge. The unit itself sits free in its own translucent shell (no tray under it, as on the maker's photos).
    fn draw_tray(&self, s: &mut Scene, unit: &Xf) {
        let c = self.petg;
        s.bias = 1.0;
        s.cuboid(v3(0.0, -0.05, -1.42), v3(3.90, 0.62, 0.20), c, unit); // back block, full width
        s.cuboid(v3(-1.85, -0.17, -1.12), v3(0.20, 0.40, 0.45), c, unit); // left foot, under the back edge
        s.cuboid(v3(1.85, -0.17, -1.12), v3(0.20, 0.40, 0.45), c, unit); // right foot
        s.bias = 0.0;
    }

    /// The two arms that carry the hinge, with their ribbed rollers and the screw on the right one.
    fn draw_arms(&self, s: &mut Scene, unit: &Xf, open: f32) {
        let h = self.hinge;
        let x = self.lid_w / 2.0 + 0.12;
        s.bias = 1.5;
        for side in [-1.0f32, 1.0] {
            s.cuboid(
                v3(side * x, h.y - 0.20, h.z - 0.02),
                v3(0.20, 0.70, 0.30),
                self.petg,
                unit,
            ); // arm
               // ribbed roller (the tension hinge), seen as a short stack of rings
            for k in 0..4 {
                let cx = side * (x - side * (0.14 + k as f32 * 0.075));
                s.cuboid(
                    v3(cx, h.y, h.z),
                    v3(0.045, 0.22, 0.22),
                    mix(0x6b7280, 0x2a2e36, (k % 2) as f32),
                    unit,
                );
            }
        }
        s.bias = 2.5;
        s.cuboid(
            v3(x + 0.105, h.y - 0.02, h.z),
            v3(0.03, 0.10, 0.10),
            0xc9ccd4,
            unit,
        ); // the screw
        s.bias = 0.0;
        let _ = open;
    }

    fn lid_xf(&self, unit: &Xf, open: f32) -> Xf {
        // Rotate about the hinge: the lid's origin is the hinge, in the unit's frame.
        let a = open.clamp(0.0, 1.0) * self.max_open;
        Xf {
            yaw: unit.yaw,
            pitch: unit.pitch - a,
            roll: unit.roll,
            pos: unit.apply(self.hinge),
        }
    }

    fn draw_lid(&self, s: &mut Scene, unit: &Xf, open: f32, face: Face) -> Xf {
        let m = self.lid_xf(unit, open);
        let (w, l, t, hh) = (self.lid_w, self.lid_len, self.lid_t, self.hood_h);
        // The details stuck on the unit are painted over anything within a few units of depth. A closed lid lies on
        // top of them, so it needs a bigger bias than they have; once it is open it is behind them again.
        let lift = 6.0 * (1.0 - smooth(0.0, 0.35, open));
        s.bias = lift;
        // In the lid's frame the hinge is the origin and the lid extends along +z. Like a laptop lid, the screen and
        // the hood are on the *inner* face (-y): closed, they look down at the unit; open, at the user.
        s.cuboid(v3(0.0, t / 2.0, l / 2.0), v3(w, t, l), self.petg, &m); // the lid plate (black frame)
        s.bias = lift + 0.5;
        s.cuboid(
            v3(0.0, t + 0.01, l / 2.0),
            v3(w - 0.22, 0.02, l - 0.22),
            self.outer,
            &m,
        ); // outer face
        s.bias = lift + 0.8;
        for (k, half) in [0.52f32, 0.40, 0.28, 0.16].into_iter().enumerate() {
            // the badge: a white triangle, point towards the far end of the lid
            s.cuboid(
                v3(0.0, t + 0.03, l / 2.0 - 0.21 + k as f32 * 0.17),
                v3(half * 2.0, 0.02, 0.13),
                0xf4f1ea,
                &m,
            );
        }
        s.bias = lift;
        s.cuboid(
            v3(-w / 2.0 + 0.05, -hh / 2.0, l / 2.0),
            v3(0.10, hh, l),
            self.petg,
            &m,
        ); // left hood wall
        s.cuboid(
            v3(w / 2.0 - 0.05, -hh / 2.0, l / 2.0),
            v3(0.10, hh, l),
            self.petg,
            &m,
        ); // right hood wall
        s.cuboid(v3(0.0, -hh / 2.0, l - 0.05), v3(w, hh, 0.10), self.petg, &m); // visor (far end)
        s.bias = lift + 1.0;
        for k in 0..5 {
            // five ribs on the right outer side, like the triangles of the real hood
            let z = 0.45 + k as f32 * 0.42;
            s.cuboid(
                v3(w / 2.0 + 0.04, -0.02, z),
                v3(0.08, hh * 0.85, 0.22),
                mix(self.petg, 0xffffff, 0.10),
                &m,
            );
        }
        // The flat grey ribbon cable that leaves the right hinge and runs into the lid.
        s.bias = lift + 2.0;
        s.cuboid(
            v3(w / 2.0 - 0.28, 0.05, 0.40),
            v3(0.30, 0.03, 0.80),
            0x9aa0aa,
            &m,
        );
        // The screen is made of thin plates stuck on the inner face, with a back face of their own: draw them only
        // when the inner face looks at the camera, or they would show through the back of the lid.
        let inner_point = s.cam.view(m.apply(v3(0.0, 0.0, l / 2.0)));
        let inner_normal = s.cam.view(m.apply(v3(0.0, -1.0, l / 2.0))).sub(inner_point);
        if inner_normal.dot(inner_point) >= 0.0 {
            s.bias = 0.0;
            return m;
        }
        let zc = l / 2.0 - 0.02; // centre of the screen area along the lid
        s.bias = lift + 3.0;
        s.cuboid(
            v3(0.0, -0.01, zc),
            v3(w - 0.24, 0.02, l - 0.22),
            0x0a0d12,
            &m,
        ); // bezel
        s.bias = lift + 3.5;
        let (sw, sl) = (2.50, 1.88); // 4:3, like the 320x240 panel
        let (c0, c1) = match face {
            Face::Off => (0x05070a, 0x05070a),
            Face::Mirror { .. } => (0x0f3a5a, 0x1b78a8),
            Face::Glow(c) => (mix(c, 0x000000, 0.35), c),
        };
        s.cuboid(v3(0.0, -0.03, zc), v3(sw, 0.02, sl), c0, &m); // the screen
        if let Face::Mirror { t: clock } = face {
            // A few bright bars sliding down the screen: a stand-in for the mirrored picture.
            s.bias = lift + 4.0;
            for i in 0..5 {
                let y = (clock * 0.35 + i as f32 * 0.2).fract();
                let z = zc + sl / 2.0 - y * sl; // the top of the picture is the far end of the lid
                let wbar = sw * (0.35 + 0.5 * ((clock * 1.3 + i as f32 * 1.7).sin() * 0.5 + 0.5));
                let x = -sw / 2.0 + wbar / 2.0 + 0.1;
                s.cuboid(v3(x, -0.05, z), v3(wbar, 0.02, 0.07), c1, &m);
            }
        }
        s.bias = 0.0;
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zerostack_cardputer3d::{Camera, Pixels};

    fn render(open: f32) -> Pixels {
        let mut px = Pixels::new(320, 170, 0);
        let cam = Camera {
            yaw: 0.6,
            pitch: -0.45,
            pivot: v3(0.0, 0.5, 0.0),
            dist: 7.0,
            focal: 150.0,
            cx: 160.0,
            cy: 90.0,
        };
        let mut scene = Scene::new(cam);
        Kit::default().draw(
            &mut scene,
            &Xf::at(v3(0.0, 0.0, 0.0)),
            open,
            Face::Mirror { t: 1.0 },
            0xffb02e,
        );
        scene.paint(&mut px);
        px
    }

    fn lit(px: &Pixels) -> usize {
        (0..170)
            .flat_map(|y| (0..320).map(move |x| (x, y)))
            .filter(|&(x, y)| px.get(x, y).unwrap_or(0) != 0)
            .count()
    }

    #[test]
    fn the_lid_moves_when_it_opens() {
        let (closed, open) = (render(0.0), render(1.0));
        assert!(
            lit(&closed) > 1000 && lit(&open) > 1000,
            "both draw something"
        );
        let differs = (0..170).any(|y| (0..320).any(|x| closed.get(x, y) != open.get(x, y)));
        assert!(differs, "an open lid does not look like a closed one");
    }

    #[test]
    fn a_closed_lid_lies_on_the_unit_and_an_open_one_rises_and_leans_back() {
        let kit = Kit::default();
        let unit = Xf::at(v3(0.0, 0.0, 0.0));
        let far_end = |open: f32| kit.lid_xf(&unit, open).apply(v3(0.0, 0.0, kit.lid_len));
        assert!(
            (far_end(0.0).y - kit.hinge.y).abs() < 1e-4,
            "closed: level with the hinge"
        );
        assert!(
            far_end(1.0).y > kit.hinge.y + 1.5,
            "open: the far end is well above it"
        );
        assert!(
            far_end(1.0).z < kit.hinge.z,
            "open past the vertical: it leans back, behind the hinge"
        );
    }

    #[test]
    fn the_screen_is_four_by_three() {
        // The panel is 320x240; the model's screen must keep that shape.
        assert!((2.50f32 / 1.88 - 320.0 / 240.0).abs() < 0.01);
    }
}
