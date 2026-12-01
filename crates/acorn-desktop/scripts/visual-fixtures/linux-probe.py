"""Probe the packaged Linux webview through its real native WebDriver."""
import base64
import hashlib
import http.client
import json
import os
import platform
import signal
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def request(origin, method, path, payload=None):
    body = None if payload is None else json.dumps(payload).encode()
    query = urllib.request.Request(origin + path, data=body, method=method, headers={"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(query, timeout=45) as response:
            result = json.load(response)
    except urllib.error.HTTPError as error:
        raise RuntimeError(error.read().decode()) from error
    value = result.get("value")
    if isinstance(value, dict) and "error" in value:
        raise RuntimeError(json.dumps(value))
    return value


def wait_ready(check, description):
    deadline = time.monotonic() + 40
    ready = False
    while not ready and time.monotonic() < deadline:
        ready = bool(check())
        if not ready:
            time.sleep(0.1)
    if not ready:
        raise RuntimeError("Timed out waiting for " + description)


def probe(config):
    output = Path(config["output"]).resolve()
    output.mkdir(parents=True, exist_ok=False)
    application = Path(config["application"]).resolve(strict=True)
    driver = Path(config["driver"]).resolve(strict=True)
    native_driver = Path(config["nativeDriver"]).resolve(strict=True)
    environment = {"platform": platform.platform(), "display": config["display"], "applicationSha256": digest(application), "driverSha256": digest(driver), "nativeDriverSha256": digest(native_driver), "protocolSha256": digest(__file__), "renderer": config.get("renderer", {}), "responseProtocolSha256": digest(Path(__file__).with_name("native-responses.js")) if any(scene.get("responses") for scene in config["scenes"]) else None}
    for name in ["linux-probe.py", "linux-xvfb.py", "native-responses.js"]:
        (output / name).write_bytes(Path(__file__).with_name(name).read_bytes())
    (output / "environment.json").write_text(json.dumps(environment, indent=2) + "\n")
    (output / "configuration.json").write_text(json.dumps(config, indent=2) + "\n")
    for scene_index, scene in enumerate(config["scenes"]):
        for repetition in range(3):
            port = config["port"] + 2 * (3 * scene_index + repetition)
            if not 1024 <= port < 65535:
                raise ValueError("Native fixture port range exhausted")
            origin = "http://127.0.0.1:" + str(port)
            directory = output / scene["id"] / str(repetition)
            directory.mkdir(parents=True)
            state = directory / "state"
            state.mkdir()
            process_environment = {**os.environ, "DISPLAY": config["display"], "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TZ": "America/New_York"}
            for name in ["XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"]:
                location = state / name.lower()
                location.mkdir()
                process_environment[name] = str(location)
            for name, value in config.get("renderer", {}).items():
                if name not in {"LIBGL_ALWAYS_SOFTWARE", "WEBKIT_DISABLE_DMABUF_RENDERER"} or value != "1":
                    raise ValueError("Unsupported native renderer fixture")
                process_environment[name] = value
            session = None
            with (directory / "driver.log").open("w") as log:
                process = subprocess.Popen([str(driver), "--port", str(port), "--native-port", str(port + 1), "--native-host", "127.0.0.1", "--native-driver", str(native_driver)], env=process_environment, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
                try:
                    def listening():
                        if process.poll() is not None:
                            raise RuntimeError("Native driver exited: " + (directory / "driver.log").read_text())
                        try:
                            return request(origin, "GET", "/status")
                        except (http.client.RemoteDisconnected, urllib.error.URLError):
                            return False
                    wait_ready(listening, "native driver")
                    session = request(origin, "POST", "/session", {"capabilities": {"alwaysMatch": {"browserName": "wry", "tauri:options": {"application": str(application)}}}})["sessionId"]
                    prefix = "/session/" + session
                    def execute(script, args=None):
                        return request(origin, "POST", prefix + "/execute/sync", {"script": script, "args": args or []})
                    wait_ready(lambda: execute("return Boolean(document.querySelector('.workspace') && window.acornChrome && window.acornWorkspace)"), "production application")
                    execute("localStorage.setItem('acorn.theme.v1', arguments[0]); localStorage.setItem('acorn.grid.accent.v1', arguments[1]); localStorage.setItem('acorn.syntax.theme.v1','auto'); localStorage.setItem('acorn.tour.completed.v1','true');", [scene["theme"], scene.get("accent", "tron")])
                    if "workspace" in config:
                        execute("localStorage.setItem('acorn.workspace.fallback.v1', JSON.stringify({schema:1,workspace:arguments[0]}));", [config["workspace"]])
                    initial = urllib.parse.urlsplit(request(origin, "GET", prefix + "/url"))
                    target = urllib.parse.urlunsplit((initial.scheme, initial.netloc, scene["route"], "", ""))
                    request(origin, "POST", prefix + "/url", {"url": target})
                    wait_ready(lambda: execute("return document.querySelector('.workspace')?.dataset.theme === arguments[0]", [scene["theme"]]), "requested theme")
                    request(origin, "POST", prefix + "/window/rect", {"width": scene["width"], "height": scene["height"]})
                    for label in scene.get("summaries", []):
                        execute("const matches=[...document.querySelectorAll('summary')].filter(e=>e.textContent.trim().toLowerCase()===arguments[0].toLowerCase()); if(matches.length!==1)throw Error('Ambiguous summary '+arguments[0]); matches[0].click();", [label])
                    if scene.get("responses"):
                        hook = Path(__file__).with_name("native-responses.js").read_text()
                        execute(hook + "\nreturn window.installNativeResponses(arguments[0]);", [{"responses": scene["responses"]}])
                        intercepted = request(origin, "POST", prefix + "/execute/async", {"script": "const done=arguments[arguments.length-1];window.__TAURI__.core.invoke('__mth_fixture_probe').then(done,e=>done({error:String(e)}));", "args": []})
                        if intercepted != {"intercepted": True}:
                            raise RuntimeError("Native operation interception not verified")
                    for command in scene.get("waitForCalls", []):
                        wait_ready(lambda: execute("return window.acornVisualFixture.calls.some(call=>call.command===arguments[0])", [command]), "configured background native call")
                    if scene.get("steps") and not scene.get("responses"):
                        raise ValueError("Operation fixture steps require verified native response interception")
                    for step in scene.get("steps", []):
                        if step["action"] == "wait":
                            wait_ready(lambda: execute("return arguments[0].selector ? Boolean(document.querySelector(arguments[0].selector)) : document.body.textContent.includes(arguments[0].text)", [step]), "native fixture state")
                        else:
                            execute("const step=arguments[0];const scope=step.group?document.querySelector('[role=group][aria-label='+JSON.stringify(step.group)+']'):document;if(!scope)throw Error('Missing fixture group');const matches=step.selector?[...scope.querySelectorAll(step.selector)]:[...scope.querySelectorAll(step.action==='summary'?'summary':'button')].filter(e=>e.textContent.trim()===step.name);if(matches.length!==1)throw Error('Missing or ambiguous fixture target');const e=matches[0];if(e.disabled)throw Error('Disabled fixture target');if(step.action==='click'||step.action==='summary')e.click();else if(step.action==='fill'){e.value=step.value;e.dispatchEvent(new Event('input',{bubbles:true}));}else if(step.action==='select'){e.value=step.value;e.dispatchEvent(new Event('change',{bubbles:true}));}else throw Error('Unknown fixture action');", [step])
                    if scene.get("responses"):
                        fixture_calls = execute("return {calls:window.acornVisualFixture.calls,blocked:window.acornVisualFixture.blocked}")
                        if fixture_calls["blocked"]:
                            raise RuntimeError("Unconfigured native commands: " + json.dumps(fixture_calls["blocked"]))
                        expected_calls = scene.get("expectedCalls", [])
                        if [call["command"] for call in fixture_calls["calls"]] != expected_calls:
                            raise RuntimeError("Native fixture command sequence differs: " + json.dumps(fixture_calls))
                        (directory / "native-responses.json").write_text(json.dumps(fixture_calls, indent=2) + "\n")
                    if scene.get("scrollTo"):
                        execute("const e=document.querySelector(arguments[0]);if(!e)throw Error('Missing scroll target');e.scrollIntoView({block:'start'});", [scene["scrollTo"]])
                    readiness = execute("return {fonts:document.fonts.status, visibility:document.visibilityState, images:[...document.images].filter(e=>e.getClientRects().length).map(e=>({src:e.currentSrc,complete:e.complete,width:e.naturalWidth}))}")
                    (directory / "readiness.json").write_text(json.dumps(readiness, indent=2) + "\n")
                    wait_ready(lambda: execute("return document.fonts.status==='loaded' && [...document.images].filter(e=>e.getClientRects().length).every(e=>e.complete && e.naturalWidth>0)"), "fonts and visible images")
                    settled = request(origin, "POST", prefix + "/execute/async", {"script": "const done=arguments[arguments.length-1]; document.fonts.ready.then(()=>requestAnimationFrame(()=>{const animations=document.getAnimations();for(const animation of animations){if(animation instanceof CSSTransition)animation.finish();else{animation.pause();animation.currentTime=0;}}requestAnimationFrame(()=>done({animations:animations.length,nav:document.querySelector(\"nav[data-nav-highlight-ready]\")?.dataset.navHighlightReady}));}));", "args": []})
                    (directory / "settled.json").write_text(json.dumps(settled, indent=2) + "\n")
                    observed = execute("return {url:location.href, theme:document.querySelector('.workspace').dataset.theme, viewport:{width:innerWidth,height:innerHeight,dpr:devicePixelRatio}, native:Boolean(window.__TAURI_INTERNALS__), controls:[...document.querySelectorAll('button,input,textarea,select,summary')].filter(e=>e.getClientRects().length && [...document.querySelectorAll('details:not([open])')].every(d=>!d.contains(e)||d.querySelector(':scope > summary')?.contains(e))).map(e=>({tag:e.tagName,type:e.getAttribute('type'),label:e.getAttribute('aria-label')||e.labels?.[0]?.textContent?.trim()||e.textContent.trim(),group:e.closest('fieldset')?.querySelector('legend')?.textContent.trim()||e.parentElement.getAttribute('aria-label'),disabled:e.disabled||false,readOnly:e.readOnly||false,pressed:e.getAttribute('aria-pressed'),bounds:e.getBoundingClientRect().toJSON()}))};")
                    if not observed["native"]:
                        raise RuntimeError("Capture is not the packaged native webview")
                    (directory / "rendered.html").write_text(execute("return document.documentElement.outerHTML"))
                    screenshot = base64.b64decode(request(origin, "GET", prefix + "/screenshot"), validate=True)
                    if not screenshot.startswith(b"\x89PNG\r\n\x1a\n"):
                        raise RuntimeError("Native driver did not return a lossless PNG")
                    (directory / "capture.png").write_bytes(screenshot)
                    metadata = {"status": "native-probe-not-accepted-baseline", "scene": scene["id"], "repetition": repetition, "imageSha256": hashlib.sha256(screenshot).hexdigest(), "sourceSha256": config["sourceSha256"], "environment": environment, "observed": observed}
                    (directory / "capture.png.json").write_text(json.dumps(metadata, indent=2) + "\n")
                    if scene.get("responses"):
                        final_calls = execute("return {calls:window.acornVisualFixture.calls,blocked:window.acornVisualFixture.blocked}")
                        if final_calls != fixture_calls:
                            raise RuntimeError("Native calls changed during capture: " + json.dumps(final_calls))
                    print(json.dumps({"scene": scene["id"], "repetition": repetition, "viewport": observed["viewport"], "controls": len(observed["controls"])}), flush=True)
                finally:
                    if session:
                        try:
                            request(origin, "DELETE", "/session/" + session)
                        except (RuntimeError, TimeoutError, urllib.error.URLError) as error:
                            print("Session cleanup: " + str(error), file=sys.stderr)
                    try:
                        os.killpg(process.pid, signal.SIGTERM)
                    except ProcessLookupError:
                        pass
                    try:
                        process.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        os.killpg(process.pid, signal.SIGKILL)
                        process.wait()


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: linux-probe.py configuration.json")
    probe(json.loads(Path(sys.argv[1]).read_text()))
