"""Stage generated browser assets without platform-specific shell commands."""
from pathlib import Path
import shutil

root = Path(__file__).resolve().parents[3]
generated = root / "crates/acorn-web/assets/generated"
generated.mkdir(parents=True, exist_ok=True)
shutil.copy2(root / "docs/src/_assets/acorn.svg", generated / "acorn.svg")
shutil.copy2(root / "crates/acorn-wasm/web/webmcp.js", generated / "webmcp.js")
# The .bin suffix keeps the release bundler from rewriting files whose hashes a presentation checks.
reveal = generated / "reveal"
reveal.mkdir(exist_ok=True)
for source in ("LICENSE", "PLUGIN-LICENSES", "copycode.css", "copycode.js", "glossary.js", "highlight.js", "katex.css", "katex.js", "markdown.js", "menu.css", "menu.js", "notes.js", "pointer.css", "pointer.js", "reset.css", "reveal.css", "reveal.js", "search.js", "sequence.js", "simplemenu.css", "simplemenu.js", "tablechart.css", "tablechart.js", "verticator.css", "verticator.js", "zoom.js"):
    text = (root / "crates/acorn-export/assets/vendor/revealjs" / source).read_bytes().replace(b"\r\n", b"\n")
    (reveal / f"{source}.bin").write_bytes(text)
