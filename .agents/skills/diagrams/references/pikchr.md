# Pikchr

Apply [style.md](style.md) first; this reference maps it to Pikchr and adds the Pikchr-specific structure, rendering, and acceptance rules. Keep the editable `.pikchr` source as the authority and regenerate derived images and embedded copies from it.

## Reference assets

Use the workflow map in `assets/` as the visual reference, while adapting its steps and responsibilities to the requested process.

- Read [examples.md](examples.md) for complete, copyable code examples: a basic flow with roles, a correction branch with routed arrows and a manual milestone, and a standalone NEW callout. It also includes a minimal rendering setup.
- Read [../assets/workflow-map.pikchr](../assets/workflow-map.pikchr) for tested layout, arrow routing, role badges, and NEW syntax. Copy and adapt it rather than editing this skill's reference for a one-off diagram.
- Inspect [../assets/workflow-map.svg](../assets/workflow-map.svg) for the intended appearance. This is a style example, not evidence that the illustrated process exists in another project.

## Map the standard to Pikchr

Write colors from the [style.md](style.md#visual-language) palette as Pikchr hex literals (`fill 0xE8F1FB`, `color 0x183C43`). Draw role labels as flat rectangular badges with badge text `0xFFFFFF`.

- Set body ink with `color = 0x183C43`.
- Default `scale = 1`, `fontscale = 1.15`; set Arial/Helvetica/sans-serif in the rendered SVG.
- Typical main block: `2.2in × 0.8in`, corner radius `0.08in`, no border (`thickness 0`). Short command steps can use `1.8in × 0.75in`. Expand blocks or shorten wording when content needs more space.
- Role badges are about `0.24in` tall with `0.06in` corner radius, centered on the top edge. Size width to the label; use bold small text.
- Solid process arrows: `thick color 0x00662C`. Secondary connectors: `dashed color 0x506A70`.

### NEW callouts

Use NEW only where the requested process needs that distinction; it is not a role. Keep it visually different from the common role-label design: a yellow **oval**, dark outline, and larger bold lettering at the upper-left edge. When a block also has a role badge, move that role badge toward the upper-right edge.

This decoration snippet assumes a process block named `S`; the [standalone example](examples.md#3-distinct-new-callout) includes its definition.

```pikchr
ellipse "NEW" bold wid 0.7in ht 0.34in fill 0xFFE466 color 0x754300 thickness 0.012in at S.nw+(0.4in,0)
box "USER" bold small wid 0.7in ht 0.24in rad 0.06in fill 0x205795 color 0xFFFFFF thickness 0 at S.ne+(-0.5in,0)
```

Pikchr stroke thickness uses diagram lengths. Specify a small explicit unit such as `0.012in`; a bare `1.5` is not a 1.5-point stroke and can overwhelm the drawing.

## Structure and connectors

Prefer left-to-right action sequences with related branches aligned in rows. The reference places the edit/correction branch above the new-submission path, developer commands below it, and shared notifications in a wide footer block. Reuse that structure when it fits; do not force unrelated processes into those exact rows.

- Name blocks (`S:`, `R:`, etc.) and position them relative to one another with `at S+(...)`.
- Keep comparable actions the same size. Use `same` carefully: it inherits the most recent compatible shape, so place decorative badges after the process blocks and arrows.
- Leave approximately `0.4–0.5in` between adjacent blocks and enough vertical space for badges and routed connectors.
- Attach arrows to block anchors (`.e`, `.w`, `.n`, `.s`). Use orthogonal routes through whitespace for returns or row changes; avoid diagonals through text, crossings, and long ambiguous lines.
- If a centered badge straddles the destination's top edge, end an incoming arrow at the badge's upper edge, such as `SL.n+(0,0.12in)`, so its arrowhead remains visible.
- Draw connectors before decorative badges. Check that badge layering does not hide arrowheads.

## Render

Use a working Pikchr renderer available in the project. The reference was rendered with `mdbook` and `mdbook-pikchr`: a temporary book with a `pikchr` fenced block and `[preprocessor.pikchr]` in `book.toml` ([setup](examples.md#render-the-examples-with-mdbook)). Extract the resulting SVG, preserving its viewBox and setting an explicit sans-serif font. The preprocessor may emit `viewbox`; normalize it to `viewBox` before standalone SVG rasterization. Give the renderer LF line endings: with CRLF source (common in Windows checkouts) `mdbook-pikchr` silently draws only the first statement.

Then distribute as [style.md](style.md#render-and-distribute) describes.

## Pikchr acceptance

In addition to the [shared checks](style.md#visual-acceptance), verify:

- Role badges are explicit and their colors agree across copies; NEW remains distinct and on the left.
- Badges do not hide arrowheads, and badge text does not collide with block text.
- Stroke thicknesses use explicit small units.
