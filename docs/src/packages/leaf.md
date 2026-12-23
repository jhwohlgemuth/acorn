# LEAF package

This package brings the [LEAF Design System](../concepts/leaf.md) to other apps. Its package ID is `acorn-workspace-design-system`. It holds CSS tokens, five themes, artwork, component recipes, page patterns, HTML and Dioxus examples, guidance for coding agents, and a static Storybook.

LEAF is presentation only. It has no ACORN routing, storage, validation or desktop features, and it is not a component library. Browse the components in the [published Storybook](https://www.jasonwohlgemuth.com/acorn/design/).

## Get the package

Download a version from ACORN's GitLab package registry, check it, and unpack it into your project:

```sh
version=0.1.0
name=acorn-workspace-design-system
url="https://code.ornl.gov/api/v4/projects/16689/packages/generic/$name/v$version"
curl --fail --location --remote-name "$url/$name-$version.tar.gz"
curl --fail --location --remote-name "$url/$name-$version.tar.gz.minisig"
curl --fail --location --remote-name "$url/SHA256SUMS"
sha256sum --check --ignore-missing SHA256SUMS
mkdir -p vendor/leaf
tar -xzf "$name-$version.tar.gz" -C vendor/leaf
```

The archive is signed with ACORN's release key. To confirm that it came from ACORN, install [Minisign](https://jedisct1.github.io/minisign/) and run:

```sh
minisign -V -H -m "$name-$version.tar.gz" -P RWQtMYxiriC+0MRp/0/mX3qwouYqZWotQouP5R2szzXi2ZLAgs0KRrwF
```

The output must include `Signature and comment signature verified` and a trusted comment with the archive's file name.

The same archive is the only layer of an OCI image in the project's container registry, named `acorn-workspace-design-system` and tagged with the version. Fetch it with `oras pull`.

If a version is not in the registry, build it from an ACORN checkout with Node.js 22 or later. `make design-package` writes the same files to `target/design-system/`.

`package/dist-metadata.json` records the version, the ACORN commit it was built from, and a SHA-256 for every file.

## Use it

Link the tokens, then your own stylesheet:

```html
<link rel="stylesheet" href="vendor/leaf/package/tokens/tokens.css">
<link rel="stylesheet" href="styles.css">
<div class="workspace" data-theme="light">…</div>
```

`tokens.css` only defines values such as `--canvas` and `--focus`. Your stylesheet uses them, so start from `package/examples/html/styles.css`. Omit `data-theme` for Dark, or set `light`, `retro`, `uswds` or `grid`. `package/AGENTS.md` explains how to build a page from the recipes.

## Update it

Replace the whole `vendor/leaf` folder and leave your own files alone. Read `package/CHANGELOG.md` first. Before 1.0, a new minor version (`0.y`) may contain breaking changes, which the changelog marks. A patch version never removes or renames a token, theme, recipe or file. `package/contract.md` has the full policy.
