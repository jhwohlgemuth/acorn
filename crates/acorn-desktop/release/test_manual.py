"""Offline checks for manual preview upload identity and refusal boundaries."""
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("publish_manual", Path(__file__).with_name("publish-manual.py"))
PUBLISH = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PUBLISH)
CASK_SPEC = importlib.util.spec_from_file_location("preview_cask", Path(__file__).with_name("preview-cask.py"))
CASK = importlib.util.module_from_spec(CASK_SPEC)
CASK_SPEC.loader.exec_module(CASK)


class ManualPublicationTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.directory = Path(self.temporary.name) / "0.8.1-unsigned-release-20261130T000000Z"
        self.directory.mkdir()
        self.archive = "acorn-desktop-0.8.1-macos-aarch64-unsigned-release.zip"
        (self.directory / self.archive).write_bytes(b"disposable archive fixture")
        for name in [self.archive + ".sha256", "INSTALL.txt", "frontend-files.json"]:
            (self.directory / name).write_text("fixture")
        (self.directory / "build-evidence.json").write_text(json.dumps({
            "archive": self.archive, "archive_sha256": PUBLISH.digest(self.directory / self.archive),
            "signature": "ad-hoc", "signed_and_notarized": False,
        }))

    def test_changed_local_archive_prevents_any_request(self):
        (self.directory / self.archive).write_bytes(b"changed")
        with patch.object(PUBLISH, "api") as api, self.assertRaisesRegex(ValueError, "no longer matches"):
            PUBLISH.publish(self.directory)
        api.assert_not_called()

    def test_conflicting_remote_archive_is_never_overwritten(self):
        def api(method, endpoint, destination=None, source=None):
            self.assertEqual(method, "GET")
            destination.write_bytes(b"different published bytes")
            return subprocess.CompletedProcess([], 0, stderr=b"")
        with patch.object(PUBLISH, "api", side_effect=api), self.assertRaisesRegex(ValueError, "overwrite"):
            PUBLISH.publish(self.directory)

    def test_upload_verify_and_retry_reuses_identical_bytes(self):
        remote = {}
        writes = []
        def api(method, endpoint, destination=None, source=None):
            self.assertIn("/acorn-desktop-manual/0.8.1-unsigned-release-", endpoint)
            if method == "PUT":
                remote[endpoint] = source.read_bytes()
                writes.append(endpoint)
                result = subprocess.CompletedProcess([], 0, stderr=b"")
            elif endpoint in remote:
                destination.write_bytes(remote[endpoint])
                result = subprocess.CompletedProcess([], 0, stderr=b"")
            else:
                result = subprocess.CompletedProcess([], 1, stderr=b"404 Not Found")
            return result
        def public_download(url, destination):
            destination.write_bytes(remote[url.split("/api/v4/", 1)[1]])
        with patch.object(PUBLISH, "api", side_effect=api), patch.object(PUBLISH, "public_download", side_effect=public_download), patch("builtins.print"):
            PUBLISH.publish(self.directory)
            PUBLISH.publish(self.directory)
        self.assertEqual(len(writes), 5)
        self.assertEqual(len(json.loads((self.directory / "publication.json").read_text())["urls"]), 5)

    def test_authentication_failure_does_not_upload(self):
        with patch.object(PUBLISH, "api", return_value=subprocess.CompletedProcess([], 1, stderr=b"401 Unauthorized")) as api:
            with self.assertRaisesRegex(ValueError, "authentication"):
                PUBLISH.publish(self.directory)
        self.assertEqual(api.call_count, 1)

    def test_anonymous_mismatch_prevents_publication_receipt(self):
        def api(method, endpoint, destination=None, source=None):
            self.assertEqual(method, "GET")
            destination.write_bytes((self.directory / endpoint.rsplit("/", 1)[1]).read_bytes())
            return subprocess.CompletedProcess([], 0, stderr=b"")
        def public_download(url, destination):
            destination.write_bytes(b"wrong public bytes")
        with patch.object(PUBLISH, "api", side_effect=api), patch.object(PUBLISH, "public_download", side_effect=public_download):
            with self.assertRaisesRegex(ValueError, "Anonymous download hash mismatch"):
                PUBLISH.publish(self.directory)
        self.assertFalse((self.directory / "publication.json").exists())

    def test_cask_refuses_unverified_publication_before_commands(self):
        (self.directory / "publication.json").write_text(json.dumps({"urls": [], "verification": "authenticated only"}))
        with patch.object(CASK.subprocess, "run") as run, self.assertRaisesRegex(ValueError, "Public download verification"):
            CASK.generate(self.directory, publish=True)
        run.assert_not_called()


if __name__ == "__main__":
    unittest.main()
