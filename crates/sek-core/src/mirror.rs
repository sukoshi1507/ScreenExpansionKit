//! Mirror engine: copy the internal framebuffer, centred, onto the external panel, sending only the
//! band of rows that changed since the previous frame.

use std::io;

use crate::{
    fb::{FbSource, Geometry},
    panel::{Depth, Panel, PANEL_H, PANEL_W},
};

/// Rows `[lo, hi)` that differ between two frames, or `None` if they are identical.
/// Only the first `width_bytes` of each `stride`-byte row are compared.
pub fn changed_rows(
    prev: &[u8],
    cur: &[u8],
    stride: usize,
    width_bytes: usize,
) -> Option<(usize, usize)> {
    let rows = cur.len() / stride;
    let differs = |r: usize| {
        let (a, b) = (r * stride, r * stride + width_bytes);
        prev[a..b] != cur[a..b]
    };
    let lo = (0..rows).find(|&r| differs(r))?;
    let hi = (lo..rows).rev().find(|&r| differs(r))? + 1;
    Some((lo, hi))
}

/// RGB565 (little endian, as in the framebuffer) to 3 bytes with the 6 top bits significant.
#[inline]
pub fn rgb565_to_rgb(px: u16) -> [u8; 3] {
    let (r, g, b) = ((px >> 11) & 31, (px >> 5) & 63, px & 31);
    [
        ((r << 3) | (r >> 2)) as u8,
        ((g << 2) | (g >> 4)) as u8,
        ((b << 3) | (b >> 2)) as u8,
    ]
}

/// Build `rows` panel rows from framebuffer rows `[lo, hi)`, source centred horizontally.
pub fn build_band(
    cur: &[u8],
    g: Geometry,
    x0: usize,
    lo: usize,
    hi: usize,
    depth: Depth,
) -> Vec<u8> {
    let bpp = depth.bytes_per_px();
    let mut out = vec![0u8; (hi - lo) * PANEL_W * bpp];
    for (i, r) in (lo..hi).enumerate() {
        let src = &cur[r * g.stride..r * g.stride + g.width * 2];
        let dst = &mut out[(i * PANEL_W + x0) * bpp..(i * PANEL_W + x0 + g.width) * bpp];
        for (s, d) in src.as_chunks::<2>().0.iter().zip(dst.chunks_exact_mut(bpp)) {
            match depth {
                Depth::Bits16 => {
                    d[0] = s[1]; // framebuffer is little endian, the panel wants big endian
                    d[1] = s[0];
                }
                Depth::Bits18 => {
                    d.copy_from_slice(&rgb565_to_rgb(u16::from_le_bytes([s[0], s[1]])))
                }
            }
        }
    }
    out
}

pub struct Mirror {
    fb: FbSource,
    panel: Panel,
    prev: Vec<u8>,
    cur: Vec<u8>,
    have_prev: bool,
    x0: usize,
    y0: usize,
}

/// What one [`Mirror::step`] did.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Idle,
    Sent { rows: usize },
}

impl Mirror {
    pub fn new(fb: FbSource, panel: Panel) -> io::Result<Self> {
        let g = fb.geometry();
        if g.width > PANEL_W || g.height > PANEL_H {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "source {}x{} does not fit the {PANEL_W}x{PANEL_H} panel",
                    g.width, g.height
                ),
            ));
        }
        Ok(Self {
            fb,
            panel,
            prev: Vec::new(),
            cur: Vec::new(),
            have_prev: false,
            x0: (PANEL_W - g.width) / 2,
            y0: (PANEL_H - g.height) / 2,
        })
    }

    pub fn panel_mut(&mut self) -> &mut Panel {
        &mut self.panel
    }

    pub fn source_geometry(&self) -> Geometry {
        self.fb.geometry()
    }

    /// Force the next [`Mirror::step`] to resend everything.
    pub fn invalidate(&mut self) {
        self.have_prev = false;
    }

    pub fn step(&mut self) -> io::Result<Step> {
        let g = self.fb.geometry();
        self.fb.read_frame(&mut self.cur)?;
        let band = if self.have_prev {
            changed_rows(&self.prev, &self.cur, g.stride, g.width * 2)
        } else {
            Some((0, g.height))
        };
        let Some((lo, hi)) = band else {
            return Ok(Step::Idle);
        };
        let data = build_band(&self.cur, g, self.x0, lo, hi, self.panel.depth());
        self.panel.write_rows(self.y0 + lo, &data)?;
        std::mem::swap(&mut self.prev, &mut self.cur);
        self.have_prev = true;
        Ok(Step::Sent { rows: hi - lo })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: Geometry = Geometry {
        width: 4,
        height: 3,
        stride: 10,
    }; // 2 bytes of padding per row

    fn frame(fill: u8) -> Vec<u8> {
        vec![fill; G.frame_bytes()]
    }

    #[test]
    fn identical_frames_report_nothing() {
        assert_eq!(
            changed_rows(&frame(1), &frame(1), G.stride, G.width * 2),
            None
        );
    }

    #[test]
    fn finds_the_band_of_changed_rows() {
        let prev = frame(0);
        let mut cur = frame(0);
        cur[G.stride] = 9; // row 1
        assert_eq!(
            changed_rows(&prev, &cur, G.stride, G.width * 2),
            Some((1, 2))
        );
        cur[2 * G.stride + 3] = 9; // row 2
        assert_eq!(
            changed_rows(&prev, &cur, G.stride, G.width * 2),
            Some((1, 3))
        );
    }

    #[test]
    fn stride_padding_is_ignored() {
        let prev = frame(0);
        let mut cur = frame(0);
        cur[G.width * 2] = 7; // first padding byte of row 0
        assert_eq!(changed_rows(&prev, &cur, G.stride, G.width * 2), None);
    }

    #[test]
    fn rgb565_expands_to_full_range() {
        assert_eq!(rgb565_to_rgb(0xFFFF), [255, 255, 255]);
        assert_eq!(rgb565_to_rgb(0x0000), [0, 0, 0]);
        assert_eq!(rgb565_to_rgb(0xF800), [255, 0, 0]);
        assert_eq!(rgb565_to_rgb(0x07E0), [0, 255, 0]);
        assert_eq!(rgb565_to_rgb(0x001F), [0, 0, 255]);
    }

    #[test]
    fn band_16_bit_is_big_endian_and_centred() {
        let mut cur = frame(0);
        cur[0] = 0x1F; // pixel (0,0) = 0x001F little endian
        cur[1] = 0x00;
        let out = build_band(&cur, G, 2, 0, 1, Depth::Bits16);
        assert_eq!(out.len(), PANEL_W * 2);
        assert_eq!(&out[0..4], &[0, 0, 0, 0]); // left margin of 2 pixels
        assert_eq!(&out[4..6], &[0x00, 0x1F]); // big endian on the wire
        assert!(out[6..].iter().all(|&b| b == 0));
    }

    #[test]
    fn band_18_bit_uses_three_bytes_per_pixel() {
        let mut cur = frame(0);
        cur[0] = 0x00; // 0xF800 = red
        cur[1] = 0xF8;
        let out = build_band(&cur, G, 0, 0, 1, Depth::Bits18);
        assert_eq!(out.len(), PANEL_W * 3);
        assert_eq!(&out[0..3], &[255, 0, 0]);
    }
}
