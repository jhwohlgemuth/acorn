"""Check the Dioxus development payload before opening the native webview."""
import urllib.request


def ready(origin):
    available = False
    try:
        with urllib.request.urlopen(f"{origin}/", timeout=1) as page:
            html = page.read(256 * 1024)
        with urllib.request.urlopen(f"{origin}/wasm/acorn-web.js", timeout=1) as module:
            javascript = module.headers.get("Content-Type", "").split(";", 1)[0]
            source = module.read(1024)
        with urllib.request.urlopen(f"{origin}/wasm/acorn-web_bg.wasm", timeout=1) as payload:
            available = (
                b"wasm/acorn-web.js" in html
                and javascript in {"application/javascript", "text/javascript"}
                and bool(source)
                and not source.lstrip().startswith(b"<")
                and payload.read(8) == b"\x00asm\x01\x00\x00\x00"
            )
    except OSError:
        pass
    return available
