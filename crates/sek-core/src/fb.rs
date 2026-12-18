//! The internal screen's framebuffer (`/dev/fb0`, 320x170 RGB565 on the CardputerZero).

use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

pub const DEFAULT_FB: &str = "/dev/fb0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geometry {
    pub width: usize,
    pub height: usize,
    /// Bytes per row, may be larger than `width * 2`.
    pub stride: usize,
}

impl Geometry {
    pub fn frame_bytes(&self) -> usize {
        self.stride * self.height
    }
}

pub struct FbSource {
    file: File,
    geometry: Geometry,
}

fn sysfs(name: &str, file: &str) -> io::Result<String> {
    Ok(
        std::fs::read_to_string(format!("/sys/class/graphics/{name}/{file}"))?
            .trim()
            .to_string(),
    )
}

impl FbSource {
    pub fn open(path: &str) -> io::Result<Self> {
        let name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "bad framebuffer path"))?;
        let bpp: usize = sysfs(name, "bits_per_pixel")?
            .parse()
            .map_err(io::Error::other)?;
        if bpp != 16 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!("framebuffer is {bpp} bit, only RGB565 (16 bit) is supported"),
            ));
        }
        let size = sysfs(name, "virtual_size")?;
        let (w, h) = size
            .split_once(',')
            .ok_or_else(|| io::Error::other("bad virtual_size"))?;
        let geometry = Geometry {
            width: w.parse().map_err(io::Error::other)?,
            height: h.parse().map_err(io::Error::other)?,
            stride: sysfs(name, "stride")?.parse().map_err(io::Error::other)?,
        };
        Ok(Self {
            file: File::open(path)?,
            geometry,
        })
    }

    pub fn geometry(&self) -> Geometry {
        self.geometry
    }

    /// Read the whole frame into `buf` (resized to `frame_bytes`).
    pub fn read_frame(&mut self, buf: &mut Vec<u8>) -> io::Result<()> {
        buf.resize(self.geometry.frame_bytes(), 0);
        self.file.seek(SeekFrom::Start(0))?;
        self.file.read_exact(buf)
    }
}
