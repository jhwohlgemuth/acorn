"""Regression checks for browser toolchain selection and terminal cleanup."""
from contextlib import nullcontext
import importlib.util
import io
import json
import os
from pathlib import Path
import runpy
import signal
import subprocess
import sys
import tempfile
import unittest
import urllib.request
from unittest.mock import MagicMock, patch

SCRIPTS = Path(__file__).resolve().parents[2] / "crates/acorn-web/scripts"
SPEC = importlib.util.spec_from_file_location("rust", SCRIPTS / "rust.py")
RUST = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(RUST)
FRONTEND_SPEC = importlib.util.spec_from_file_location("frontend", SCRIPTS / "frontend.py")
FRONTEND = importlib.util.module_from_spec(FRONTEND_SPEC)
FRONTEND_SPEC.loader.exec_module(FRONTEND)
CONTROL = MagicMock()
CONTROL.registration.side_effect = lambda _: nullcontext(CONTROL.request)
CONTROL.request.exists.return_value = False


def watcher():
    """Return a running theme watcher, the first child that development starts."""
    themes = MagicMock(returncode=None, pid=11111)
    themes.poll.return_value = None
    return themes


class WebDevTests(unittest.TestCase):
    def test_cleanup_restores_terminal_even_when_child_cleanup_fails(self):
        terminal = ["original terminal settings"]
        termios = MagicMock(TCSADRAIN=1)
        vite = MagicMock(returncode=None)
        vite.poll.return_value = None
        vite.wait.side_effect = RuntimeError("cleanup failed")
        dioxus = MagicMock(returncode=7)
        dioxus.poll.return_value = 7
        with patch.dict(sys.modules, {"frontend": FRONTEND, "rust": RUST, "termios": termios, "process_control": CONTROL}), patch.object(sys, "argv", ["dev.py", "dx", "serve", "--port", "8084"]), \
                patch.object(sys.stdin, "isatty", return_value=True), patch("termios.tcgetattr", return_value=terminal), \
                patch("termios.tcsetattr") as restore, patch("signal.signal"), patch("os.killpg", create=True), \
                patch.object(RUST, "environment", return_value={"PATH": "/selected/bin"}), \
                patch("urllib.request.urlopen"), patch("subprocess.Popen", side_effect=[watcher(), vite, dioxus]) as launch:
            with self.assertRaisesRegex(RuntimeError, "cleanup failed"):
                runpy.run_path(str(SCRIPTS / "dev.py"), run_name="__main__")
            restore.assert_called_once()
            self.assertEqual(restore.call_args.args[2], terminal)
            self.assertEqual(launch.call_args.kwargs["env"]["PATH"], "/selected/bin")
            if os.name == "nt":
                self.assertEqual(launch.call_args.kwargs["creationflags"], subprocess.CREATE_NEW_PROCESS_GROUP)
            else:
                self.assertTrue(launch.call_args.kwargs["start_new_session"])

    def test_cli_setup_runs_for_missing_or_stale_local_executable(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            executable = root / "target/tools/dioxus/bin/dx"
            marker = root / "setup-ran"
            overlay = root / "Makefile"
            overlay.write_text(f"include {SCRIPTS.parents[2] / 'Makefile'}\n" + "web-setup:\n\t@mkdir -p target/tools/dioxus/bin\n\t@printf '#!/bin/sh\\necho dioxus 0.7.10\\n' > target/tools/dioxus/bin/dx\n\t@chmod +x target/tools/dioxus/bin/dx\n\t@touch setup-ran\n")
            command = ["make", "--no-print-directory", "-s", "web-cli"]
            first = subprocess.run(command, cwd=root, text=True, capture_output=True)
            self.assertEqual(first.returncode, 0, first.stderr)
            self.assertTrue(executable.is_file())
            self.assertTrue(marker.is_file())
            marker.unlink()
            repeated = subprocess.run(command, cwd=root, text=True, capture_output=True)
            self.assertEqual(repeated.returncode, 0, repeated.stderr)
            self.assertFalse(marker.exists())
            executable.write_text("#!/bin/sh\necho dioxus 0.7.3\n")
            stale = subprocess.run(command, cwd=root, text=True, capture_output=True)
            self.assertEqual(stale.returncode, 0, stale.stderr)
            self.assertTrue(marker.exists())
            marker.unlink()
            custom = root / "custom-dx"
            executable.rename(custom)
            overridden = subprocess.run(command + [f"DIOXUS={custom}"], cwd=root, text=True, capture_output=True)
            self.assertEqual(overridden.returncode, 0, overridden.stderr)
            self.assertFalse(marker.exists())
            missing = subprocess.run(command + [f"DIOXUS={root / 'missing-dx'}"], cwd=root, text=True, capture_output=True)
            self.assertNotEqual(missing.returncode, 0)
            self.assertIn("Dioxus CLI not executable", missing.stderr)
            self.assertFalse(marker.exists())
            with overlay.open("a") as makefile:
                makefile.write("web-stop web-deps web-themes web-editor-bundle web-lint web-map web-prepare:\n\t@:\nweb-dev web-build:\n\t@test -x target/tools/dioxus/bin/dx\n")
            for target in ("web-dev", "web-build"):
                executable.unlink(missing_ok=True)
                marker.unlink(missing_ok=True)
                result = subprocess.run(command[:-1] + [target], cwd=root, text=True, capture_output=True)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertTrue(marker.exists(), f"{target} must prepare the missing CLI")

    def test_desktop_waits_for_payload_and_shares_frontend_lifecycle(self):
        vite = MagicMock(returncode=None, pid=12345)
        vite.poll.return_value = None
        dioxus = MagicMock(returncode=None, pid=23456)
        dioxus.poll.return_value = None
        desktop = MagicMock(returncode=0)
        desktop.poll.return_value = 0
        readiness = iter([False, True])
        def ready(origin):
            self.assertEqual(origin, "http://127.0.0.1:8084")
            self.assertEqual(launch.call_count, 3, "Native app must not start before the payload is ready")
            return next(readiness)
        with patch.dict(sys.modules, {"frontend": FRONTEND, "rust": RUST, "process_control": CONTROL}), \
                patch.object(sys, "argv", ["dev.py", "--native-shell", "dx", "serve", "--port", "8084"]), \
                patch.object(sys.stdin, "isatty", return_value=False), patch("signal.signal"), patch("os.killpg", create=True), \
                patch.object(RUST, "environment", return_value={"PATH": "/selected/bin"}), patch("time.sleep"), \
                patch("urllib.request.urlopen"), patch.object(FRONTEND, "ready", side_effect=ready), \
                patch("subprocess.Popen", side_effect=[watcher(), vite, dioxus, desktop]) as launch:
            with self.assertRaises(SystemExit) as exited:
                runpy.run_path(str(SCRIPTS / "dev.py"), run_name="__main__")
        self.assertEqual(exited.exception.code, 0)
        native_command = launch.call_args_list[3].args[0]
        self.assertEqual(native_command[:3], ["cargo", "tauri", "dev"])
        self.assertEqual(json.loads(native_command[-1])["build"], {"beforeDevCommand": None, "devUrl": "http://127.0.0.1:8084"})
        window = json.loads(native_command[-1])["app"]["windows"][0]
        self.assertEqual(window["label"], "main")
        self.assertEqual(window["onNewWindow"]["urls"][-1], "http://127.0.0.1:8084/*acorn-editor=*")
        self.assertEqual(launch.call_args_list[0].args[0][-2:], ["crates/acorn-web/scripts/build-themes.py", "--watch"])
        self.assertEqual(launch.call_args_list[2].args[0], ["dx", "serve", "--port", "8084"])
        vite.wait.assert_called_once_with(timeout=10)
        dioxus.wait.assert_called_once_with(timeout=10)

    def test_desktop_never_opens_when_frontend_exits_before_readiness(self):
        vite = MagicMock(returncode=None, pid=12345)
        vite.poll.return_value = None
        dioxus = MagicMock(returncode=7)
        dioxus.poll.return_value = 7
        with patch.dict(sys.modules, {"frontend": FRONTEND, "rust": RUST, "process_control": CONTROL}), \
                patch.object(sys, "argv", ["dev.py", "--native-shell", "dx", "serve", "--port", "8084"]), \
                patch.object(sys.stdin, "isatty", return_value=False), patch("signal.signal"), patch("os.killpg", create=True), \
                patch.object(RUST, "environment", return_value={"PATH": "/selected/bin"}), patch("urllib.request.urlopen"), \
                patch("subprocess.Popen", side_effect=[watcher(), vite, dioxus]) as launch:
            with self.assertRaises(SystemExit) as exited:
                runpy.run_path(str(SCRIPTS / "dev.py"), run_name="__main__")
        self.assertEqual(exited.exception.code, 7)
        self.assertEqual(launch.call_count, 3)
        vite.wait.assert_called_once_with(timeout=10)

    def test_frontend_readiness_rejects_missing_payload_and_html_fallbacks(self):
        cases = [
            (b"<script src='/wasm/acorn-web.js'></script>", b"export default init;", "text/javascript", b"\x00asm\x01\x00\x00\x00", True),
            (b"<h1>Another server</h1>", b"export default init;", "text/javascript", b"\x00asm\x01\x00\x00\x00", False),
            (b"<script src='/wasm/acorn-web.js'></script>", b"<!doctype html>", "text/html", b"<!doctyp", False),
            (b"<script src='/wasm/acorn-web.js'></script>", b"<!doctype html>", "text/javascript", b"\x00asm\x01\x00\x00\x00", False),
            (b"<script src='/wasm/acorn-web.js'></script>", b"export default init;", "text/javascript", b"<!doctyp", False),
            (b"<script src='/wasm/acorn-web.js'></script>", b"", "text/javascript", b"\x00asm\x01\x00\x00\x00", False),
        ]
        for html, source, content_type, wasm, expected in cases:
            with self.subTest(content_type=content_type, source=source, wasm=wasm):
                responses = [io.BytesIO(data) for data in [html, source, wasm]]
                responses[1].headers = {"Content-Type": content_type}
                with patch("urllib.request.urlopen", side_effect=responses):
                    self.assertEqual(FRONTEND.ready("http://127.0.0.1:8084"), expected)
        with patch("urllib.request.urlopen", side_effect=OSError("still starting")):
            self.assertFalse(FRONTEND.ready("http://127.0.0.1:8084"))

    def test_dioxus_launch_failure_stops_vite_and_restores_terminal(self):
        termios = MagicMock(TCSADRAIN=1)
        themes = watcher()
        vite = MagicMock(returncode=None, pid=12345)
        vite.poll.return_value = None
        with patch.dict(sys.modules, {"frontend": FRONTEND, "rust": RUST, "termios": termios, "process_control": CONTROL}), patch.object(sys, "argv", ["dev.py", "missing-dx", "serve", "--port", "8084"]), \
                patch.object(sys.stdin, "isatty", return_value=True), patch("termios.tcgetattr", return_value=[]), \
                patch("termios.tcsetattr") as restore, patch("signal.signal"), patch("os.killpg", create=True) as terminate, \
                patch.object(RUST, "environment", return_value={"PATH": "/selected/bin"}), \
                patch("urllib.request.urlopen"), patch("subprocess.Popen", side_effect=[themes, vite, FileNotFoundError("missing dx")]):
            with self.assertRaises(FileNotFoundError):
                runpy.run_path(str(SCRIPTS / "dev.py"), run_name="__main__")
            if os.name == "nt":
                themes.send_signal.assert_called_once_with(signal.CTRL_BREAK_EVENT)
                vite.send_signal.assert_called_once_with(signal.CTRL_BREAK_EVENT)
            else:
                self.assertEqual([call.args[0] for call in terminate.call_args_list], [themes.pid, vite.pid])
            vite.wait.assert_called_once_with(timeout=10)
            restore.assert_called_once()

    def test_map_host_follows_frontend_address(self):
        cases = [([], "127.0.0.1"), (["--addr", "127.0.0.1"], "127.0.0.1"), (["--addr", "0.0.0.0"], "0.0.0.0")]
        for address, expected in cases:
            with self.subTest(address=address):
                vite = MagicMock(returncode=None, pid=12345)
                vite.poll.return_value = None
                dioxus = MagicMock(returncode=0, pid=23456)
                dioxus.poll.return_value = 0
                with patch.dict(sys.modules, {"frontend": FRONTEND, "rust": RUST, "process_control": CONTROL}), \
                        patch.object(sys, "argv", ["dev.py", "dx", "serve", *address, "--port", "8084"]), \
                        patch.object(sys.stdin, "isatty", return_value=False), patch("signal.signal"), patch("os.killpg", create=True), \
                        patch.object(RUST, "environment", return_value={"PATH": "/selected/bin"}), patch("urllib.request.urlopen"), \
                        patch("subprocess.Popen", side_effect=[watcher(), vite, dioxus]) as launch:
                    with self.assertRaises(SystemExit):
                        runpy.run_path(str(SCRIPTS / "dev.py"), run_name="__main__")
                self.assertEqual(launch.call_args_list[1].kwargs["env"]["ACORN_MAP_DEV_HOST"], expected)
    def test_rustup_selection_precedes_system_rust_and_preserves_overrides(self):
        original = {"PATH": "/opt/homebrew/bin:/custom/cargo/bin", "RUSTUP_TOOLCHAIN": "custom", "CARGO_HOME": "/custom/cargo"}
        with patch.dict(os.environ, original, clear=True), patch("subprocess.check_output", return_value="/selected/toolchain/bin/rustc\n") as which:
            selected = RUST.environment()
            which.assert_called_once_with(["rustup", "which", "rustc"], text=True)
            self.assertEqual(selected["PATH"], str(Path("/selected/toolchain/bin")) + os.pathsep + original["PATH"])
            self.assertEqual(selected["RUSTUP_TOOLCHAIN"], "custom")
            self.assertEqual(selected["CARGO_HOME"], "/custom/cargo")
            self.assertEqual(dict(os.environ), original)

    def test_rustup_selection_uses_subprocess_on_windows(self):
        command = ["cargo", "install", "dioxus-cli"]
        with patch.object(RUST, "environment", return_value={"PATH": "C:\\selected\\bin"}), \
                patch("subprocess.call", return_value=23) as call:
            self.assertEqual(RUST.execute(command, platform="nt"), 23)
            call.assert_called_once_with(command, env={"PATH": "C:\\selected\\bin"})

    def test_stop_request_stops_both_child_groups(self):
        termios = MagicMock(TCSADRAIN=1)
        vite = MagicMock(returncode=None, pid=12345)
        vite.poll.return_value = None
        dioxus = MagicMock(returncode=None, pid=23456)
        dioxus.poll.return_value = None
        themes = watcher()
        with patch.dict(sys.modules, {"frontend": FRONTEND, "rust": RUST, "termios": termios, "process_control": CONTROL}), patch.object(sys, "argv", ["dev.py", "dx", "serve", "--port", "8084"]), \
                patch.object(sys.stdin, "isatty", return_value=False), patch("signal.signal"), \
                patch("os.killpg", create=True) as terminate, patch.object(CONTROL.request, "exists", side_effect=[False, False, True, True]), \
                patch.object(RUST, "environment", return_value={"PATH": "/selected/bin"}), \
                patch("urllib.request.urlopen"), patch("subprocess.Popen", side_effect=[themes, vite, dioxus]):
            runpy.run_path(str(SCRIPTS / "dev.py"), run_name="__main__")
            themes.wait.assert_called_once_with(timeout=10)
            vite.wait.assert_called_once_with(timeout=10)
            dioxus.wait.assert_called_once_with(timeout=10)
            if os.name == "nt":
                themes.send_signal.assert_called_once_with(signal.CTRL_BREAK_EVENT)
                vite.send_signal.assert_called_once_with(signal.CTRL_BREAK_EVENT)
                dioxus.send_signal.assert_called_once_with(signal.CTRL_BREAK_EVENT)
            else:
                self.assertEqual([call.args[0] for call in terminate.call_args_list], [themes.pid, vite.pid, dioxus.pid])

    def test_toolchain_failure_starts_no_servers_and_restores_terminal(self):
        termios = MagicMock(TCSADRAIN=1)
        with patch.dict(sys.modules, {"frontend": FRONTEND, "rust": RUST, "termios": termios, "process_control": CONTROL}), patch.object(sys, "argv", ["dev.py", "dx", "serve", "--port", "8084"]), \
                patch.object(sys.stdin, "isatty", return_value=True), patch("termios.tcgetattr", return_value=[]), \
                patch("termios.tcsetattr") as restore, patch("signal.signal"), patch("subprocess.Popen") as launch, \
                patch.object(RUST, "environment", side_effect=subprocess.CalledProcessError(1, "rustup")):
            with self.assertRaises(subprocess.CalledProcessError):
                runpy.run_path(str(SCRIPTS / "dev.py"), run_name="__main__")
            launch.assert_not_called()
            restore.assert_called_once()
    def test_windows_command_shim_is_resolved_before_launch(self):
        vite = MagicMock(returncode=None, pid=12345)
        vite.poll.return_value = None
        dioxus = MagicMock(returncode=7, pid=23456)
        dioxus.poll.return_value = 7
        resolve = lambda command, path: "C:\\tools\\npm.CMD" if command == "npm" else None
        with patch.dict(sys.modules, {"frontend": FRONTEND, "rust": RUST, "process_control": CONTROL}), \
                patch.object(sys, "argv", ["dev.py", "dx", "serve", "--port", "8084"]), \
                patch.object(sys.stdin, "isatty", return_value=False), patch("signal.signal"), patch("os.killpg", create=True), \
                patch.object(RUST, "environment", return_value={"PATH": "C:\\selected\\bin"}), patch("urllib.request.urlopen"), \
                patch("shutil.which", side_effect=resolve) as which, patch("subprocess.Popen", side_effect=[watcher(), vite, dioxus]) as launch:
            with self.assertRaises(SystemExit) as exited:
                runpy.run_path(str(SCRIPTS / "dev.py"), run_name="__main__")
        self.assertEqual(exited.exception.code, 7)
        self.assertEqual(launch.call_args_list[1].args[0], ["C:\\tools\\npm.CMD", "run", "dev"])
        which.assert_any_call("npm", path="C:\\selected\\bin")


if __name__ == "__main__":
    unittest.main()
