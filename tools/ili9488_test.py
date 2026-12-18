#!/usr/bin/env python3
"""Landscape (480x320) corner pattern on the ILI9488, rotated in software.
Panel memory stays portrait 320x480 (MADCTL 0x88 = known-good upright portrait).
usage: ili9488_land.py A|B [seconds_to_hold]
Pattern (landscape view): TL red, TR green, BL blue, BR white, grey elsewhere."""
import sys, time, spidev, gpiod
from gpiod.line import Direction, Value

DC, RST = 22, 26
ROT = "-"
HOLD = float(sys.argv[2]) if len(sys.argv) > 2 else 10
MAD = int(sys.argv[1], 16)
MW, MH = 320, 240
S = 70

req = gpiod.request_lines("/dev/gpiochip0", consumer="ili9488-land",
    config={p: gpiod.LineSettings(direction=Direction.OUTPUT, output_value=Value.ACTIVE) for p in (DC, RST)})
spi = spidev.SpiDev(); spi.open(0, 1); spi.mode = 0; spi.max_speed_hz = 20_000_000


def cmd(c, data=()):
    req.set_value(DC, Value.INACTIVE); spi.xfer2([c])
    if data:
        req.set_value(DC, Value.ACTIVE); spi.xfer2(list(data))


def corners():
    gray = (40, 40, 40)
    out = bytearray()
    for y in range(MH):
        for x in range(MW):
            if y < S:
                c = (255, 0, 0) if x < S else (0, 255, 0) if x >= MW - S else gray
            elif y >= MH - S:
                c = (0, 0, 255) if x < S else (255, 255, 255) if x >= MW - S else gray
            else:
                c = gray
            out += bytes(c)
    return bytes(out)


def draw(buf):
    cmd(0x2A, (0, 0, (MW - 1) >> 8, (MW - 1) & 255))
    cmd(0x2B, (0, 0, (MH - 1) >> 8, (MH - 1) & 255))
    cmd(0x2C)
    req.set_value(DC, Value.ACTIVE)
    for i in range(0, len(buf), 4095):
        spi.writebytes2(buf[i:i + 4095])


try:
    buf = corners()
    assert len(buf) == MW * MH * 3
    req.set_value(RST, Value.ACTIVE); time.sleep(.02)
    req.set_value(RST, Value.INACTIVE); time.sleep(.02)
    req.set_value(RST, Value.ACTIVE); time.sleep(.15)
    cmd(0x01); time.sleep(.15)
    cmd(0xC0, (0x17, 0x15)); cmd(0xC1, (0x41,)); cmd(0xC5, (0x00, 0x12, 0x80)); cmd(0xB1, (0xA0,))
    cmd(0xB4, (0x02,)); cmd(0xB6, (0x02, 0x22, 0x3B)); cmd(0xB7, (0xC6,)); cmd(0xF7, (0xA9, 0x51, 0x2C, 0x82))
    cmd(0x3A, (0x66,)); cmd(0x36, (MAD,)); cmd(0x21)
    cmd(0x11); time.sleep(.12); cmd(0x29); time.sleep(.1)
    time.sleep(0.3)
    draw(buf); time.sleep(0.3); draw(buf)
    print("drew madctl 0x%02x" % MAD, flush=True)
    time.sleep(HOLD)
finally:
    spi.close(); req.release()
