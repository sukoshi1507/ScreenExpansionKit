#!/usr/bin/env python3
"""Mirror the Cardputer Zero internal framebuffer (/dev/fb0, 320x170 RGB565)
onto the external SPI screen on the EXT header (320x240 panel, 18-bit colour).

Wiring (EXT 2.54-14P): SCK=G11 MOSI=G10 CS=G7 (/dev/spidev0.1) DC=G22 RST=G26.
Panel settings found on the real hardware: 320x240, COLMOD 0x66, INVON,
MADCTL 0x88 (upright landscape).  The 5V EXT rail must be on
(/sys/class/leds/ext_5v_out/brightness = 1); this script enables it unless
--no-power is given.

The 170-row source is centred in the 240-row panel (35 black rows top/bottom),
and only the rows that changed since the previous frame are sent.
"""
import argparse
import signal
import sys
import time

import gpiod
import numpy as np
import spidev
from gpiod.line import Direction, Value

DC, RST = 22, 26
PW, PH = 320, 240          # panel
FB_PATH = "/dev/fb0"
LED_5V = "/sys/class/leds/ext_5v_out/brightness"
MADCTL = 0x88

ap = argparse.ArgumentParser()
ap.add_argument("--fps", type=float, default=30, help="max polling rate")
ap.add_argument("--speed", type=int, default=40_000_000, help="SPI Hz")
ap.add_argument("--depth", type=int, choices=(16, 18), default=16,
                help="colour depth on the wire: 18 (3 B/px, safe) or 16 (2 B/px, faster)")
ap.add_argument("--no-power", action="store_true", help="do not touch the 5V rail")
ap.add_argument("--fb", default=FB_PATH)
args = ap.parse_args()


def fb_geometry(fb):
    name = fb.rsplit("/", 1)[-1]
    base = f"/sys/class/graphics/{name}"
    w, h = (int(v) for v in open(f"{base}/virtual_size").read().split(","))
    bpp = int(open(f"{base}/bits_per_pixel").read())
    stride = int(open(f"{base}/stride").read())
    if bpp != 16:
        sys.exit(f"unsupported framebuffer depth {bpp} (expected 16)")
    return w, h, stride


SW, SH, STRIDE = fb_geometry(args.fb)
if SW > PW or SH > PH:
    sys.exit(f"source {SW}x{SH} larger than panel {PW}x{PH}")
X0, Y0 = (PW - SW) // 2, (PH - SH) // 2

if not args.no_power:
    open(LED_5V, "w").write("1")
    time.sleep(0.5)

req = gpiod.request_lines(
    "/dev/gpiochip0", consumer="ili9488-mirror",
    config={p: gpiod.LineSettings(direction=Direction.OUTPUT,
                                  output_value=Value.ACTIVE) for p in (DC, RST)})
spi = spidev.SpiDev()
spi.open(0, 1)
spi.mode = 0
spi.max_speed_hz = args.speed


def cmd(c, data=()):
    req.set_value(DC, Value.INACTIVE)
    spi.xfer2([c])
    if data:
        req.set_value(DC, Value.ACTIVE)
        spi.xfer2(list(data))


def write_rows(y0, rows):
    """rows: (n, PW, 3) uint8 for depth 18, or (n, PW) big-endian uint16 for depth 16."""
    n = rows.shape[0]
    cmd(0x2A, (0, 0, (PW - 1) >> 8, (PW - 1) & 255))
    cmd(0x2B, (y0 >> 8, y0 & 255, (y0 + n - 1) >> 8, (y0 + n - 1) & 255))
    cmd(0x2C)
    req.set_value(DC, Value.ACTIVE)
    buf = rows.tobytes()
    step = 4095 if args.depth == 18 else 4096   # multiple of bytes per pixel
    for i in range(0, len(buf), step):
        spi.writebytes2(buf[i:i + step])


def init_panel():
    req.set_value(RST, Value.ACTIVE); time.sleep(.02)
    req.set_value(RST, Value.INACTIVE); time.sleep(.02)
    req.set_value(RST, Value.ACTIVE); time.sleep(.15)
    cmd(0x01); time.sleep(.15)
    cmd(0xC0, (0x17, 0x15)); cmd(0xC1, (0x41,)); cmd(0xC5, (0x00, 0x12, 0x80))
    cmd(0xB1, (0xA0,)); cmd(0xB4, (0x02,)); cmd(0xB6, (0x02, 0x22, 0x3B))
    cmd(0xB7, (0xC6,)); cmd(0xF7, (0xA9, 0x51, 0x2C, 0x82))
    cmd(0x3A, (0x66 if args.depth == 18 else 0x55,)); cmd(0x36, (MADCTL,)); cmd(0x21)
    cmd(0x11); time.sleep(.12); cmd(0x29); time.sleep(.3)
    black = (np.zeros((PH, PW, 3), np.uint8) if args.depth == 18
             else np.zeros((PH, PW), ">u2"))
    write_rows(0, black); time.sleep(.1); write_rows(0, black)


def rgb565_to_rgb(raw):
    v = raw.astype(np.uint16)
    r = (v >> 11) & 31
    g = (v >> 5) & 63
    b = v & 31
    out = np.empty(v.shape + (3,), np.uint8)
    out[..., 0] = (r << 3) | (r >> 2)
    out[..., 1] = (g << 2) | (g >> 4)
    out[..., 2] = (b << 3) | (b >> 2)
    return out


stop = False


def on_signal(*_):
    global stop
    stop = True


signal.signal(signal.SIGTERM, on_signal)
signal.signal(signal.SIGINT, on_signal)

fb = open(args.fb, "rb", buffering=0)
frame_bytes = STRIDE * SH
prev = None
sent_frames = sent_rows = 0
t_report = time.time()
period = 1.0 / args.fps

try:
    init_panel()
    print(f"mirroring {args.fb} {SW}x{SH} -> panel {PW}x{PH} at offset ({X0},{Y0})",
          flush=True)
    while not stop:
        t = time.time()
        fb.seek(0)
        data = fb.read(frame_bytes)
        if len(data) == frame_bytes:
            cur = np.frombuffer(data, np.uint16).reshape(SH, STRIDE // 2)[:, :SW]
            if prev is None:
                changed = np.arange(SH)
            else:
                changed = np.flatnonzero((cur != prev).any(axis=1))
            if changed.size:
                lo, hi = int(changed[0]), int(changed[-1]) + 1
                if args.depth == 18:
                    band = np.zeros((hi - lo, PW, 3), np.uint8)
                    band[:, X0:X0 + SW] = rgb565_to_rgb(cur[lo:hi])
                else:                      # RGB565 straight from the framebuffer
                    band = np.zeros((hi - lo, PW), ">u2")
                    band[:, X0:X0 + SW] = cur[lo:hi]
                write_rows(Y0 + lo, band)
                sent_frames += 1
                sent_rows += hi - lo
                prev = cur.copy()
        if time.time() - t_report >= 30:
            print(f"{sent_frames} updates, {sent_rows} rows in 30 s", flush=True)
            sent_frames = sent_rows = 0
            t_report = time.time()
        time.sleep(max(0.0, period - (time.time() - t)))
finally:
    try:
        spi.close()
    finally:
        req.release()
        fb.close()
