// Oakley as the picture of a system notification: the resting drawings on a light tile, which reads on any system theme.
// Browsers and systems take no SVG there, so Chromium draws PNGs. The app and ACORN Desktop both use these files.
// Usage (from the repository root, after gen-oakley.mjs): node crates/acorn-web/design-system/oakley/gen-notification.mjs
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const SIZE = 256;
const drawings = { notification: 'svg/oakley-idle.svg', 'notification-pixel': 'svg/pixel/oakley-pixel-idle.svg' };
const browser = await chromium.launch();
const page = await browser.newPage({ reducedMotion: 'reduce', viewport: { width: SIZE, height: SIZE } });
for (const [name, source] of Object.entries(drawings)) {
  const drawing = await readFile(new URL(source, import.meta.url), 'utf8');
  await page.setContent(`<style>html,body{margin:0;background:transparent}div{box-sizing:border-box;width:${SIZE}px;height:${SIZE}px;padding:20px;border-radius:56px;background:#f4f7f2;--oakley-ink:#00662c}div>svg{display:block;width:100%;height:100%}</style><div>${drawing}</div>`);
  await page.screenshot({ path: fileURLToPath(new URL(`../../assets/oakley/${name}.png`, import.meta.url)), omitBackground: true });
}
await browser.close();
