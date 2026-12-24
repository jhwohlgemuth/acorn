# 🎞️ Presentations
<blockquote class="blockquote-tag acorn-nutshell">
<p class="blockquote-tag-title acorn-nutshell-title">In a nutshell</p>
<p>Turn projects, a plan or an Epic into one HTML file that presents in any browser, without a network.</p>
</blockquote>

ACORN makes [RevealJS](https://revealjs.com) presentations from content you already maintain. The slides come from the source, so a presentation is refreshed by creating it again rather than by editing it.

## Create one

In the browser workspace, choose **Create presentation** in one of these places:

| Place | Presentation |
| --- | --- |
| Portfolio, **Batch Actions** | The validated projects you select, in the order you set |
| A project's details | That project |
| A plan's or Epic's details | That plan, or the Epic with its child plans |

The dialog lists the slides, what a slide template leaves out and any diagram files it will add before you download anything. Only validated projects can be presented.

From the command line:

```sh
acorn export /path/to/index.json --format revealjs
acorn export /path/to/project/ --format revealjs --combine
acorn export .wiki/features/my-plan.md --format revealjs --theme acorn-light
```

See [Export](../cli-reference/commands/export.md#revealjs-presentations) for every option.

## Slide templates

| Template | Source | Shows |
| --- | --- | --- |
| `project-brief` | One project | About ten slides, from the project's mission to its contact |
| `research-highlight` | One or several projects | One dense slide for each project in the arrangement of the PowerPoint highlight template: achievement, impact and approach beside an image and credits |
| `project-highlights` | One or several projects | One summary slide for each project, with its mission and impact |
| `portfolio-review` | Several projects | Contents, a section for each project and closing contacts |
| `plan-review` | Plan | Outcome, remaining phases, blockers and next step |
| `epic-overview` | Epic | Shared outcome, child plan status and blocked work |

Long content continues on another slide instead of shrinking. The themes are `acorn-dark`, `acorn-light`, `ornl` and `uswds`. The `ornl` theme uses the ORNL brand colors and puts the ORNL and U.S. Department of Energy logos in a green band at the foot of every slide.

You can also use your own slide template: choose **Use your own slide template** in the dialog, or pass a path ending in `.json` to `--template`. It is a JSON file of up to 64 KiB that names the layouts and content of each slide. It cannot add styles, scripts or text. Start from a copy of a [built-in template](https://code.ornl.gov/research-enablement/acorn/-/tree/main/crates/acorn-export/assets/templates) and give it another `id`.

## Diagrams

`pikchr` and `mermaid` code fences in a project's text or in a plan become drawings on slides, as do `.pikchr` files a plan owns. ACORN saves each drawing with its source, and reuses it until the source changes:

| Source | Saved as |
| --- | --- |
| Project | `acorn-diagram-<name>.svg` beside the record, listed in the record's `media`. A record not named `index.json` adds its own name: `acorn-diagram-<record>--<name>.svg` |
| Plan in a folder | `_assets/diagrams/<name>.svg` in that folder |
| Plan in one file | `.wiki/_assets/diagrams/<plan path>/<name>.svg` |

HTML comments are left out of slides.

A diagram that cannot be drawn leaves a labeled placeholder, and the rest of the presentation is still created.

## Present and share

Open the file in a browser. Arrow keys move between slides, <kbd>Esc</kbd> shows an overview, <kbd>F</kbd> fills the screen and <kbd>S</kbd> opens speaker notes. To make a PDF, add `?print-pdf` to the address and print.

> [!IMPORTANT]
> Speaker notes hold details that did not fit and the path of each source. Anyone with the file can read them. Turn off **Include speaker notes**, or use `--no-notes`, before sharing outside your team.

The file holds its images and RevealJS itself, runs no other script and contacts no server. It is limited to 16 MiB.
