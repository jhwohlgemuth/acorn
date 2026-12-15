"""Offline release boundary fixtures; no signing, uploads or installations."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("desktop_release", Path(__file__).with_name("build.py"))
BUILD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BUILD)

def companions(directory):
    directory.mkdir(parents=True, exist_ok=True)
    for name in ["acorn", "acornd"]:
        (directory / name).write_bytes(f"signed {name}".encode())
        (directory / f"{name}.sha256").write_text(BUILD.digest(directory / name) + "\n")

def app_fixture(root):
    staged = root / "target/desktop-companion"
    companions(staged)
    app = root / "target/release/bundle/macos/ACORN.app"
    resources = app / "Contents/Resources/companion"
    shutil.copytree(staged, resources)
    executable = app / "Contents/MacOS/acorn-desktop"
    executable.parent.mkdir()
    executable.write_text(" ".join((staged / f"{name}.sha256").read_text().strip() for name in ["acorn", "acornd"]))
    return app, resources, staged, executable

class ReleaseTests(unittest.TestCase):
    def test_companion_checks_refuse_changed_bytes_or_removed_pin(self):
        with tempfile.TemporaryDirectory() as temporary:
            _, resources, staged, executable = app_fixture(Path(temporary))
            BUILD.verify_companions(resources, staged, executable)
            (resources / "acorn").write_bytes(b"signed again after pinning")
            with self.assertRaisesRegex(ValueError, "Bundling changed"):
                BUILD.verify_companions(resources, staged, executable)
            shutil.copy2(staged / "acorn", resources / "acorn")
            executable.write_text("missing pins")
            with self.assertRaisesRegex(ValueError, "does not contain"):
                BUILD.verify_companions(resources, staged, executable)
    def test_digest_refuses_empty_and_symlink_artifacts(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            empty = root / "empty"
            empty.touch()
            with self.assertRaises(ValueError):
                BUILD.digest(empty)
            self.assertEqual(BUILD.digest(empty, allow_empty=True), hashlib.sha256(b"").hexdigest())
            target = root / "target"
            target.write_bytes(b"data")
            link = root / "link"
            link.symlink_to(target)
            with self.assertRaises(ValueError):
                BUILD.digest(link)
    def test_frontend_inventory_is_stable_and_requires_matching_skill(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            frontend = root / "frontend"
            (frontend / "acorn-skill").mkdir(parents=True)
            (frontend / "index.html").write_text("app")
            (frontend / ".nojekyll").touch()
            skill = root / "skill.zip"
            skill.write_bytes(b"skill archive")
            packaged = frontend / "acorn-skill/acorn-skill.zip"
            shutil.copy2(skill, packaged)
            inventory, digest = BUILD.frontend_evidence(frontend, skill)
            self.assertEqual(digest, hashlib.sha256(inventory).hexdigest())
            self.assertEqual([row["path"] for row in json.loads(inventory)], [".nojekyll", "acorn-skill/acorn-skill.zip", "index.html"])
            self.assertEqual(BUILD.frontend_evidence(frontend, skill), (inventory, digest))
            packaged.write_bytes(b"other skill")
            with self.assertRaisesRegex(ValueError, "archives differ"):
                BUILD.frontend_evidence(frontend, skill)
            shutil.copy2(skill, packaged)
            catalog = root / "catalog.json"
            catalog.write_bytes(b"{}")
            (frontend / "skills").mkdir()
            shutil.copy2(catalog, frontend / "skills/catalog.json")
            BUILD.frontend_evidence(frontend, skill, catalog)
            (frontend / "skills/catalog.json").write_bytes(b"[]")
            with self.assertRaisesRegex(ValueError, "catalogs differ"):
                BUILD.frontend_evidence(frontend, skill, catalog)
            packaged.unlink()
            packaged.symlink_to(skill)
            with self.assertRaisesRegex(ValueError, "symbolic links"):
                BUILD.frontend_evidence(frontend, skill)
    def test_linux_candidates_verify_extracted_pins_and_native_architecture(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            staged = root / "target/desktop-companion"
            companions(staged)
            output = root / "output"
            output.mkdir()
            work = root / "work"
            work.mkdir()
            for folder, suffix in [("deb", "deb"), ("appimage", "AppImage")]:
                bundle = root / "target/release/bundle" / folder
                bundle.mkdir(parents=True)
                (bundle / f"ACORN_1.2.3.{suffix}").write_bytes(b"package fixture")
            def command(*arguments, **kwargs):
                if arguments[-1] == "Architecture":
                    result = "amd64"
                elif arguments[-1] == "Version":
                    result = "1.2.3"
                else:
                    extracted = arguments[-1] if "--extract" in arguments else kwargs["cwd"] / "squashfs-root"
                    shutil.copytree(staged, extracted / "usr/lib/ACORN/companion")
                    executable = extracted / "usr/bin/acorn-desktop"
                    executable.parent.mkdir(parents=True)
                    executable.write_text("".join((staged / f"{name}.sha256").read_text() for name in ["acorn", "acornd"]))
                    result = ""
                return result
            with patch.object(BUILD, "run", side_effect=command):
                rows = BUILD.linux_artifacts(root, work, output, "1.2.3", "x86_64")
            self.assertEqual([path.name for _, path in rows], ["acorn-desktop-1.2.3-linux-x86_64.deb", "acorn-desktop-1.2.3-linux-x86_64.AppImage"])
            with patch.object(BUILD, "run", return_value="arm64"):
                with self.assertRaisesRegex(ValueError, "architecture"):
                    BUILD.linux_artifacts(root, work, output, "1.2.3", "x86_64")
    def test_macos_seals_without_resigning_helpers_and_notarizes_both_containers(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            app, _, _, _ = app_fixture(root)
            output = root / "output"
            output.mkdir()
            calls = []
            def command(*arguments, **_kwargs):
                calls.append(arguments)
                if arguments[:2] == ("hdiutil", "attach"):
                    shutil.copytree(app, root / "mounted/ACORN.app")
            with patch.object(BUILD, "run", side_effect=command), patch.object(BUILD, "notarize") as notary:
                result = BUILD.macos_artifact(root, root, output, "1.2.3", "aarch64", "Developer ID Application: Fixture", "profile")
            signing = [call for call in calls if call[0] == "codesign" and "--sign" in call]
            self.assertEqual([call[-1] for call in signing], [app, result[0][1]])
            self.assertTrue(all("--deep" not in call for call in signing))
            self.assertEqual([call.args[1] for call in notary.call_args_list], [app, result[0][1]])
            self.assertEqual(result[0][1].name, "acorn-desktop-1.2.3-macos-aarch64.dmg")
    def test_native_target_refuses_deferred_and_cross_platform_rows(self):
        self.assertEqual(BUILD.native_target("Darwin", "arm64"), ("macos", "aarch64"))
        self.assertEqual(BUILD.native_target("Linux", "x86_64"), ("linux", "x86_64"))
        self.assertEqual(BUILD.native_target("Linux", "aarch64"), ("linux", "aarch64"))
        for system, architecture in [("Windows", "AMD64"), ("Darwin", "x86_64"), ("Linux", "riscv64")]:
            with self.assertRaises(ValueError):
                BUILD.native_target(system, architecture)
    def test_notarization_requires_accepted_status_before_stapling(self):
        with tempfile.TemporaryDirectory() as temporary:
            evidence = Path(temporary) / "receipt.json"
            for status in ["Invalid", "In Progress", None]:
                with patch.object(BUILD, "run", return_value=json.dumps({"id": "fixture", "status": status})) as command:
                    with self.assertRaisesRegex(ValueError, "not accepted"):
                        BUILD.notarize("app.zip", "ACORN.app", "profile", evidence)
                    self.assertEqual(command.call_count, 1)
            with patch.object(BUILD, "run", return_value='{"id":"fixture","status":"Accepted"}') as command:
                BUILD.notarize("app.zip", "ACORN.app", "profile", evidence)
                self.assertEqual(command.call_count, 4)
                self.assertEqual(command.call_args.args, ("xcrun", "stapler", "validate", "ACORN.app"))
            failure = subprocess.CalledProcessError(1, "notarytool", output='{"status":"Invalid"}')
            with patch.object(BUILD, "run", side_effect=failure):
                with self.assertRaises(subprocess.CalledProcessError):
                    BUILD.notarize("app.zip", "ACORN.app", "profile", evidence)
                self.assertEqual(json.loads(evidence.read_text())["status"], "Invalid")
    def test_provenance_refuses_dirty_or_mismatched_tags(self):
        with patch.dict(os.environ, {}, clear=True):
            with patch.object(BUILD, "run", return_value=" M changed") as command:
                with self.assertRaisesRegex(ValueError, "clean committed"):
                    BUILD.provenance(Path("checkout"), "1.2.3")
                self.assertEqual(command.call_count, 1)
            with patch.object(BUILD, "run", side_effect=["", "a" * 40, "b" * 40]):
                with self.assertRaisesRegex(ValueError, "tag must point"):
                    BUILD.provenance(Path("checkout"), "1.2.3")
            with patch.object(BUILD, "run", side_effect=["", "a" * 40, "a" * 40]):
                self.assertEqual(BUILD.provenance(Path("checkout"), "1.2.3"), "a" * 40)
            with patch.dict(os.environ, {"CI_COMMIT_TAG": "v0.0.0"}), patch.object(BUILD, "run", side_effect=["", "a" * 40, "a" * 40]):
                with self.assertRaisesRegex(ValueError, "CI tag"):
                    BUILD.provenance(Path("checkout"), "1.2.3")
    def test_staging_signs_release_bytes_before_hashing(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            script = root / "crates/acorn-desktop/stage-companion.py"
            script.parent.mkdir(parents=True)
            shutil.copy2(Path(__file__).parents[1] / "stage-companion.py", script)
            (root / "Cargo.toml").write_text('[workspace.package]\nversion = "1.2.3"\n')
            source = root / "target/release"
            source.mkdir(parents=True)
            for name in ["acorn", "acornd"]:
                (source / name).write_bytes(b"unsigned")
            def sign(arguments, **_kwargs):
                if "--sign" in arguments:
                    Path(arguments[-1]).write_bytes(b"signed")
            arguments = [str(script), "--profile", "release", "--signing-identity", "Developer ID Application: Fixture"]
            with patch("sys.argv", arguments), patch("sys.platform", "darwin"), patch("subprocess.run", side_effect=sign), patch("subprocess.check_output", side_effect=["acorn-cli 1.2.3", "acorn-daemon 1.2.3"]):
                runpy.run_path(str(script), run_name="__main__")
            for name in ["acorn", "acornd"]:
                self.assertEqual((root / "target/desktop-companion" / f"{name}.sha256").read_text().strip(), hashlib.sha256(b"signed").hexdigest())
                self.assertEqual((source / "companion" / name).read_bytes(), b"signed")
                self.assertEqual((source / name).read_bytes(), b"unsigned")

if __name__ == "__main__":
    unittest.main()
