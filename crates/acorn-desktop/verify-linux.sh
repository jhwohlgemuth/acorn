#!/bin/sh
# Inspect the generated packages without installing them or contacting an agent.
set -eu
cd /work
set -- target/debug/bundle/deb/*.deb
test "$#" -eq 1
desktop_deb=$(realpath "$1")
set -- target/debug/bundle/appimage/*.AppImage
test "$#" -eq 1
desktop_appimage=$(realpath "$1")
test "$(dpkg-deb --field "$desktop_deb" Architecture)" = "$(dpkg --print-architecture)"
dpkg-deb --field "$desktop_deb" Package Version Architecture Depends
desktop_verify=$(mktemp -d)
trap 'rm -rf "$desktop_verify"' EXIT
dpkg-deb --extract "$desktop_deb" "$desktop_verify/deb"
mkdir "$desktop_verify/appimage"
cd "$desktop_verify/appimage"
"$desktop_appimage" --appimage-extract > /dev/null
for desktop_tree in "$desktop_verify/deb" "$desktop_verify/appimage/squashfs-root"; do
    for desktop_name in acorn acornd; do
        desktop_companion="$desktop_tree/usr/lib/ACORN/companion/$desktop_name"
        desktop_binary="$desktop_tree/usr/bin/acorn-desktop"
        test -x "$desktop_binary"
        test -x "$desktop_companion"
        test "$(sha256sum "$desktop_companion" | cut -d ' ' -f 1)" = "$(cat "$desktop_companion.sha256")"
        test "$(cat "$desktop_companion.sha256")" = "$(cat /work/target/desktop-companion/$desktop_name.sha256)"
        grep -aFq "$(cat "$desktop_companion.sha256")" "$desktop_binary"
        ldd "$desktop_binary" > "$desktop_verify/libraries.txt"
        test "$(grep -c 'not found' "$desktop_verify/libraries.txt")" -eq 0
        ldd "$desktop_companion" > "$desktop_verify/libraries.txt"
        test "$(grep -c 'not found' "$desktop_verify/libraries.txt")" -eq 0
        "$desktop_companion" --version
        desktop-file-validate "$desktop_tree/usr/share/applications/ACORN.desktop"
        file "$desktop_binary" "$desktop_companion"
        readelf --version-info "$desktop_binary" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1
        readelf --version-info "$desktop_companion" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1
    done
done
test -s "$desktop_verify/appimage/squashfs-root/usr/lib/libcrypto.so.3"
test -s "$desktop_verify/appimage/squashfs-root/usr/lib/libssl.so.3"
cd /work/target/debug/bundle
sha256sum --check SHA256SUMS
