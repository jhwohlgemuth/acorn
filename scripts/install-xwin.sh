#!/bin/sh
set -eu

CARGO_XWIN_AARCH64_SHA256=879a31f9ca6b6384a2ceb5f041265487d1e26bf73beb482e9b756ff52a8fe706
CARGO_XWIN_VERSION=0.25.0
CARGO_XWIN_X86_64_SHA256=0f09f9df77889309550cf868f38172b3adc103f6509078c1130c145fc3016a85

install_root=${1:?Usage: install-xwin.sh INSTALL_ROOT}
bin_dir=${install_root}/bin

if [ -x "${bin_dir}/cargo-xwin" ]; then
    exit 0
fi

machine=$(uname -m)
case "${machine}" in
    aarch64 | arm64)
        cargo_xwin_sha256=${CARGO_XWIN_AARCH64_SHA256}
        target=aarch64-unknown-linux-musl
        ;;
    amd64 | x86_64)
        cargo_xwin_sha256=${CARGO_XWIN_X86_64_SHA256}
        target=x86_64-unknown-linux-musl
        ;;
    *)
        echo "Unsupported cargo-xwin architecture: ${machine}" >&2
        exit 1
        ;;
esac

temporary_dir=$(mktemp -d)
trap 'rm -rf "${temporary_dir}"' EXIT HUP INT TERM

mkdir -p "${bin_dir}"
curl -fsSL --retry 3 \
    "https://github.com/rust-cross/cargo-xwin/releases/download/v${CARGO_XWIN_VERSION}/cargo-xwin-v${CARGO_XWIN_VERSION}.${target}.tar.gz" \
    -o "${temporary_dir}/cargo-xwin.tar.gz"
printf '%s  %s\n' "${cargo_xwin_sha256}" "${temporary_dir}/cargo-xwin.tar.gz" | sha256sum --check
tar -xzf "${temporary_dir}/cargo-xwin.tar.gz" -C "${bin_dir}" cargo-xwin
