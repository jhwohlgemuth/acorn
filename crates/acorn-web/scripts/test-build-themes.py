"""Contract tests for package discovery, publication, and incremental regeneration."""
import importlib.util
import json
import re
import subprocess
import time
from pathlib import Path
import shutil
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location('build_themes', Path(__file__).with_name('build-themes.py'))
BUILD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BUILD)


class ThemeBuildTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        shutil.copytree(BUILD.ROOT / 'themes', self.root / 'themes')
        for name in ['assets/app.template.css', 'index.template.html', 'geospatial/src/map.template.css', 'design-system/components.json']:
            target = self.root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(BUILD.ROOT / name, target)
        BUILD.generate(self.root)

    def fixture(self):
        directory = self.root / 'themes/example'
        directory.mkdir()
        manifest = json.loads((self.root / 'themes/acorn-light/theme.json').read_text())
        manifest.update(id='example', label='Example', group='', pickerClass='theme-selector-example', order=10)
        (directory / 'theme.json').write_text(json.dumps(manifest))
        tokens = (self.root / 'themes/acorn-light/tokens.css').read_text()
        declarations = re.search(r'--canvas:[^}]+', tokens)[0]
        (directory / 'tokens.css').write_text(f'.workspace[data-theme=example]{{{declarations}}}')
        return directory

    def test_add_edit_remove_package_updates_every_consumer(self):
        directory = self.fixture()
        original = BUILD.fingerprint(self.root)
        BUILD.generate(self.root)
        for name in ['index.html', 'assets/generated/themes/registry.mjs', 'assets/generated/themes/registry.ts', 'src/themes_generated.rs', 'design-system/components.json']:
            self.assertIn('example', (self.root / name).read_text(), name)
        self.assertIn('.workspace[data-theme=example]', (self.root / 'assets/app.css').read_text())
        tokens = directory / 'tokens.css'
        tokens.write_text(tokens.read_text().replace('#f7f8fa', '#ffffff'))
        self.assertNotEqual(original, BUILD.fingerprint(self.root))
        BUILD.generate(self.root)
        self.assertIn('#ffffff', (self.root / 'assets/app.css').read_text())
        shutil.rmtree(directory)
        BUILD.generate(self.root)
        self.assertNotIn('example', (self.root / 'assets/generated/themes/registry.mjs').read_text())
        self.assertNotIn('theme=example', (self.root / 'assets/app.css').read_text())

    def test_formatted_token_declarations_preserve_root_palette_and_preview(self):
        directory = self.fixture()
        tokens = directory / 'tokens.css'
        formatted = tokens.read_text().replace('{', '{\n    ').replace(';', ';\n    ').replace('}', '\n}')
        tokens.write_text(re.sub(r'(--[\w-]+):', r'\1 : ', formatted))
        BUILD.generate(self.root)
        self.assertIn('--preview-canvas:#f7f8fa', (self.root / 'assets/app.css').read_text())
        self.assertRegex((self.root / 'index.html').read_text(), r'html\[data-theme=example\]\{--canvas\s*:\s*#f7f8fa')

    def test_declared_assets_are_bundled_and_cannot_escape_package(self):
        directory = self.fixture()
        asset = directory / 'sample.svg'
        asset.write_text('<svg xmlns="http://www.w3.org/2000/svg"/>')
        manifest = directory / 'theme.json'
        data = json.loads(manifest.read_text())
        data['assets'] = ['sample.svg']
        manifest.write_text(json.dumps(data))
        (directory / 'overrides.css').write_text('.workspace[data-theme=example]{background-image:url(sample.svg)}')
        BUILD.generate(self.root)
        self.assertIn('data:image/svg+xml;base64,', (self.root / 'assets/app.css').read_text())
        data['assets'] = ['../acorn-light/theme.json']
        manifest.write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError, 'invalid local asset'):
            BUILD.generate(self.root)

    def test_failed_validation_does_not_publish_partial_outputs(self):
        old = {p: p.read_bytes() for p in BUILD.render(self.root)}
        directory = self.fixture()
        (directory / 'tokens.css').write_text('.workspace[data-theme=example]{--canvas:red}')
        with self.assertRaisesRegex(ValueError, 'missing tokens'):
            BUILD.generate(self.root)
        self.assertEqual(old, {p: p.read_bytes() for p in old})

    def test_manifest_rejects_ids_capabilities_and_duplicate_slots(self):
        path = self.root / 'themes/retro/theme.json'
        original = json.loads(path.read_text())
        for update in [{'id': 'system'}, {'id': 'dark'}, {'id': '../bad'}, {'effect': 'eval'}, {'colorScheme': 'unknown'}, {'unexpected': True}]:
            path.write_text(json.dumps({**original, **update}))
            with self.assertRaises(ValueError):
                BUILD.generate(self.root)
        path.write_text(json.dumps(original))
        css = self.root / 'themes/retro/overrides.css'
        css.write_text(css.read_text() + '\n/* slot:1 */\n.workspace[data-theme=retro]{color:red}')
        with self.assertRaisesRegex(ValueError, 'Duplicate cascade slot'):
            BUILD.generate(self.root)

    def test_missing_output_and_stale_content_fail_check(self):
        path = self.root / 'assets/generated/themes/registry.ts'
        path.unlink()
        with self.assertRaisesRegex(ValueError, 'Stale theme outputs'):
            BUILD.generate(self.root, check=True)
        BUILD.generate(self.root)
        path.write_text('stale')
        with self.assertRaisesRegex(ValueError, 'Stale theme outputs'):
            BUILD.generate(self.root, check=True)

    def test_no_op_preserves_all_output_timestamps(self):
        paths = BUILD.render(self.root)
        times = {p: p.stat().st_mtime_ns for p in paths}
        self.assertEqual(BUILD.generate(self.root), [])
        self.assertEqual(times, {p: p.stat().st_mtime_ns for p in paths})
        BUILD.generate(self.root, check=True)

    def test_remote_styles_and_unregistered_slots_are_rejected(self):
        directory = self.fixture()
        override = directory / 'overrides.css'
        for css in ['@import "https://example.com/theme.css";', '/* slot:99999 */\n.workspace[data-theme=example]{color:red}']:
            override.write_text(css)
            with self.assertRaises(ValueError):
                BUILD.generate(self.root)

    def test_watcher_recovers_from_incomplete_package_and_detects_removal(self):
        process = subprocess.Popen(['python3', str(BUILD.ROOT / 'scripts/build-themes.py'), '--watch', '--root', str(self.root)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            directory = self.fixture()
            tokens = directory / 'tokens.css'
            content = tokens.read_text()
            tokens.unlink()
            time.sleep(0.4)
            self.assertIsNone(process.poll())
            tokens.write_text(content)
            registry = self.root / 'assets/generated/themes/registry.mjs'
            deadline = time.monotonic() + 5
            while 'example' not in registry.read_text() and time.monotonic() < deadline:
                time.sleep(0.05)
            self.assertIn('example', registry.read_text())
            shutil.rmtree(directory)
            deadline = time.monotonic() + 5
            while 'example' in registry.read_text() and time.monotonic() < deadline:
                time.sleep(0.05)
            self.assertNotIn('example', registry.read_text())
            self.assertIsNone(process.poll())
        finally:
            process.terminate()
            process.wait(timeout=5)


if __name__ == '__main__':
    unittest.main()
