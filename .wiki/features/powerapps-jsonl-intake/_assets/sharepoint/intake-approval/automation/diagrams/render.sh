#!/bin/sh
# Render each .pikchr in this folder to .svg with mdbook + mdbook-pikchr.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
mkdir -p "$work/src"
printf '[book]\ntitle = "diagrams"\n\n[preprocessor.pikchr]\ncommand = "mdbook-pikchr"\n' > "$work/book.toml"
printf '# Summary\n\n' > "$work/src/SUMMARY.md"
for f in "$here"/*.pikchr; do
  n=$(basename "$f" .pikchr)
  printf -- '- [%s](%s.md)\n' "$n" "$n" >> "$work/src/SUMMARY.md"
  { printf '```pikchr\n'; cat "$f"; printf '```\n'; } > "$work/src/$n.md"
done
(cd "$work" && mdbook build >/dev/null 2>&1)
for f in "$here"/*.pikchr; do
  n=$(basename "$f" .pikchr)
  python3 -I - "$work/book/$n.html" "$here/$n.svg" <<'PY'
import re, sys
html = open(sys.argv[1]).read()
main = html[html.find('<main'):]
assert 'ERROR' not in re.sub(r'<svg.*?</svg>', '', main, flags=re.S).upper().split('</MAIN>')[0], 'pikchr error'
svg = next(m for m in re.findall(r'<svg.*?</svg>', main, re.S) if '<text' in m).replace('viewbox=', 'viewBox=')
svg = re.sub(r'<svg[^>]*?(viewBox="[^"]*")[^>]*>', r'<svg xmlns="http://www.w3.org/2000/svg" style="font-family:Arial,Helvetica,sans-serif;background:#fff" \1>', svg, count=1)
open(sys.argv[2], 'w').write(svg + '\n')
PY
done
rm -rf "$work"
