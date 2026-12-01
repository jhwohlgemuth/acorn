#!/bin/sh
# Run inside Dockerfile.linux with the source and shared frontend mounted at /work.
set -eu
cd /work
desktop_rustc=$(rustup which rustc)
PATH="$(dirname "$desktop_rustc"):$PATH"
export PATH
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-12}"
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
export APPIMAGE_EXTRACT_AND_RUN=1
export NO_STRIP=1
export PATCHELF=/usr/bin/patchelf
test -s target/dx/acorn-web/release/web/public/index.html
cargo build --locked -p acorn-cli --bin acorn --features exec
cargo build --locked -p acorn-daemon --bin acornd
python3 crates/acorn-desktop/stage-companion.py
cargo test --locked -p acorn-host --features command,selected-folder
ACORN_DESKTOP_TEST_COMPANION=/work/target/debug/acorn cargo test --locked -p acorn-host --features command,selected-folder test_real_ -- --ignored --skip test_real_pdf_export
cargo test --locked -p acorn-desktop
cargo clippy --locked -p acorn-desktop -p acorn-host --features acorn-host/command,acorn-host/selected-folder --all-targets -- -D warnings
cargo build --locked -p acorn-desktop --features custom-protocol
cd crates/acorn-desktop
tauri bundle --debug --bundles deb,appimage --config tauri.bundle.conf.json --ci --no-sign
cd ../../target/debug/bundle
sha256sum deb/*.deb appimage/*.AppImage > SHA256SUMS
sh /work/crates/acorn-desktop/verify-linux.sh
