//! The external panel: 320x240, ILI9488-compatible controller, SPI mode 0, DC and RST on GPIO.
//!
//! Wiring (EXT 2.54-14P): SCK G11, MOSI G10, CS G7 (`/dev/spidev0.1`), DC G22, RST G26.
//! Settings found on the real hardware: INVON, MADCTL 0x88 (upright landscape), COLMOD 0x55
//! (16 bit) or 0x66 (18 bit, 3 bytes per pixel).

use std::{io, io::Write, thread::sleep, time::Duration};

use gpiocdev::{line::Value, Request};
use spidev::{SpiModeFlags, Spidev, SpidevOptions};

pub const PANEL_W: usize = 320;
pub const PANEL_H: usize = 240;

const SPI_DEV: &str = "/dev/spidev0.1";
const GPIO_CHIP: &str = "/dev/gpiochip0";
const DC: u32 = 22;
const RST: u32 = 26;
const MADCTL: u8 = 0x88;

/// Colour depth on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// RGB565, 2 bytes per pixel, big endian. Faster, accepted by this panel.
    Bits16,
    /// 18 bit colour sent as 3 bytes per pixel (top 6 bits of each byte used).
    Bits18,
}

impl Depth {
    pub fn bytes_per_px(self) -> usize {
        match self {
            Depth::Bits16 => 2,
            Depth::Bits18 => 3,
        }
    }
    fn colmod(self) -> u8 {
        match self {
            Depth::Bits16 => 0x55,
            Depth::Bits18 => 0x66,
        }
    }
    /// spidev transfers are limited to 4096 bytes: stay on a whole number of pixels.
    fn chunk(self) -> usize {
        match self {
            Depth::Bits16 => 4096,
            Depth::Bits18 => 4095,
        }
    }
}

fn gpio_err(e: gpiocdev::Error) -> io::Error {
    io::Error::other(e)
}

pub struct Panel {
    spi: Spidev,
    gpio: Request,
    depth: Depth,
}

impl Panel {
    /// Open the SPI device and the DC/RST lines. Does not touch the panel yet: call [`Panel::init`].
    pub fn open(speed_hz: u32, depth: Depth) -> io::Result<Self> {
        let mut spi = Spidev::open(SPI_DEV)?;
        let options = SpidevOptions::new()
            .bits_per_word(8)
            .max_speed_hz(speed_hz)
            .mode(SpiModeFlags::SPI_MODE_0)
            .build();
        spi.configure(&options)?;
        let gpio = Request::builder()
            .on_chip(GPIO_CHIP)
            .with_consumer("screenexpansion")
            .with_lines(&[DC, RST])
            .as_output(Value::Active)
            .request()
            .map_err(gpio_err)?;
        Ok(Self { spi, gpio, depth })
    }

    /// Hand the DC and RST lines back as inputs, so another module can use the port.
    pub fn release_lines(&self) -> io::Result<()> {
        let mut cfg = self.gpio.config();
        cfg.as_input();
        self.gpio.reconfigure(&cfg).map_err(gpio_err)
    }

    pub fn depth(&self) -> Depth {
        self.depth
    }

    fn set(&self, line: u32, v: Value) -> io::Result<()> {
        self.gpio.set_value(line, v).map_err(gpio_err)
    }

    fn cmd(&mut self, c: u8, data: &[u8]) -> io::Result<()> {
        self.set(DC, Value::Inactive)?;
        self.spi.write_all(&[c])?;
        if !data.is_empty() {
            self.set(DC, Value::Active)?;
            self.spi.write_all(data)?;
        }
        Ok(())
    }

    /// Hardware reset then the initialisation sequence; leaves a black screen on.
    pub fn init(&mut self) -> io::Result<()> {
        self.set(RST, Value::Active)?;
        sleep(Duration::from_millis(20));
        self.set(RST, Value::Inactive)?;
        sleep(Duration::from_millis(20));
        self.set(RST, Value::Active)?;
        sleep(Duration::from_millis(150));
        self.cmd(0x01, &[])?; // SWRESET
        sleep(Duration::from_millis(150));
        self.cmd(0xC0, &[0x17, 0x15])?;
        self.cmd(0xC1, &[0x41])?;
        self.cmd(0xC5, &[0x00, 0x12, 0x80])?;
        self.cmd(0xB1, &[0xA0])?;
        self.cmd(0xB4, &[0x02])?;
        self.cmd(0xB6, &[0x02, 0x22, 0x3B])?;
        self.cmd(0xB7, &[0xC6])?;
        self.cmd(0xF7, &[0xA9, 0x51, 0x2C, 0x82])?;
        self.cmd(0x3A, &[self.depth.colmod()])?;
        self.cmd(0x36, &[MADCTL])?;
        self.cmd(0x21, &[])?; // INVON: this module needs it, colours are inverted otherwise
        self.cmd(0x11, &[])?; // SLPOUT
        sleep(Duration::from_millis(120));
        self.cmd(0x29, &[])?; // DISPON
        sleep(Duration::from_millis(300));
        // The first frame after power-up can be partly lost: clear twice.
        self.clear()?;
        sleep(Duration::from_millis(100));
        self.clear()
    }

    pub fn clear(&mut self) -> io::Result<()> {
        let black = vec![0u8; PANEL_W * PANEL_H * self.depth.bytes_per_px()];
        self.write_rows(0, &black)
    }

    /// Write whole rows starting at panel row `y0`. `data` is `rows * PANEL_W * bytes_per_px` bytes.
    pub fn write_rows(&mut self, y0: usize, data: &[u8]) -> io::Result<()> {
        let row_bytes = PANEL_W * self.depth.bytes_per_px();
        if data.is_empty() || !data.len().is_multiple_of(row_bytes) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a whole number of rows",
            ));
        }
        let rows = data.len() / row_bytes;
        if y0 + rows > PANEL_H {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "rows outside the panel",
            ));
        }
        let (ye, xe) = (y0 + rows - 1, PANEL_W - 1);
        self.cmd(0x2A, &[0, 0, (xe >> 8) as u8, xe as u8])?;
        self.cmd(
            0x2B,
            &[(y0 >> 8) as u8, y0 as u8, (ye >> 8) as u8, ye as u8],
        )?;
        self.cmd(0x2C, &[])?;
        self.set(DC, Value::Active)?;
        for chunk in data.chunks(self.depth.chunk()) {
            self.spi.write_all(chunk)?;
        }
        Ok(())
    }

    /// Put the panel to sleep (display off + sleep in). Used before handing the port to something else.
    pub fn sleep_display(&mut self) -> io::Result<()> {
        self.cmd(0x28, &[])?; // DISPOFF
        self.cmd(0x10, &[])?; // SLPIN
        sleep(Duration::from_millis(120));
        Ok(())
    }
}
