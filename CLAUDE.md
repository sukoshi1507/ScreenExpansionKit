# ScreenExpansionKit

Mirror of the CardputerZero screen onto the external SPI screen of the flip-up kit (EXT header), as a Rust workspace.
Hardware facts and dead ends are in `NOTES.md`; read it before touching the panel code.

## Layout

- `crates/sek-core`: panel driver (`panel`), source (`fb`), mirror engine (`mirror`), 5 V rail (`power`), systemd
  control (`control`). Everything that can be tested without the hardware is.
- `crates/sek-service`: the `screenexpansion-service` binary (a systemd user service, outside the Gh0st OS sandbox).
- `crates/sek-ui`: canvas, fonts, widgets, strings (`i18n`), the 3D kit (`kit`), the help demo (`demo`) and its music
  (`music`). `canvas`, `font`, `style` and `widgets` are copies of the other ZeroStack apps' files.
- `crates/sek-app`: the app: state and keys (`app`), drawing (`screens`), main loop. `gh0st`, `fb` and `input` are
  copies of the other ZeroStack apps' files.
- The 3D engine, demo effects and synth come from `zerostack-cardputer3d` (git dependency, pinned tag).
- `packaging/`: `build-deb.sh`, the user units, the icon. `app-builder.json` and `screenshot/` are the store listing.

## Commands

```sh
cargo test && cargo clippy --all-targets          # no warnings expected
packaging/build-deb.sh                            # dist/ScreenExpansionKit_<version>_rev1_arm64.deb
cargo run --release -p sek-ui --example demo_preview -- out.ppm 10 20 30   # help frames, no device
cargo run -p sek-app -- --ppm out.ppm [--demo help --t 24] [--lang en]     # one app screen
cargo run --release -p sek-ui --example demo_bench                         # time the demo scenes
```

## Rules

- **Never commit the device's network address**, a password or personal data. Ask the user for the address.
- Do not commit photos or videos (`*.HEIC`, `reference/photos/`, `launch/` are ignored).
- Freeing the port always cuts the 5 V (user decision). The service stays off at boot unless the user enables it.
- The panel is 320x240, needs `INVON` and `MADCTL 0x88`. Do not "fix" it back to 480x320.
- Check the picture on the device (or a webcam) before claiming a display change works; a render on the computer
  does not prove it.
- Store publication (`czdev publish`, tags, releases) only on the user's explicit decision.

## Store

- Package name `screenexpansion`. The store's install policy (`install_path_policy.py` in CardputerZero/packages)
  needs every name in a shared directory (`/usr/bin/...`) to **start with the package name**, and accepts only system
  services, so the systemd user unit is written by the app (`sek-core::control::ensure_unit`), not packaged.
- Check a package locally before publishing: fetch that script and run
  `python3 -I install_path_policy.py screenexpansion X.deb out.txt` (it writes nothing when the package is clean).
- Publish: `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=url.https://github.com/.insteadOf GIT_CONFIG_VALUE_0=git@github.com: ~/AppBuilder/czdev publish --deb dist/<deb>`
  from the repo root. First release: a human reviews the PR and wants a short video of the app on the device.
