#!/usr/bin/env bash
# Builds Clicker-<arch>.AppImage in target/appimage/.
#
# The binary links only glibc (iced loads X11, Wayland, Vulkan and xkbcommon
# at runtime from the host), so the AppDir is just the binary, a .desktop file
# and an icon. The AppImage runs on distros whose glibc is at least as new as
# the build machine's: build on an old distro (CI uses Ubuntu 22.04) to reach
# more of them.
#
# Uses appimagetool from PATH, or downloads it into target/appimage/.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
arch="$(uname -m)"
out="$root/target/appimage"
appdir="$out/Clicker.AppDir"

cargo build --release --manifest-path "$root/Cargo.toml"

rm -rf "$appdir"
mkdir -p "$appdir/usr/bin" "$appdir/usr/share/applications"
install -m755 "$root/target/release/clicker" "$appdir/usr/bin/clicker"
install -m644 "$root/packaging/linux/clicker.desktop" "$appdir/usr/share/applications/clicker.desktop"
ln -s usr/share/applications/clicker.desktop "$appdir/clicker.desktop"
for size in 32 128 256 512; do
    dir="$appdir/usr/share/icons/hicolor/${size}x${size}/apps"
    mkdir -p "$dir"
    install -m644 "$root/assets/icons/${size}x${size}.png" "$dir/clicker.png"
done
ln -s usr/share/icons/hicolor/256x256/apps/clicker.png "$appdir/clicker.png"
ln -s clicker.png "$appdir/.DirIcon"
ln -s usr/bin/clicker "$appdir/AppRun"

tool="$(command -v appimagetool || true)"
if [[ -z "$tool" ]]; then
    tool="$out/appimagetool-$arch.AppImage"
    if [[ ! -x "$tool" ]]; then
        curl -fL --retry 3 -o "$tool" \
            "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$arch.AppImage"
        chmod +x "$tool"
    fi
fi

# Extract-and-run so appimagetool itself doesn't need FUSE (CI runners lack it).
APPIMAGE_EXTRACT_AND_RUN=1 ARCH="$arch" "$tool" --no-appstream "$appdir" "$out/Clicker-$arch.AppImage"
echo "Built $out/Clicker-$arch.AppImage"
