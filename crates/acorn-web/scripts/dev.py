"""Coordinate Dioxus and route-local Vite development; stop both process groups together."""
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import time
import urllib.request

from frontend import ready
from process_control import registration
from rust import environment as rust_environment

try:
    import termios
except ImportError:
    termios = None

root = Path(__file__).resolve().parents[3]
processes = []
terminal = termios.tcgetattr(sys.stdin) if termios is not None and sys.stdin.isatty() else None


def launch(command, cwd, environment):
    options = {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP} if os.name == "nt" else {"start_new_session": True}
    executable = shutil.which(command[0], path=environment.get("PATH"))
    resolved = [executable or command[0], *command[1:]]
    return subprocess.Popen(resolved, cwd=cwd, env=environment, **options)


def stop(_signum=None, _frame=None):
    for process in processes:
        if process.poll() is None:
            terminate(process)
    for process in processes:
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            terminate(process, force=True)
            process.wait()


def terminate(process, force=False):
    if os.name == "nt":
        if force:
            process.kill()
        else:
            try:
                process.send_signal(signal.CTRL_BREAK_EVENT)
            except OSError:
                process.terminate()
    else:
        os.killpg(process.pid, signal.SIGKILL if force else signal.SIGTERM)


signal.signal(signal.SIGINT, lambda *_: sys.exit(130))
signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
with registration("web-dev") as stop_request:
    try:
        desktop = sys.argv[1] == "--native-shell"
        command = sys.argv[2:] if desktop else sys.argv[1:]
        frontend_port = int(command[command.index("--port") + 1])
        frontend_host = command[command.index("--addr") + 1] if "--addr" in command else "127.0.0.1"
        map_host = "0.0.0.0" if frontend_host == "0.0.0.0" else "127.0.0.1"
        environment = {**rust_environment(), "ACORN_WEB_DEV_ORIGIN": f"http://127.0.0.1:{frontend_port}", "ACORN_MAP_DEV_HOST": map_host, "ACORN_MAP_DEV_URL": "http://127.0.0.1:8083"}
        processes.append(launch(["python3", "crates/acorn-web/scripts/build-themes.py", "--watch"], root, environment))
        processes.append(launch(["npm", "run", "dev"], root / "crates/acorn-web/geospatial", environment))
        for attempt in range(100):
            if stop_request.exists():
                break
            if processes[1].poll() is not None:
                raise RuntimeError("Vite stopped before becoming ready")
            try:
                urllib.request.urlopen("http://127.0.0.1:8083/@vite/client", timeout=1).close()
                break
            except OSError:
                time.sleep(0.2)
        else:
            raise RuntimeError("Vite did not become ready")
        if not stop_request.exists():
            processes.append(launch(command, root, environment))
            if desktop:
                print("Waiting for ACORN's HTML, JavaScript and WebAssembly before opening the desktop window…", flush=True)
                deadline = time.monotonic() + 1800
                available = False
                while all(process.poll() is None for process in processes) and not stop_request.exists() and not available:
                    available = ready(environment["ACORN_WEB_DEV_ORIGIN"])
                    if not available:
                        if time.monotonic() >= deadline:
                            raise RuntimeError("ACORN frontend did not become ready within 30 minutes; inspect the build output above")
                        time.sleep(0.5)
                if available and not stop_request.exists() and all(process.poll() is None for process in processes):
                    windows = json.loads((root / "crates/acorn-desktop/tauri.conf.json").read_text(encoding="utf-8"))["app"]["windows"]
                    windows[0]["onNewWindow"]["urls"].append(f"{environment['ACORN_WEB_DEV_ORIGIN']}/*acorn-editor=*")
                    configuration = {"app": {"windows": windows}, "build": {"beforeDevCommand": None, "devUrl": environment["ACORN_WEB_DEV_ORIGIN"]}}
                    processes.append(launch(
                        ["cargo", "tauri", "dev", "--config", "tauri.bundle.conf.json", "--config", json.dumps(configuration)],
                        root / "crates/acorn-desktop", environment,
                    ))
            while all(process.poll() is None for process in processes) and not stop_request.exists():
                time.sleep(0.2)
            if not stop_request.exists():
                sys.exit(next(process.returncode for process in processes if process.returncode is not None))
    finally:
        try:
            stop()
        finally:
            if terminal is not None and termios is not None:
                termios.tcsetattr(sys.stdin, termios.TCSADRAIN, terminal)
