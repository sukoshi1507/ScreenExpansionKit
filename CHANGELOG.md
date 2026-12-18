# Changelog

## 0.1.1

- Package renamed `screenexpansion` (was `screenexpansion-cardputer`): the store only accepts names that start with the
  package name. The systemd user unit is no longer inside the package (the store takes system services only); the
  app writes it into `~/.config/systemd/user` the first time it finds it missing.

## 0.1.0

First release.

- `screenexpansion-service`: mirrors the built-in screen onto the external 320x240 SPI screen (16-bit colour, 50 MHz,
  changed rows only). Switching on lights the EXT 5 V rail; stopping puts the panel to sleep, releases the GPIO lines
  and cuts the 5 V.
- `screenexpansion` app: mirror on/off, start at boot, free the EXT port. French and English.
- Help: a demoscene with an original 140 BPM chiptune and a 3D model of the kit whose screen shows the demo itself.
- Arm64 `.deb` with a systemd user unit in `/usr/lib/systemd/user`.
