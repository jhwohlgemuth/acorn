"""Discover local theme packages and publish deterministic browser/Rust assets."""
import argparse
import base64
import json
import mimetypes
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
IDENTIFIER = re.compile(r"[a-z][a-z0-9-]{0,47}\Z")
SLOT = re.compile(r"/\* slot:(\d+) \*/\n")


def quoted(value):
    return json.dumps(value, ensure_ascii=False)


def discover(root):
    contract = json.loads((root / "themes/contract.json").read_text())
    packages = []
    ids = set()
    for path in sorted((root / "themes").glob("*/theme.json")):
        if not path.resolve().is_relative_to((root / "themes").resolve()):
            raise ValueError(f"{path}: package must remain inside themes")
        package = json.loads(path.read_text())
        required = {"schemaVersion", "id", "label", "group", "note", "order", "colorScheme", "defaultSyntax", "branding", "pickerClass", "preview", "effect", "accents", "description", "assets"}
        if set(package) != required or package["schemaVersion"] != contract["schemaVersion"]:
            raise ValueError(f"{path}: invalid manifest fields or schemaVersion")
        identifier = package["id"]
        if not isinstance(identifier, str) or not IDENTIFIER.fullmatch(identifier) or identifier in ids or identifier == "system":
            raise ValueError(f"{path}: invalid or duplicate theme ID")
        ids.add(identifier)
        if package["colorScheme"] not in ("dark", "light") or package["branding"] not in contract["branding"] or package["defaultSyntax"] not in contract["syntax"] or package["effect"] not in contract["effects"]:
            raise ValueError(f"{path}: unsupported theme capability")
        if not isinstance(package["preview"], bool) or type(package["order"]) is not int:
            raise ValueError(f"{path}: invalid preview/order")
        for field in ("label", "group", "note", "pickerClass", "description"):
            if not isinstance(package[field], str) or len(package[field]) > 120 or any(c in package[field] for c in '<>\\\n\r'):
                raise ValueError(f"{path}: invalid {field}")
        if not IDENTIFIER.fullmatch(package["pickerClass"]):
            raise ValueError(f"{path}: invalid picker class")
        accents = package["accents"]
        if not isinstance(accents, list) or any(set(accent) != {"id", "label"} or not IDENTIFIER.fullmatch(accent["id"]) or not isinstance(accent["label"], str) for accent in accents) or len({a['id'] for a in accents}) != len(accents):
            raise ValueError(f"{path}: invalid accents")
        tokens = (path.parent / "tokens.css").read_text()
        missing = set(contract["requiredTokens"]) - set(re.findall(r"(--[\w-]+)\s*:", tokens))
        if missing:
            raise ValueError(f"{path}: missing tokens {sorted(missing)}")
        styles = [tokens, (path.parent / "overrides.css").read_text() if (path.parent / "overrides.css").exists() else ""]
        if any(re.search(r"@import|(?:https?:|javascript:|file:)", css, re.I) for css in styles):
            raise ValueError(f"{path}: theme styles must use bundled assets")
        assets = package['assets']
        if not isinstance(assets, list) or any(not isinstance(asset, str) for asset in assets) or len(set(assets)) != len(assets):
            raise ValueError(f"{path}: invalid assets")
        encoded_assets = {}
        for asset in assets:
            local = (path.parent / asset).resolve()
            if not local.is_relative_to(path.parent.resolve()) or not local.is_file() or local.suffix not in ('.png', '.svg', '.webp', '.woff2'):
                raise ValueError(f"{path}: invalid local asset {asset}")
            mime = mimetypes.guess_type(local)[0] or 'application/octet-stream'
            encoded_assets[asset] = f'data:{mime};base64,{base64.b64encode(local.read_bytes()).decode()}'
        def bundled_url(match):
            url = match[1].strip().strip('"\'')
            if url.startswith('data:image/') or url in encoded_assets:
                value = encoded_assets.get(url, url)
            else:
                raise ValueError(f"{path}: URL must name a declared package asset: {url}")
            return f'url("{value}")'
        styles = [re.sub(r'url\(([^)]+)\)', bundled_url, css) for css in styles]
        packages.append((package, styles))
    if not {"dark", "light"}.issubset(ids):
        raise ValueError("System appearance requires dark and light packages")
    return sorted(packages, key=lambda item: (item[0]["order"], item[0]["id"]))


def render(root):
    packages = discover(root)
    registry = [package for package, _ in packages]
    slots = {}
    additions = []
    for _, styles in packages:
        for css in styles:
            pieces = SLOT.split(css)
            additions.append(pieces[0])
            for index in range(1, len(pieces), 2):
                key, body = pieces[index:index + 2]
                if key in slots:
                    raise ValueError(f"Duplicate cascade slot {key}")
                slots[key] = body
    template = (root / "assets/app.template.css").read_text()
    map_template = (root / "geospatial/src/map.template.css").read_text()
    html_template = (root / "index.template.html").read_text()
    used = set(re.findall(r"/\* theme-slot:(\d+) \*/\n", template + map_template + html_template))
    if set(slots) - used:
        raise ValueError("Package has an unknown legacy cascade slot")
    css = re.sub(r"/\* theme-slot:(\d+) \*/\n", lambda match: slots.get(match[1], ""), template) + ''.join(additions)
    roots = []
    previews = []
    syntax = {}
    for name, body in re.findall(r'\.workspace\[data-syntax-theme=([a-z-]+)\]\{([^}]+)\}', template):
        syntax[name] = ';'.join(part for part in body.split(';') if part.startswith('--syntax-') and not part.startswith('--syntax-code-') or part.startswith('--code-selection:'))
    for package, styles in packages:
        # Parse only workspace token rules; thumbnail and child-control variables
        # retain their original cascade positions and do not leak into the root.
        bodies = re.findall(r'\.workspace[^{}]*\{([^{}]*--canvas\s*:[^{}]+)\}', styles[0])
        parts = (part.strip() for body in bodies for part in body.split(';'))
        declarations = ';'.join(part for part in parts if re.match(r'(?:--[\w-]+|font-family)\s*:', part))
        identifier = package['id']
        if not bodies:
            raise ValueError(f'{identifier}: tokens must declare a workspace palette')
        roots.append(f'html[data-theme={identifier}]{{{declarations};color-scheme:{package["colorScheme"]}}}')
        roots.append(f'html[data-theme={identifier}],html[data-theme={identifier}] #boot{{background:var(--canvas);color:var(--text)}}')
        # Existing packages have explicit boot treatments, emitted later unchanged.
        values = {part.partition(':')[0].strip(): part.partition(':')[2].strip() for part in declarations.split(';') if ':' in part}
        thumbnail = ';'.join(f'--preview-{role}:{values[token]}' for role, token in [('border', '--border'), ('canvas', '--canvas'), ('side', '--side'), ('text', '--text'), ('accent', '--focus')])
        accent = f';--grid-accent:{values["--grid-accent"]}' if '--grid-accent' in values else ''
        previews.append(f':where(.theme-selector).{package["pickerClass"]}{{{thumbnail}{accent};text-align:left;align-items:stretch}}')
        default = syntax.get(package['defaultSyntax'], '')
        if default:
            previews.append(f'.workspace[data-theme={identifier}]:where([data-syntax-theme=auto]){{{default}}}')
    css = '\n'.join(previews) + '\n' + css
    encoded = json.dumps(registry, ensure_ascii=True, separators=(",", ":")).replace("<", "\\u003c")
    module = f"// Generated by build-themes.py; edit themes/* instead.\nexport const themes = {encoded};\nexport const themeIds = themes.map((theme) => theme.id);\n"
    rust = ['// Generated by build-themes.py; edit themes/* instead.\n', '#[derive(Clone, Copy)]\npub(crate) struct Theme {\n']
    for field in ('id', 'label', 'group', 'note', 'picker_class', 'color_scheme', 'branding'):
        rust.append(f"    pub(crate) {field}: &'static str,\n")
    rust.append("    pub(crate) accents: &'static [(&'static str, &'static str)],\n}\npub(crate) const THEMES: &[Theme] = &[\n")
    for package in registry:
        fields = ', '.join(f'{field}: {quoted(package[key])}' for field, key in [('id', 'id'), ('label', 'label'), ('group', 'group'), ('note', 'note'), ('picker_class', 'pickerClass'), ('color_scheme', 'colorScheme'), ('branding', 'branding')])
        accents = ', '.join(f'({quoted(a["id"])}, {quoted(a["label"])})' for a in package['accents'])
        rust.append(f'    Theme {{ {fields}, accents: &[{accents}] }},\n')
    rust.append('];\n')
    html = re.sub(r'/\* theme-slot:(\d+) \*/\n', lambda match: slots.get(match[1], ''), html_template).replace('/* generated-theme-registry */', f'window.acornThemes = {encoded};').replace('/* generated-theme-roots */', '').replace('<style>', '<style>\n' + '\n'.join(roots), 1)
    catalog = json.loads((root / 'design-system/components.json').read_text())
    catalog['themes'] = [p['id'] for p in registry]
    return {
        root / 'assets/app.css': css,
        root / 'geospatial/src/map.css': re.sub(r'/\* theme-slot:(\d+) \*/\n', lambda match: slots.get(match[1], ''), map_template),
        root / 'assets/generated/themes/registry.mjs': module,
        root / 'assets/generated/themes/registry.js': f'// Generated by build-themes.py.\nglobalThis.acornThemes = {encoded};\n',
        root / 'assets/generated/themes/registry.ts': module.replace(f'= {encoded};', f'= {encoded} as const;') + 'export type ThemeId = typeof themes[number]["id"];\n',
        root / 'assets/generated/themes/registry.json': json.dumps(registry, indent=2) + '\n',
        root / 'src/themes_generated.rs': subprocess.run(['rustfmt', '--emit', 'stdout', '--edition', '2021'], input=''.join(rust), text=True, capture_output=True, check=True).stdout,
        root / 'index.html': html,
        root / 'design-system/components.json': re.sub(r'"themes": \[.*?\]', '"themes": ' + json.dumps(catalog['themes']), (root / 'design-system/components.json').read_text(), count=1),
    }


def generate(root, check=False):
    # Validate and render the complete set before replacing any output. Each replacement
    # is atomic; the build/watch caller waits for the whole generation before compiling.
    outputs = render(root)
    stale = [path for path, value in outputs.items() if not path.exists() or path.read_text() != value]
    if check and stale:
        raise ValueError('Stale theme outputs: ' + ', '.join(str(p.relative_to(root)) for p in stale))
    if not check:
        for path in stale:
            path.parent.mkdir(parents=True, exist_ok=True)
            with tempfile.NamedTemporaryFile(mode='w', dir=path.parent, delete=False) as temporary:
                temporary.write(outputs[path])
                temporary_path = temporary.name
            os.replace(temporary_path, path)
    return stale


def fingerprint(root):
    paths = sorted((root / 'themes').rglob('*')) + [root / 'assets/app.template.css', root / 'index.template.html', root / 'geospatial/src/map.template.css']
    return tuple((str(path), path.stat().st_mtime_ns, path.stat().st_size) for path in paths if path.is_file())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--watch', action='store_true')
    parser.add_argument('--root', type=Path, default=ROOT)
    arguments = parser.parse_args()
    previous = None
    while True:
        current = fingerprint(arguments.root)
        if current != previous:
            try:
                generate(arguments.root, arguments.check)
            except (OSError, ValueError) as error:
                if not arguments.watch:
                    raise
                print(f'Theme generation: {error}', file=sys.stderr, flush=True)
            previous = current
        if not arguments.watch:
            break
        time.sleep(0.25)


if __name__ == '__main__':
    main()
