#!/usr/bin/env bash
# Stages the built binaries into a .deb (mirrors packaging/linux/nfpm.yaml) — used for the
# locally built, watermark-fixed package.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"
VERSION="${VERSION:-$(awk '/^\[workspace.package\]/{p=1;next} p&&/^version/{gsub(/[" ]/,"",$3);print $3;exit}' Cargo.toml)}"
# Debian revision: bump it (REV=2) so `apt install` upgrades an earlier build of the same version.
REV="${REV:-1}"
APP_ID=ai.storyteller.wordcraft
BIN="${BIN_DIR:-target/debug}"
OUT="${OUT_DIR:-/home/user}"
WORK="target/linux-package"
STAGE="$WORK/root"
rm -rf "$WORK"
mkdir -p "$STAGE/DEBIAN" "$STAGE/usr/bin" "$STAGE/usr/share/applications" \
         "$STAGE/usr/share/mime/packages" "$STAGE/usr/share/metainfo" \
         "$STAGE/usr/share/doc/wordcraft" "$STAGE/usr/share/icons"

install -Dm755 "$BIN/wordcraft" "$STAGE/usr/bin/wordcraft"
[ -f "$BIN/wordcraft-cli" ] && install -Dm755 "$BIN/wordcraft-cli" "$STAGE/usr/bin/wordcraft-cli"
strip "$STAGE/usr/bin/wordcraft" 2>/dev/null || true
[ -f "$STAGE/usr/bin/wordcraft-cli" ] && { strip "$STAGE/usr/bin/wordcraft-cli" 2>/dev/null || true; }

install -Dm644 "packaging/linux/$APP_ID.desktop" "$STAGE/usr/share/applications/$APP_ID.desktop"
install -Dm644 "packaging/linux/$APP_ID.mime.xml" "$STAGE/usr/share/mime/packages/$APP_ID.xml"
sed -e "s/@VERSION@/$VERSION/g" -e "s/@DATE@/$(date -u +%Y-%m-%d)/g" \
  "packaging/linux/$APP_ID.metainfo.xml.in" > "$STAGE/usr/share/metainfo/$APP_ID.metainfo.xml"
cp -R assets/app-icon/hicolor "$STAGE/usr/share/icons/"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$STAGE/usr/share/doc/wordcraft/" 2>/dev/null || true

INSTALLED=0
command -v gzip >/dev/null && gzip -9 -c "$STAGE/usr/share/doc"/*/* 2>/dev/null >/dev/null && INSTALLED=1 || true
INSTALLED_KB=$(du -sk "$STAGE/usr" | cut -f1)

cat > "$STAGE/DEBIAN/control" <<EOF
Package: wordcraft
Version: $VERSION-$REV
Section: graphics
Priority: optional
Architecture: amd64
Maintainer: WordCraft maintainers <wordcraft@storyteller.ai>
Installed-Size: $INSTALLED_KB
Homepage: https://getartcraft.com/apps/wordcraft
Vendor: Learning Machines LLC
Depends: libc6 (>= 2.35), libgcc-s1, libxkbcommon0, libvulkan1 | libegl1
Recommends: libwayland-client0, libx11-6, libx11-xcb1, libxkbcommon-x11-0, libxcursor1, libxi6, libxrandr2, mesa-vulkan-drivers, xdg-desktop-portal, espeak-ng | speech-dispatcher, fonts-noto-core | fonts-noto-unhinted | fonts-dejavu-core
Description: Open-source, native word processor that works the way Word users expect.
 The ribbon, styles, tables, track changes, references and mail merge; reads
 and writes .docx, opens .odt, .rtf, .html, .md and .txt, and exports PDF.
 Includes wordcraft-cli, a headless converter and command runner.
 .
 This build carries the fix that draws an Arabic (Persian, Hebrew, Urdu)
 watermark in a face that has its letters, right to left, with the marks
 where they belong, on screen and in exported PDF.
EOF

install -m755 packaging/linux/postinst.sh "$STAGE/DEBIAN/postinst"
install -m755 packaging/linux/postinst.sh "$STAGE/DEBIAN/postrm"

mkdir -p "$OUT"
dpkg-deb --root-owner-group -Zxz --build "$STAGE" "$OUT/wordcraft_${VERSION}-${REV}_amd64.deb"
echo "wrote $OUT/wordcraft_${VERSION}-${REV}_amd64.deb"
