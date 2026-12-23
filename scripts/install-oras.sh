#!/bin/sh
set -eu

ORAS_AMD64_SHA256=a3f9600ede822fa0eacc1160cb27243c1253f62cf2ddada7bebe203c551e6bb6
ORAS_ARM64_SHA256=26a0cc897d9237b828c997b767d096798cdb46184183e20765d623edaf3eba95
ORAS_VERSION=1.5.0

install_root=${1:?Usage: install-oras.sh INSTALL_ROOT}
bin_dir=${install_root}/bin

if [ -x "${bin_dir}/oras" ]; then
    exit 0
fi

machine=$(uname -m)
case "${machine}" in
    aarch64 | arm64)
        architecture=arm64
        oras_sha256=${ORAS_ARM64_SHA256}
        ;;
    amd64 | x86_64)
        architecture=amd64
        oras_sha256=${ORAS_AMD64_SHA256}
        ;;
    *)
        echo "Unsupported ORAS architecture: ${machine}" >&2
        exit 1
        ;;
esac

temporary_dir=$(mktemp -d)
trap 'rm -rf "${temporary_dir}"' EXIT HUP INT TERM

mkdir -p "${bin_dir}"
curl -fsSL --retry 3 \
    "https://github.com/oras-project/oras/releases/download/v${ORAS_VERSION}/oras_${ORAS_VERSION}_linux_${architecture}.tar.gz" \
    -o "${temporary_dir}/oras.tar.gz"
printf '%s  %s\n' "${oras_sha256}" "${temporary_dir}/oras.tar.gz" | sha256sum --check
tar -xzf "${temporary_dir}/oras.tar.gz" -C "${bin_dir}" oras
