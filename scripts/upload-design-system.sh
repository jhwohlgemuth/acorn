#!/bin/sh
# Publishes the built LEAF design system to the GitLab package registry and the project's container
# registry, then downloads and checks everything. A published version is never replaced.
set -eu

: "${ACORND_SIGNING_KEY:?ACORND_SIGNING_KEY is required; the job needs the protected release signing variables}"
: "${ACORND_SIGNING_PASSPHRASE:?ACORND_SIGNING_PASSPHRASE is required to sign the design system}"
: "${CI_JOB_TOKEN:?CI_JOB_TOKEN is required to publish the design system}"
: "${CI_REGISTRY:?CI_REGISTRY is required; enable the project container registry}"
: "${CI_REGISTRY_IMAGE:?CI_REGISTRY_IMAGE is required; enable the project container registry}"
: "${CI_REGISTRY_PASSWORD:?CI_REGISTRY_PASSWORD is required to publish the design system}"
: "${CI_REGISTRY_USER:?CI_REGISTRY_USER is required to publish the design system}"
: "${PKG_REGISTRY_URL:?PKG_REGISTRY_URL is required to publish the design system}"

name=acorn-workspace-design-system
output=target/design-system
public_key=crates/acorn-cli/assets/acornd-release.pub
version=$(sed -n 's/^  "version": "\(.*\)",$/\1/p' crates/acorn-web/design-system/package.json)
archive="${name}-${version}.tar.gz"
layout="${output}/${name}-${version}-oci"
package_url="${PKG_REGISTRY_URL}/${name}/v${version}"
reference="${CI_REGISTRY_IMAGE}/${name}:${version}"

case "$version" in
    "" | *-*)
        echo "Refusing to publish '${version}': set a release version without a suffix" >&2
        exit 1
        ;;
esac
(cd "$output" && sha256sum --check SHA256SUMS)
if tar -xzOf "${output}/${archive}" package/dist-metadata.json | grep -q '"sourceRevision": ".*+modified"'; then
    echo "Refusing to publish files that differ from their commit" >&2
    exit 1
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM
export DOCKER_CONFIG="${work}/docker"
printf '%s' "$CI_REGISTRY_PASSWORD" | oras login "$CI_REGISTRY" --username "$CI_REGISTRY_USER" --password-stdin

# Look before writing anything, so a conflict in one registry leaves the other untouched.
digest=$(oras resolve --oci-layout "${layout}:${version}")
if published=$(oras resolve "$reference" 2>"${work}/error"); then
    if [ "$published" != "$digest" ]; then
        echo "Refusing to replace ${reference}: published ${published}, built ${digest}" >&2
        exit 1
    fi
elif ! grep -qiE 'not found|name.unknown|manifest.unknown' "${work}/error"; then
    cat "${work}/error" >&2
    exit 1
fi

# Signatures of the same file differ each time, so keep the published one when it is valid.
# No redirects: curl would send the job token on to the new host.
download() {
    printf 'header = "JOB-TOKEN: %s"\n' "$CI_JOB_TOKEN" | curl -sS --config - "$1" -o "$2" --write-out '%{http_code}'
}
verify_signature() {
    if [ "$(minisign -Q -V -H -m "$1" -x "$2" -p "$public_key")" != "ACORN design system ${archive}" ]; then
        echo "The signature of ${archive} is not valid under ${public_key}" >&2
        exit 1
    fi
}
signed="${work}/signed"
mkdir "$signed"
cp "${output}/${archive}" "$signed"
status=$(download "${package_url}/${archive}.minisig" "${signed}/${archive}.minisig")
case "$status" in
    200) ;;
    404)
        rm -f "${signed}/${archive}.minisig"
        cargo xtask sign-design-system "${signed}/${archive}"
        ;;
    *)
        echo "Unable to inspect the published signature: HTTP ${status}" >&2
        exit 1
        ;;
esac
verify_signature "${output}/${archive}" "${signed}/${archive}.minisig"

for file in "$archive" "${name}-${version}-oci.tar" SHA256SUMS; do
    cargo xtask upload-artifact "${output}/${file}" "${package_url}/${file}"
done
cargo xtask upload-artifact "${signed}/${archive}.minisig" "${package_url}/${archive}.minisig"
if [ -z "${published:-}" ]; then
    oras cp --from-oci-layout "${layout}:${version}" "$reference"
fi

for file in "$archive" "${name}-${version}-oci.tar" SHA256SUMS; do
    test "$(download "${package_url}/${file}" "${work}/${file}")" = 200
    cmp "${output}/${file}" "${work}/${file}"
done
test "$(download "${package_url}/${archive}.minisig" "${work}/${archive}.minisig")" = 200
verify_signature "${work}/${archive}" "${work}/${archive}.minisig"
test "$(oras resolve "$reference")" = "$digest"
oras pull "$reference" --output "${work}/oci"
cmp "${output}/${archive}" "${work}/oci/${archive}"
echo "Published ${package_url}/${archive}"
echo "Published ${reference}@${digest}"
