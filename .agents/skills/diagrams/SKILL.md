---
name: diagrams
description: Create or revise editable process and workflow diagrams in Pikchr or Mermaid with one presentation standard: shared palette and ink, explicit role labels, clean routed connectors, distinct NEW callouts, captions and alt text. Use for process maps in documentation, Markdown, PDFs, or presentations; not for quantitative plots, math notation, or screenshot editing.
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

Draw each diagram in one technology, never twice except as a reference example. Before delivery, render and inspect it at its destination size against the acceptance checks, and fix and re-render any defect.
