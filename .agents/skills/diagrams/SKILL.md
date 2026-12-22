---
name: diagrams
description: |
  USE FOR: Create process and workflow diagrams in Pikchr with role labels and NEW callouts, revise an existing diagram source, draw Mermaid sequence diagrams, add a diagram to Markdown read on GitHub or GitLab, follow the shared diagram style.
  DO NOT USE FOR: Quantitative charts and plots.
  FOR SINGLE OPERATIONS: Read style.md and the chosen technology's reference.
---

# Diagrams

Keep the editable diagram source (`.pikchr` file or Markdown fence) as the authority and regenerate derived images and embedded copies from it. Every diagram follows one presentation standard, whichever technology draws it.

## Route the task

Always read the shared standard, then the chosen technology's reference.

| Task | Read |
| --- | --- |
| Any diagram: process description, palette, roles, connectors, captions, alt text, sizes, dark theme, distribution, acceptance | [references/style.md](references/style.md) |
| Draw, revise or render Pikchr | [references/pikchr.md](references/pikchr.md) |
| Draw, revise or render Mermaid | [references/mermaid.md](references/mermaid.md) |
| Copyable Pikchr examples, mdbook render setup, ACORN role example | [references/examples.md](references/examples.md) |

## Choose a technology

- **Pikchr** for laid-out process maps where placement matters: role badges, routed arrows, NEW callouts.
- **Mermaid** where layout can be automatic or the destination renders Mermaid natively: sequence, state, class, Gantt, simple flowcharts, GitHub and GitLab Markdown. Role names lead node labels; Mermaid has no separate badges.

## Workflow

1. Describe the process: actors, steps, order, branches and what is new.
2. Choose one technology; never draw a diagram twice except as a reference example.
3. Start from the brand configuration in `assets/brands/ornl/` (ORNL, the current brand) and write the source with its variables or classes, role labels and connectors; never type colour values into a diagram.
4. Render at the destination size and inspect it against the acceptance checks.
5. Fix the source, re-render, and deliver the source, render, caption and alt text.

## Example

"Add a release diagram to the GitLab README": GitLab renders Mermaid natively, so write a `mermaid` fence that starts with the shared `%%{init}%%` block, give each node a role class and a label that starts with its role, colour solid and dashed links by index, then check the rendered page.

## Troubleshooting

- **Pikchr draws only the first statement:** the source has CRLF line endings; convert it to LF.
- **Mermaid label is clipped or serif:** use HTML labels and set `fontFamily` at the top level and in `themeVariables`.
- **Dashed arrowheads turn green:** replace `linkStyle default` with per-index styles.
- **Text vanishes in a PDF:** Mermaid draws labels in `foreignObject`; render PNG through a browser instead.
- **Strokes overwhelm the drawing:** give Pikchr `thickness` an explicit unit such as `0.012in`.
