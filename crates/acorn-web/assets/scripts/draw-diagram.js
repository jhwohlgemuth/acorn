// SPDX-License-Identifier: MIT
// Draw one Pikchr or Mermaid source in light colours with the drawing step plan details use.
const [language, source] = __acornArgs;
if (!window.acornDiagram) await new Promise((resolve) => window.addEventListener('acorn-diagram-ready', resolve, { once: true }));
const { error, svg } = await window.acornDiagram.draw(language, source);
return svg ? { Ok: svg } : { Err: error ?? 'the renderer returned nothing' };
