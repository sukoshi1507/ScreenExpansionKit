//! The EXT 5 V rail. It is off by default on the CardputerZero and not persistent across reboots.

use std::{fs, io, path::Path};

pub const EXT_5V: &str = "/sys/class/leds/ext_5v_out/brightness";

/// Switch the EXT 5 V rail. The file is writable by the `gpio` group, no root needed.
pub fn set_ext_5v(on: bool) -> io::Result<()> {
    set_at(Path::new(EXT_5V), on)
}

pub fn ext_5v_is_on() -> io::Result<bool> {
    is_on_at(Path::new(EXT_5V))
}

pub fn set_at(path: &Path, on: bool) -> io::Result<()> {
    fs::write(path, if on { "1" } else { "0" })
}

pub fn is_on_at(path: &Path) -> io::Result<bool> {
    let v: u32 = fs::read_to_string(path)?
        .trim()
        .parse()
        .map_err(io::Error::other)?;
    Ok(v > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_reads_back() {
        let p = std::env::temp_dir().join(format!("sek-5v-{}", std::process::id()));
        set_at(&p, true).unwrap();
        assert!(is_on_at(&p).unwrap());
        fs::write(&p, "255\n").unwrap(); // the kernel reports the LED max brightness
        assert!(is_on_at(&p).unwrap());
        set_at(&p, false).unwrap();
        assert!(!is_on_at(&p).unwrap());
        fs::remove_file(&p).unwrap();
    }
}
