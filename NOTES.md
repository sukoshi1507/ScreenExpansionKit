# Hardware notes

What was learned bringing the external screen of the flip-up kit up on a CardputerZero (Gh0st OS, Debian 13
trixie, kernel 6.18), including the dead ends, so that nobody has to repeat them. The code that results from it is
in `crates/sek-core/src/panel.rs` and `power.rs`.

## The screen

| | |
|---|---|
| Panel | **320x240**, landscape, ILI9488-compatible, SPI 4 wires, **no MISO** |
| Listings and guides say | "ILI9488 480x320". **Wrong for this module** (reference: AndyAiCardputer/zx-spectrum-cardputer-external, discussion 1, whose init sequence works) |
| Supply | the **EXT 5 V rail, off by default** |
| Logic level | not checked (the module's VCC is on a 5 V pin, no damage seen) |

### Wiring (EXT 2.54-14P header; pinout from docs.m5stack.com/en/CardputerZero)

| Wire | EXT pin | CM0 GPIO | Linux side |
|---|---|---|---|
| SCK | 7 | G11 | SPI0 CLK (shared with the built-in screen) |
| MOSI | 9 | G10 | SPI0 MOSI (shared) |
| CS | 13 | G7 | SPI0 CS1, `/dev/spidev0.1` |
| DC | 5 | G22 | plain GPIO (libgpiod) |
| RST | 1 | G26 | plain GPIO (libgpiod) |
| VCC / GND | 6 (or 2) / 4 | | 5VOUT is pin 6 |

Pins 1 and 3 (HAT_P0/P1) are G26/G23 by default (M5IOE1 `PYG1_HAT_SW` low).

## Settings that work

- **Power**: `echo 1 > /sys/class/leds/ext_5v_out/brightness` (group `gpio`, no root). Not persistent: back to 0
  at boot. Without it the screen is completely dark.
- **Init** (from the discussion above): hardware reset, `SWRESET`, `C0 17 15`, `C1 41`, `C5 00 12 80`, `B1 A0`,
  `B4 02`, `B6 02 22 3B`, `B7 C6`, `F7 A9 51 2C 82`, `COLMOD`, `MADCTL 0x88`, **`INVON 0x21`**, `SLPOUT` (+120 ms),
  `DISPON`, +300 ms. Clear the screen twice: the first frame after the init can be partly lost.
- **`INVON` is required**: without it the colours are inverted.
- **`MADCTL 0x88`** is upright landscape (`0x48` is rotated by 180 degrees, `0x08`/`0xC8` mirror the picture).
  Do not use the `MV` bit (0x20): the window does not land where you expect.
- **Window**: `CASET 0..319`, `PASET 0..239`, `RAMWR`.
- **`COLMOD`**: `0x66` (18 bits, 3 bytes per pixel) or **`0x55` (16 bits, RGB565)**, which this module accepts with
  correct colours and a third less data.
- **SPI**: mode 0, **50 MHz** with no visible noise (40 and 20 MHz are fine too). Chunks of 4096 bytes in 16 bits
  (4095 in 18 bits, a multiple of 3); `spidev` `bufsiz` is 4096.
- **Time to send one 320x170 picture**: 18 bits at 20 MHz 69 ms; at 40 MHz 36 ms; 16 bits at 40 MHz 24 ms; 16 bits
  at 50 MHz 19 ms (when the bus is quiet).

## Pitfalls

1. **The advertised resolution is wrong.** Writing 480 rows into a 240-row memory wraps them onto the top. Symptoms:
   only the bottom corners stay, bands are cut, the picture "degrades". Wrong suspects that cost time: SPI speed,
   chip select, noise from the shared bus, the `RAMWR` handling. **The decisive test**: six horizontal colour bands.
2. **"Nothing happens" is the 5 V rail**, not a driver problem.
3. The small notch on a corner of a test pattern is the **protective film** of the screen.
4. Over `ssh`, `pkill -f <script>` and `pgrep -f` match their own command line. Use `systemctl --user is-active`.
5. Checking a screen with a webcam: auto-exposure saturates a lit screen to white. Lock it
   (`v4l2-ctl -c auto_exposure=1 -c exposure_time_absolute=25 -c backlight_compensation=0`) and restore it after
   (`auto_exposure=3`, `backlight_compensation=3`).

## The mirror

- Reads `/dev/fb0` (built-in screen: ST7789, 320x170, RGB565, stride 640), centres it in the 320x240 (35 black
  rows above and below, no scaling) and sends only the band of rows that changed, at most 30 times a second.
- Starting it switches the 5 V on; stopping it puts the panel to sleep, turns G22 and G26 back into inputs and cuts
  the 5 V, so the EXT port is free for another module (not tried with a real LoRa module yet).
- `screenexpansion-service --bench` times reading, building and sending a frame.

### Why it is not smoother

`spi0` is **shared** between the built-in screen (CS0) and the external one (CS1), so transfers take turns. During a
50 fps video the built-in screen alone pushes about 5 MB/s; the external screen only gets the bus time left,
**about 10 to 20 updates a second**, whatever the language. Send times also vary by a factor of 5 with the bus
load (24 ms, then 126 ms for the same picture), so always compare A and B in the same minute.

Updates delivered in 30 s under a video:

| Service | Updates |
|---|---|
| Python prototype (in the git history before 0.1.0), 16 bits, 40 MHz | 219, 225 |
| Rust, 16 bits, 40 MHz | 264 to 285 |
| Rust, 16 bits, **50 MHz** (default) | **302, 305** |

Ideas left: send less (smaller area), a bigger `spidev` `bufsiz` (root), grouped ioctls instead of many `write`s, a
lighter source. Not done: TE sync (tearing is possible), scaling, rotation, brightness, sleeping the built-in screen.

## Design decisions

- **Freeing the port always cuts the 5 V.** It saves power, and software that uses a module on the EXT port sets the
  port up itself. There is no "leave it on" option.
- **The service lives outside the Gh0st OS sandbox**, as a systemd user service. The app only starts, stops and
  enables it, and frees the port.
- The help is a demo on purpose (see `crates/sek-ui/src/demo.rs`): five scenes timed to a 32-bar, 140 BPM chiptune,
  with a 3D model of the kit whose screen shows the demo itself.
