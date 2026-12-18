#!/bin/sh
# SPDX-License-Identifier: MIT
# Builds the Debian package (arm64, statically linked).  packaging/build-deb.sh [--revision rev1]
# Needs the aarch64 Rust target and aarch64-linux-gnu-gcc (see .cargo/config.toml).
# Output: dist/ScreenExpansionKit_<version>_<revision>_arm64.deb
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
CARGO=${CARGO:-cargo}
REVISION=rev1
while [ $# -gt 0 ]; do
    case "$1" in
        --revision) shift; REVISION=$1 ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)
[ -n "$VERSION" ] || { echo "cannot read the version from Cargo.toml" >&2; exit 1; }
NAME=ScreenExpansionKit_${VERSION}_${REVISION}_arm64
STAGE="$ROOT/dist/deb/$NAME"
OUT="$ROOT/dist/$NAME.deb"

("$CARGO" build --release --target aarch64-unknown-linux-gnu -p sek-app -p sek-service)
TARGET="$ROOT/target/aarch64-unknown-linux-gnu/release"
for b in screenexpansion screenexpansion-service; do
    [ -x "$TARGET/$b" ] || { echo "missing $TARGET/$b" >&2; exit 1; }
done

rm -rf "$STAGE"
install -d -m 755 "$STAGE/DEBIAN" "$STAGE/usr/bin" "$STAGE/usr/lib/systemd/user" \
    "$STAGE/usr/share/APPLaunch/applications" "$STAGE/usr/share/APPLaunch/share/images" \
    "$STAGE/usr/share/doc/screenexpansion-cardputer"
install -m 755 "$TARGET/screenexpansion" "$STAGE/usr/bin/screenexpansion"
install -m 755 "$TARGET/screenexpansion-service" "$STAGE/usr/bin/screenexpansion-service"
# A unit for every user's session; the service stays off until the app (or `systemctl --user enable`) says so.
install -m 644 "$ROOT/packaging/screenexpansion.user.service" "$STAGE/usr/lib/systemd/user/screenexpansion.service"
install -m 644 "$ROOT/packaging/icon.png" "$STAGE/usr/share/APPLaunch/share/images/screenexpansion.png"
cat > "$STAGE/usr/share/APPLaunch/applications/screenexpansion.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Screen Expansion
Comment=Mirror the screen on the external display kit
Exec=/usr/bin/screenexpansion
Icon=share/images/screenexpansion.png
Terminal=false
Categories=System;Utility;
StartupNotify=false
DESKTOP
chmod 644 "$STAGE/usr/share/APPLaunch/applications/screenexpansion.desktop"
install -m 644 "$ROOT/README.md" "$STAGE/usr/share/doc/screenexpansion-cardputer/README.md"
install -m 644 "$ROOT/LICENSE" "$STAGE/usr/share/doc/screenexpansion-cardputer/copyright"

SIZE=$(du -sk --exclude=DEBIAN "$STAGE" | cut -f1)
cat > "$STAGE/DEBIAN/control" <<CONTROL
Package: screenexpansion-cardputer
Version: ${VERSION}-${REVISION}
Architecture: arm64
Maintainer: sukoshi1507 <17269210+sukoshi1507@users.noreply.github.com>
Installed-Size: ${SIZE}
Section: utils
Priority: optional
Depends: fonts-noto-cjk
Recommends: pipewire-bin | alsa-utils
Description: Mirror the CardputerZero screen on the external display kit
 Mirrors the built-in screen onto the external 320x240 SPI screen of the flip-up
 kit, plugged on the EXT port. The app switches the mirror on and off, starts it
 at boot, and frees the port (5 V off) for another module such as LoRa.
 A user service does the mirroring. Statically linked Rust build.
CONTROL
mkdir -p "$ROOT/dist"
dpkg-deb --root-owner-group --build "$STAGE" "$OUT"
echo "== done: $OUT"
