# ScreenExpansionKit

External SPI screen for the **M5Stack CardputerZero**: the 3D-printed flip-stand kit sold for the
Cardputer ADV, plugged on the EXT 2.54-14P header. Mirrors the internal screen onto it, and frees the
port again when you want to use it for something else (a LoRa module, for instance).

Status: working proof of concept in Python (`tools/`). A Rust rewrite (core library, service, app) is
the next step. Everything learned on the hardware is in [NOTES.md](NOTES.md).

- Panel: **320x240**, ILI9488-compatible init, SPI mode 0 at 40 MHz, 16-bit colour, `MADCTL 0x88`, `INVON`
- Needs the EXT 5 V rail: `echo 1 > /sys/class/leds/ext_5v_out/brightness`
- Wiring: SCK G11, MOSI G10, CS G7 (`/dev/spidev0.1`), DC G22, RST G26

License: MIT
