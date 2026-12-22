# Mermaid

Apply [style.md](style.md) first; this reference maps it to Mermaid 11 and adds the Mermaid-specific structure, rendering, and acceptance rules. Keep the Mermaid source (a `.mmd` file or a `mermaid` Markdown fence) as the authority and regenerate derived images from it.

## When to prefer Mermaid

Prefer Mermaid when the layout can be automatic or the destination renders Mermaid natively: sequence, state, class and Gantt diagrams, simple flowcharts, and GitHub or GitLab Markdown. Prefer [Pikchr](pikchr.md) for laid-out process maps where placement matters: role badges, routed arrows, NEW callouts.

## Reference assets

- Read [../assets/workflow-map.mmd](../assets/workflow-map.mmd) for a complete, tested source: the same process as the Pikchr [workflow map](../assets/workflow-map.pikchr), drawn with the mapping below. Copy and adapt it rather than editing this skill's reference for a one-off diagram.
- Inspect [../assets/workflow-map-mermaid.svg](../assets/workflow-map-mermaid.svg) for the intended appearance, rendered with Mermaid 11.6.0. It is a style example, not evidence that the illustrated process exists in another project.

## Map the standard to Mermaid

Take the theme from the active brand, [../assets/brands/ornl/mermaid.config.json](../assets/brands/ornl/mermaid.config.json) for ORNL (see [Brand configuration](style.md#brand-configuration)): pass it to the Mermaid CLI (`mmdc -c mermaid.config.json`) or to the host's `mermaid.initialize`. Where the diagram cannot carry a separate file, as in a GitHub or GitLab fence, copy the same JSON into one `%%{init}%%` directive on the first line. It uses the `base` theme, sets the shared ink, connector colour and font, and overrides any host theme, including a host's dark theme:

```text
%%{init: {"theme": "base", "fontFamily": "Arial, Helvetica, sans-serif", "themeVariables": {"background": "#FFFFFF", "primaryColor": "#E8F1FB", "primaryTextColor": "#183C43", "primaryBorderColor": "#183C43", "textColor": "#183C43", "lineColor": "#00662C", "fontFamily": "Arial, Helvetica, sans-serif", "fontSize": "16px"}, "flowchart": {"curve": "linear", "htmlLabels": true}}}%%
```

- Write [style.md](style.md#visual-language) colours as CSS hex (`#183C43`, not `0x183C43`).
- Set `fontFamily` both at the top level and in `themeVariables`: with HTML labels, Mermaid 11.6.0 ignores the `themeVariables` value alone and falls back to a serif font.
- Declare one `classDef` per role, copied from the brand's [roles.mmd](../assets/brands/ornl/roles.mmd). The fill is the role's block fill, the stroke is its badge fill, and the text is body ink. The ORNL classes are:

```text
classDef user fill:#E8F1FB,stroke:#205795,stroke-width:2px,color:#183C43
classDef automated fill:#E7F3E9,stroke:#00662C,stroke-width:2px,color:#183C43
classDef developer fill:#F3F0FF,stroke:#62408A,stroke-width:2px,color:#183C43
classDef reviewer fill:#FFF4D6,stroke:#805A0B,stroke-width:2px,color:#183C43
```

- Mermaid cannot draw separate role badges, so the role name leads each label in bold, then the bold action title, then one or two supporting lines: `S("<b>USER</b><br/><b>Submit highlight</b><br/>New highlight"):::user`. Use rounded nodes `("...")` for process blocks.
- Write NEW as bold text before the role (`<b>NEW</b> · <b>USER</b>`); Mermaid has no yellow-oval decoration.
- Use HTML labels (`<b>`, `<br/>`), which `securityLevel: "strict"` keeps. Avoid Markdown-string labels for bold text: Mermaid 11.6.0 measures them before applying bold and clips the line ends.
- Solid process links: `-->` with `linkStyle <indexes> stroke:#00662C,stroke-width:2px`. Secondary links: `-.->` with `linkStyle <indexes> stroke:#506A70,stroke-width:2px,stroke-dasharray:6 4`. Indexes count links in source order from 0; re-count them after adding or removing a link. List every link by index rather than using `linkStyle default`: in Mermaid 11.6.0 a default style colours every arrowhead, including the dashed ones.
- In sequence and state diagrams, use the same `%%{init}%%` block. Name participants by their real actor and keep the caption rules from `style.md`.

## Structure

- Pick the direction that keeps the main path readable: `flowchart LR` for short sequences, `TB` for long ones. Mermaid chooses the placement; do not fight it with invisible nodes or long chains of `~~~` spacers.
- Subgraph `direction` is ignored once a node inside links outside the subgraph. Do not rely on subgraphs to force rows.
- Keep labels short; long lines wrap at Mermaid's label width and make blocks uneven.

## Render

- **Mermaid CLI (`mmdc`)** renders `.mmd` to SVG or PNG through a headless browser. Use it for standalone files and for PNG output.
- **`mdbook-mermaid`** renders `mermaid` fences in this repository's book with the vendored Mermaid 11.6.0. Its page script picks Mermaid's `default` or `dark` theme from the book theme; the diagram's `%%{init}%%` block overrides that choice.
- **GitHub and GitLab Markdown** render `mermaid` fences with their own Mermaid version and security settings. Check the rendered page; a directive or feature the platform's version lacks fails there and not locally.

Mermaid SVG draws HTML labels inside `foreignObject`. Browsers show them, but many SVG rasterizers and PDF converters drop that text. When a PDF or slide needs an image, render PNG through a browser (`mmdc -o diagram.png`) instead of converting the SVG.

Then distribute as [style.md](style.md#render-and-distribute) describes.

## Mermaid acceptance

In addition to the [shared checks](style.md#visual-acceptance), verify:

- The `%%{init}%%` block is on the first line and the render uses the shared ink, palette, and sans-serif font, also under a host's dark theme.
- Every node has a role class and its label starts with the role name; no label line is clipped.
- Dashed links are the ones the caption explains, and `linkStyle` indexes still point at them.
- The render was checked in each target renderer (local, GitHub, GitLab, book), not only one.

## Parity gaps

Compared with Pikchr, Mermaid cannot place blocks in chosen rows, draw a role badge separate from the block, or draw the NEW oval; the role colour appears only as the block border. Prefer Pikchr when these matter to the reader.
