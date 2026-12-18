# ScreenExpansionKit

A second screen for the **M5Stack CardputerZero**: the 3D-printed flip-up display kit sold for the Cardputer ADV
([the one I bought on AliExpress](https://fr.aliexpress.com/item/1005013681395014.html)), plugged on the **EXT**
header. This project mirrors the Zero's built-in screen onto it, and frees the port again
when you want it for something else (a LoRa module, for instance).

- **Service** (`screenexpansion-service`): drives the external 320x240 SPI screen and mirrors `/dev/fb0` onto it.
  16-bit colour at 50 MHz, only the changed rows are sent. A systemd *user* service, outside the Gh0st OS sandbox.
  Switching it off puts the panel to sleep, releases the GPIO lines and cuts the EXT 5 V rail.
- **App** (`screenexpansion`): turn the mirror on and off, start it at boot, free the EXT port. French and English,
  Z/C/F/X work as arrows. The help is a small demoscene with an original chiptune and a 3D model of the kit whose
  screen shows the demo itself.
- Rust, statically linked, arm64. Install the `.deb` from the [releases](../../releases):
  `sudo dpkg -i ScreenExpansionKit_0.1.0_rev1_arm64.deb`

## What to know

- The panel is **320x240**, not the 480x320 of the usual ILI9488 listings. It needs an ILI9488-compatible init,
  display inversion on (`INVON`), `MADCTL 0x88`, SPI mode 0.
- The EXT 5 V rail is **off by default** (`/sys/class/leds/ext_5v_out/brightness`). The service switches it on.
- The built-in screen and this one share the `spi0` bus, so they take turns: under a 50 fps video the external
  screen gets around 10 to 20 updates a second.
- Wiring (EXT header): SCK G11 (pin 7), MOSI G10 (pin 9), CS G7 (pin 13, `/dev/spidev0.1`), DC G22 (pin 5),
  RST G26 (pin 1), 5 V (pin 6), GND (pin 4). No MISO.

Everything learned on the hardware, including the dead ends, is in [NOTES.md](NOTES.md). Changes are in
[CHANGELOG.md](CHANGELOG.md).

## Build

```sh
cargo test                      # 42 tests
packaging/build-deb.sh          # needs the aarch64 Rust target and aarch64-linux-gnu-gcc
cargo run -p sek-ui --example demo_preview -- out.ppm 10 20 30   # frames of the help demo, no device needed
```

Crates: `sek-core` (panel driver, mirror engine, service control), `sek-service`, `sek-ui` (canvas, fonts, 3D kit
model, demo, music), `sek-app`. The 3D and demoscene parts come from
[zerostack-cardputer3d](https://github.com/sukoshi1507/zerostack-cardputer3d).

The Python proof of concept that came first is in the git history, before 0.1.0.

Not affiliated with M5Stack or with the seller of the kit. Tested on one CardputerZero with one kit, on Gh0st OS.

License: MIT
