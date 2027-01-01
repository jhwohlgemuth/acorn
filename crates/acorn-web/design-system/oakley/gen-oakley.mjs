// Oakley avatar generator: chubby acorn, solid mono, two ridge waves on the cap, no mouth.
// Usage (from the repository root): node crates/acorn-web/design-system/oakley/gen-oakley.mjs [out-dir, default: the svg folder beside this script]
import { writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const out = resolve(process.argv[2] ?? join(dirname(fileURLToPath(import.meta.url)), 'svg'));
mkdirSync(out, { recursive: true });

const NUT = 'M12 33 C12 50 22 58.5 32 60 C42 58.5 52 50 52 33 Z';
const CAP = 'M8 32 C8 19.5 19 13 32 13 C45 13 56 19.5 56 32 C56 34.6 54.2 36 51.5 36 L12.5 36 C9.8 36 8 34.6 8 32 Z';
const STEM = 'M32 13.5 C32 10 31 8 28.5 6.8';
const LED = [27.2, 6.2];
const WAVES = 'M8 18.8 C12 18.8 16 23.2 20 23.2 S28 18.8 32 18.8 S40 23.2 44 23.2 S52 18.8 56 18.8 M6 25.3 C10.5 25.3 15.5 29.7 20 29.7 S28 25.3 32 25.3 S40 29.7 44 29.7 S53 25.3 58 25.3';

const STROKE = 'fill="none" stroke="#000" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"';
const pill = (x, cls = '') => `<rect class="${cls}" x="${x}" y="40" width="4.6" height="8" rx="2.3" fill="#000"/>`;
const pills = (cls = '', clsRight = cls) => pill(23.2, cls) + pill(36.2, clsRight);
const happy = (cls = '') => `<g class="${cls}"><path d="M22.5 46 L25.5 43 L28.5 46 M35.5 46 L38.5 43 L41.5 46" ${STROKE}/></g>`;
const bars = () => [[4, -0.6], [8, -0.15], [12, -0.45], [9, 0], [5, -0.3]]
  .map(([height, delay], i) => `<rect class="ok-bar" style="animation-delay:${delay}s" x="${21.4 + i * 4.6}" y="${45 - height / 2}" width="2.8" height="${height}" rx="1.4" fill="#000"/>`)
  .join('');
const arcs = (cls) => {
  const point = (r, deg) => [LED[0] + r * Math.cos((deg * Math.PI) / 180), LED[1] + r * Math.sin((deg * Math.PI) / 180)].map((n) => +n.toFixed(2));
  return [6, 9.5].map((r, i) => {
    const [x1, y1] = point(r, 200);
    const [x2, y2] = point(r, 290);
    return `<path class="${cls} ok-arc${i + 1}" d="M${x1} ${y1} A${r} ${r} 0 0 1 ${x2} ${y2}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" opacity="0"/>`;
  }).join('');
};

// `data-oakley-look` on a drawing, or on anything around it, points the open eyes: top-left, top, top-right, right,
// bottom-right, bottom, bottom-left or left. `data-oakley-curious` opens them wider; so they stay clear of the cap, they do not rise then.
// Eyes and bars scale around a height given in the drawing's own units: inside a mask, Firefox places `transform-box: fill-box` wrongly.
// Keyframes shared by every file. Class names are prefixed so inlined copies do not clash with page CSS.
const KEYFRAMES = `
  .oakley{color:var(--oakley-ink,#98c379)}
  .ok-led{fill:var(--oakley-led,currentColor)}
  .ok-wink{transform-origin:0 44px}.ok-bar{transform-origin:0 45px}
  .ok-blink{animation:ok-blink 5s infinite}
  @keyframes ok-blink{0%,93%,100%{y:40px;height:8px}96%{y:43.5px;height:1px}}
  .ok-bar{animation:ok-wave .9s infinite ease-in-out}
  @keyframes ok-wave{0%,100%{transform:scaleY(.5)}50%{transform:scaleY(1)}}
  .ok-bob{animation:ok-bob .45s infinite ease-in-out alternate}
  @keyframes ok-bob{to{transform:translateY(-1.6px)}}
  .ok-pulse{animation:ok-pulse 1.1s infinite}
  @keyframes ok-pulse{50%{opacity:.25}}
  @keyframes ok-glance{0%,15%{transform:translate(0,0)}25%,75%{transform:translate(-3px,-1.6px)}85%,100%{transform:translate(0,0)}}
  @keyframes ok-arc{0%{opacity:0}30%{opacity:1}100%{opacity:0}}
  @keyframes ok-dbl{0%,70%,77%,84%,100%{y:40px;height:8px}73.5%,80.5%{y:43.5px;height:1px}}
  @keyframes ok-hop{0%,45%,100%{transform:translateY(0) scaleY(1)}10%{transform:scaleY(.9)}22%{transform:translateY(-5px) scaleY(1.04)}34%{transform:translateY(0) scaleY(.94)}}
  @keyframes ok-huh{0%,15%,80%,100%{opacity:0;transform:translateY(2px)}25%,70%{opacity:1;transform:translateY(0)}}
  @keyframes ok-bored{0%,100%{transform:translateY(0)}25%,75%{transform:translateY(2px)}}
  @keyframes ok-z1{0%,4%,52%,100%{opacity:0;transform:translateY(2px)}8%,46.7%{opacity:1;transform:translateY(-2px)}}
  @keyframes ok-z2{0%,13.3%,52%,100%{opacity:0;transform:translateY(2px)}17.3%,46.7%{opacity:1;transform:translateY(-2px)}}
  @keyframes ok-z3{0%,22.7%,52%,100%{opacity:0;transform:translateY(2px)}26.7%,46.7%{opacity:1;transform:translateY(-2px)}}
  @keyframes ok-wig{0%,55%,100%{transform:rotate(0)}10%{transform:rotate(-7deg)}20%{transform:rotate(7deg)}30%{transform:rotate(-5deg)}40%{transform:rotate(3deg)}}
  @keyframes ok-wink{0%,20%,70%,100%{transform:scaleY(1)}26%,64%{transform:scaleY(0)}}
  @keyframes ok-caret{0%,22%,68%,100%{opacity:0}28%,62%{opacity:1}}
  .ok-body{transform-origin:32px 60px}
  [data-oakley-look^=top]{--oakley-look-y:-1}[data-oakley-look^=bottom]{--oakley-look-y:1}[data-oakley-look$=left]{--oakley-look-x:-1}[data-oakley-look$=right]{--oakley-look-x:1}
  .ok-look{transform:translate(calc(var(--oakley-look-x,0)*3.6px),max(calc(var(--oakley-look-y,0)*2.4px),-1.4px));transition:transform .18s ease-out}
  [data-oakley-curious] .ok-look{transform:translate(calc(var(--oakley-look-x,0)*3.6px),max(calc(var(--oakley-look-y,0)*2.4px),0px)) scale(1.12,1.15);transform-origin:32px 48px}`;

// count: how many times a one-shot plays. States loop forever except "news", which settles after two passes.
const ACTION_CSS = (count) => `
  .ok-glance{animation:ok-glance 3.2s ${count} ease-in-out}
  .ok-arc{animation:ok-arc 1.4s ${count === 'infinite' ? 'infinite' : count * 2}}
  .ok-arc2{animation-delay:.25s}
  .ok-dbl{animation:ok-dbl 2.4s ${count}}
  .ok-hop{animation:ok-hop 1.8s ${count}}
  .ok-huh{opacity:0;animation:ok-huh 1.8s ${count}}
  .ok-bored{animation:ok-bored 2.4s ${count}}
  .ok-sleep path{opacity:0;animation:ok-z1 12s ${count}}
  .ok-sleep path:nth-child(2){animation-name:ok-z2}
  .ok-sleep path:nth-child(3){animation-name:ok-z3}
  .ok-wig{animation:ok-wig 2s ${count}}
  .ok-wink{animation:ok-wink 1.6s ${count}}
  .ok-caret{opacity:0;animation:ok-caret 1.6s ${count}}`;

const LOOK_AROUND_CSS = (count) => `
  .ok-look-around{animation:ok-look-around 8s ${count} ease-in-out}
  @keyframes ok-look-around{0%,2%,98%,100%{transform:translate(0,0)}6%,14%{transform:translate(-3.6px,-1.4px)}17%,25%{transform:translate(0px,-1.4px)}28%,36%{transform:translate(3.6px,-1.4px)}39%,47%{transform:translate(3.6px,0px)}50%,58%{transform:translate(3.6px,2.4px)}61%,69%{transform:translate(0px,2.4px)}72%,80%{transform:translate(-3.6px,2.4px)}83%,91%{transform:translate(-3.6px,0px)}}`;

const WINK_TILT_CSS = (count) => `
  .ok-wink-tilt{animation:ok-wink-tilt 1.6s ${count} ease-in-out}
  @keyframes ok-wink-tilt{0%,20%,75%,100%{transform:rotate(0)}30%,60%{transform:rotate(4deg)}}`;

const NOD_CSS = (count) => `
  .ok-nod{animation:ok-nod 1.2s ${count} ease-in-out}
  .ok-nod-eyes{animation:ok-nod-eyes 1.2s ${count} ease-in-out}
  @keyframes ok-nod{0%,45%,70%,100%{transform:translateY(0) scaleY(1)}20%{transform:translateY(1px) scaleY(.9)}57%{transform:translateY(.5px) scaleY(.95)}}
  @keyframes ok-nod-eyes{0%,45%,70%,100%{transform:translateY(0)}20%{transform:translateY(3px)}57%{transform:translateY(1.6px)}}`;

const STRETCH_CSS = (count) => `
  .ok-stretch{animation:ok-stretch 1.8s ${count} ease-in-out}
  .ok-stretch-open{animation:ok-stretch-open 1.8s ${count}}
  .ok-stretch-shut{opacity:0;animation:ok-stretch-shut 1.8s ${count}}
  @keyframes ok-stretch{0%,8%,66%,100%{transform:scale(1,1)}18%{transform:scale(1.04,.93)}34%,48%{transform:scale(.94,1.12)}58%{transform:scale(1.03,.95)}}
  @keyframes ok-stretch-open{0%,50%{opacity:0;y:43.5px;height:1px}52%{opacity:1;y:43.5px;height:1px}58%,70%{opacity:1;y:42.5px;height:3px}75%{opacity:1;y:43.5px;height:1px}84%,100%{opacity:1;y:40px;height:8px}}
  @keyframes ok-stretch-shut{0%,50%{opacity:1}52%,100%{opacity:0}}`;

const REDUCED = `
  @media (prefers-reduced-motion:reduce){.oakley *{animation:none!important;transition:none!important}.ok-huh,.ok-sleep path{opacity:1}}`;

// Each entry: mask features (black cut-outs), overlay drawn on top, body wrapper class, LED class; `fixed` features are no open eyes and do not look around.
const POSES = {
  // states
  idle: { features: () => pills('ok-blink') },
  thinking: { features: bars, led: 'ok-pulse', fixed: true },
  speaking: { features: () => happy('ok-bob') },
  news: { features: () => `<g class="ok-glance">${pills()}</g>`, overlay: () => arcs('ok-arc'), count: 2 },
  // actions (one-shot in the app; preview files loop)
  glance: { features: () => `<g class="ok-glance">${pills()}</g>` },
  'look-around': { features: () => `<g class="ok-look-around">${pills()}</g>`, fixed: true },
  'double-blink': { features: () => pills('ok-dbl') },
  broadcast: { features: () => pills(), overlay: () => arcs('ok-arc') },
  hop: { features: () => pills(), body: 'ok-hop' },
  nod: { features: () => `<g class="ok-nod-eyes">${pills()}</g>`, body: 'ok-nod' },
  stretch: { features: () => `<path class="ok-stretch-shut" d="M22.5 43.5 Q25.5 47 28.5 43.5 M35.5 43.5 Q38.5 47 41.5 43.5" ${STROKE}/>${pills('ok-stretch-open')}`, body: 'ok-stretch' },
  huh: { features: () => '<rect x="23.2" y="41" width="4.6" height="5" rx="2.3" fill="#000"/>' + pill(36.2), overlay: () => '<g class="ok-huh" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M55 41.5 C55 39.5 60 39.5 60 42 C60 43.4 57.6 44 57.6 45.5"/><circle cx="57.6" cy="48.3" r="1.4" fill="currentColor" stroke="none"/></g>' },
  wiggle: { features: () => happy(), body: 'ok-wig' },
  wink: { features: () => pills('', 'ok-wink') + '<path class="ok-caret" d="M35.2 45.6 L38.5 42.2 L41.8 45.6" fill="none" stroke="#000" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>', body: 'ok-wink-tilt' },
  bored: { features: () => '<rect x="22.5" y="42" width="7" height="3" rx="1.5" fill="#000"/><rect x="35.5" y="42" width="7" height="3" rx="1.5" fill="#000"/>', overlay: () => '<g class="ok-bored-dots" fill="currentColor"><circle cx="51" cy="53" r="1.5"/><circle cx="56" cy="53" r="1.5"/><circle cx="61" cy="53" r="1.5"/></g>', body: 'ok-bored' },
  sleeping: { fixed: true, features: () => `<path d="M22.5 43.5 Q25.5 47 28.5 43.5 M35.5 43.5 Q38.5 47 41.5 43.5" ${STROKE}/>`, overlay: () => '<g class="ok-sleep" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"><path d="M37.5 1.5 H44 L37.5 7.5 H44" stroke-width="2"/><path d="M49 6 H54 L49 10.5 H54" stroke-width="1.7"/><path d="M57 14 H61 L57 17.5 H61" stroke-width="1.4"/></g>' },
};

const svg = (name, pose) => {
  const mask = `oakley-${name}-mask`;
  const count = pose.count ?? 'infinite';
  return `<svg xmlns="http://www.w3.org/2000/svg" class="oakley" width="64" height="64" viewBox="0 0 64 64" overflow="visible" role="img" aria-label="Oakley">
  <title>Oakley</title>
  <style>${KEYFRAMES}${ACTION_CSS(count)}${name === 'wink' ? WINK_TILT_CSS(count) : ''}${name === 'look-around' ? LOOK_AROUND_CSS(count) : ''}${name === 'nod' ? NOD_CSS(count) : ''}${name === 'stretch' ? STRETCH_CSS(count) : ''}${REDUCED}
  </style>
  <defs>
    <mask id="${mask}">
      <rect x="-8" y="-8" width="80" height="80" fill="#fff"/>
      <path d="M10 37 H54" stroke="#000" stroke-width="2.4"/>
      <path d="${WAVES}" fill="none" stroke="#000" stroke-width="1.7" stroke-linecap="round"/>
      ${pose.fixed ? pose.features() : `<g class="ok-look">${pose.features()}</g>`}
    </mask>
  </defs>
  <g class="ok-body ${pose.body ?? ''}">
    <g mask="url(#${mask})" fill="currentColor"><path d="${NUT}"/><path d="${CAP}"/></g>
    <path d="${STEM}" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round"/>
    <circle class="ok-led ${pose.led ?? ''}" cx="${LED[0]}" cy="${LED[1]}" r="3"/>
    ${pose.overlay ? pose.overlay() : ''}
  </g>
</svg>
`;
};

// Static favicon: no animation, waves dropped (they vanish at 16px anyway).
const favicon = `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">
  <style>svg{color:#98c379}@media (prefers-color-scheme:light){svg{color:#00662c}}</style>
  <mask id="m"><rect width="64" height="64" fill="#fff"/><path d="M10 37 H54" stroke="#000" stroke-width="2.4"/>${pills()}</mask>
  <g mask="url(#m)" fill="currentColor"><path d="${NUT}"/><path d="${CAP}"/></g>
  <path d="${STEM}" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round"/>
  <circle cx="${LED[0]}" cy="${LED[1]}" r="3" fill="currentColor"/>
</svg>
`;

Object.entries(POSES).forEach(([name, pose]) => writeFileSync(join(out, `oakley-${name}.svg`), svg(name, pose)));
writeFileSync(join(out, 'oakley-favicon.svg'), favicon);
// Pixel variant: standalone previews loop their actions; "news" still settles after two passes.
await import('./pixel.js');
const pixelOut = join(out, 'pixel');
const pixelCss = (name) => `.oakley{color:var(--oakley-ink,#98c379);--okp-n:infinite}.ok-led{fill:var(--oakley-led,currentColor)}\n${globalThis.OakleyPixel.CSS}${name === 'wink' ? globalThis.OakleyPixel.WINK_CSS : ''}${name === 'look-around' ? globalThis.OakleyPixel.LOOK_AROUND_CSS : ''}${name === 'nod' ? globalThis.OakleyPixel.NOD_CSS : ''}${name === 'stretch' ? globalThis.OakleyPixel.STRETCH_CSS : ''}`;
mkdirSync(pixelOut, { recursive: true });
globalThis.OakleyPixel.POSES.forEach((name) => writeFileSync(join(pixelOut, `oakley-pixel-${name}.svg`), globalThis.OakleyPixel.svg(name, { extra: ' xmlns="http://www.w3.org/2000/svg"' }).replace('<defs>', `<title>Oakley</title><style>${pixelCss(name)}</style><defs>`) + '\n'));
