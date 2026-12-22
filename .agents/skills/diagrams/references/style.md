# Presentation standard

These rules apply to every diagram, whichever technology draws it. Each technology reference maps them to its own syntax; [pikchr.md](pikchr.md) does so for Pikchr.

## Describe the process before drawing

Identify each action, its actor, inputs/outputs, optional branches, and automated work. Use specific verbs in boxes. Do not infer that an action is automated merely because software is involved. Split mixed responsibilities into separate steps: for example, automatic collection and a human downloading the collected file.

Name the real actor for each step. Adapt role names to the actual actors of the requested process rather than forcing another workflow's roles onto the diagram. The ACORN role assignments are a [worked example](examples.md#acorn-workflow-roles), not a default.

Preserve important distinctions from the underlying workflow: saved is not approved; a correction may retain the original; optional promotion is not required reporting; automatic notices and manually triggered milestones are different. Include only distinctions relevant to the requested process.

## Visual language

Use a white background, dark ink, rounded pastel blocks, and flat rectangular role labels. Role text must accompany color so responsibility remains readable without color perception.

### Brand configuration

Colours and fonts are branding, kept apart from the rules in this standard. Each brand is a standalone configuration folder under `assets/brands/`; the current brand is ORNL, in `assets/brands/ornl/`:

- [style.pikchr](../assets/brands/ornl/style.pikchr): the header every Pikchr source starts with, naming the palette as variables.
- [mermaid.config.json](../assets/brands/ornl/mermaid.config.json): the Mermaid theme, passed to the renderer or copied into the `%%{init}%%` block.
- [roles.mmd](../assets/brands/ornl/roles.mmd): the Mermaid role classes and connector styles.

Draw with the active brand's variables and classes, never with colour values typed into a diagram. To rebrand, copy `brands/ornl/` to `brands/<brand>/`, change only its values, keep each role's text readable against its fill and badge, and regenerate the diagrams from their sources. The ORNL values are:

| Meaning | Block fill | Badge fill |
| --- | --- | --- |
| User / contributor | `0xE8F1FB` | `0x205795` |
| Automated service | `0xE7F3E9` | `0x00662C` |
| Developer | `0xF3F0FF` | `0x62408A` |
| Developer / reviewer | `0xFFF4D6` | `0x805A0B` |

- Body ink: `0x183C43`. Badge text: `0xFFFFFF`.
- Solid process arrows: `0x00662C`; secondary dashed connectors: `0x506A70`.
- Use Arial/Helvetica/sans-serif in the rendered output.
- Use a bold action title and one or two concise supporting lines. Avoid paragraphs, long paths, IDs, and implementation detail in blocks.
- Keep text within a block visually separate from its role label. Do not shrink the whole diagram until labels become unreadable in its destination. The minimum size is the one at which the smallest text (role labels, supporting lines) is still readable at the destination's display size; widen the destination slot, split the diagram, or shorten wording instead of going below it.

## Connector meaning

- Use solid arrows for the main process or data path. Use dashed arrows for secondary/manual notification paths only when a caption explains that meaning. Do not imply a dependency or notification trigger that the workflow does not have.
- For notifications, show both the trigger and destination/channel where known. Keep automatic confirmations separate from owner-triggered milestones.
- Avoid crossings, connectors through text, and long ambiguous lines; every connector must have a clear direction.

## Caption and alt text

- Give every delivered diagram a caption that says how to read it: what flows in which direction, and what dashed connectors, NEW callouts, or other conventions used in it mean.
- Give every embedded image alt text that states the process in reading order with each step's actor and the branches that matter. Alt text never depends on color.

## Dark themes

Draw on the white background; do not author a separate dark palette. A destination with a dark theme either shows the white-background image as is or inverts the whole image (the ACORN workspace inverts rendered Pikchr). When the destination has both themes, check legibility and role text in each.

## Render and distribute

Prefer SVG for scalable documentation and slide use. Generate a high-resolution PNG when the target PDF pipeline requires it, keeping the white background and correct aspect ratio. Discover renderer/runtime locations instead of embedding machine-specific paths. A renderer failure or an error page is not a successful diagram; verify the generated SVG and its visible content.

When editing a diagram already embedded in multiple guides, locate its shared source and consumers, rebuild each requested copy, and retain consistent role meanings and labels. Select imported PDF pages by a stable title/bookmark where practical rather than a fragile page number. Do not modify screenshots, historical payloads, or acceptance records merely to match the new diagram.

Use the PDF skill for PDF authoring and final page checks when available. Keep this skill focused on the diagram; branding on page headers and footers should follow the surrounding document.

## Visual acceptance

Render and inspect the final diagram at its actual destination size, including every changed PDF or slide instance. Verify:

- Every action has the correct actor (for ACORN workflows, apply the [example's](examples.md#acorn-workflow-roles) acceptance rule as well).
- Role labels are explicit and colors agree across copies.
- Titles, supporting text, and role labels are legible with no collisions or clipping.
- Arrowheads are visible, routes have clear direction, and no connector crosses text.
- Required/optional branches, automated/human steps, and notice triggers match the source process.
- Exported images preserve aspect ratio, use a readable font, and do not contain stale diagrams or renderer error text.
- The caption and alt text are present and match the drawn diagram.

Also run the technology reference's own acceptance checks. Fix visual defects and re-render before delivery. Report which formats and embedded copies were updated; do not claim the diagram validates the operational system itself.
