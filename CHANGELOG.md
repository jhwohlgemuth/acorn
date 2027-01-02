# CHANGELOG 🌱
> Wisdom is knowledge of things that don't change, intelligence is the knowledge of things that do

## Unreleased

### Breaking changes

Research activity records use fewer `meta` fields. The old names are no longer read, so edit existing records as shown.

| Old field | Replacement |
| --- | --- |
| `spatialCoverage` | `spatial` |
| `relatedResources` | `related` |
| `subjects` | `keywords`, which takes text and detailed terms in one list |
| `access` | An entry in `rights`: `"open"`, or an object with `access` and, for an embargo, `embargoExpiry` |
| `additionalType` | `type` on an entry in `organizations` |
| `resources` | `infrastructure`, as a list of hardware or as its `requires` part |
| A list of environments in `infrastructure` next to hardware | The `environments` part of `infrastructure` |
| Several values in `raid` | One value; RAiDs of other activities go in `related` |
| `doi`, `handle`, `swhid` | `pid` for identifiers of the activity itself, `related` for papers and other works it names, and `outputs` for what it produced |
| `books`, `patents`, `publications` | `related`, or `outputs` when the activity produced the work |
| `ror` | The `identifiers` of an entry in `organizations` |

- An embargoed record needs an `embargoExpiry` date, and `rights` holds at most one access condition.
- A single word in `rights` is read as a license ID and text with spaces as a statement. Write a license choice such as `MIT OR Apache-2.0` as `{"rightsIdentifier": "MIT OR Apache-2.0"}`.
- A blank keyword is an error.
- `pid` takes text that ACORN recognizes as an identifier, or an object with `value` and `scheme`.
- Enrichment looks up, and presentations and reports cite, the DOIs and arXiv IDs in `pid` and `related`. They skip entries in `related` with the relation `Cites` or `References`.
- Records drafted by `acorn gather` list arXiv IDs in `related`.
- Check results name hardware by its new path, such as `meta.infrastructure.requires[0]`.
- `length` rules in `acorn-schema`'s `#[derive(Validate)]` count the characters of a text, not its bytes. A title, subtitle or logbook entry with accented or non-Latin letters can now use its whole limit. To keep a limit in bytes, add `unit = "bytes"`. A type of your own needs the `Length` trait.
- Records and revisions already stored in the local database are not converted. ACORN cannot read those that still use the old names.
- `LocationDetailsField::country_subdivision_code` and `country_subdivision_name` in `acorn_lib::io::api::ror` are now `Option<String>`. ROR searches that return a place without a region, such as Singapore or Monaco, no longer fail.

### Features

- Oakley can work in the browser workspace and ACORN Desktop for you. It opens pages, finds connections, runs every workspace tool, edits files, assesses a project with ASPECT, draws diagrams and uses the skills and prompt templates that ship with ACORN. Its edits are unsaved changes that you save or discard without losing your own, and it asks before it deletes, renames or discards anything.
- Oakley knows what is open and what the research graph and plans connect to it. On pages about the whole portfolio it gets all of the loaded data. Sharing is on by default and covers every loaded file, once you allow messages; it used to cover the selected file only.
- Oakley sits in a dock at the right, bottom or top edge of the window, and the chat slides out from there and stays open as you move between pages. Both float over the page without changing its layout, and at the right edge they move beside the details panel. **Ctrl+Enter** sends a message, the chat follows new replies, and replies show highlighted code and diagrams. Oakley's notes for later chats stay in this browser, and Settings lists them.
- A button in Oakley's chat opens the chat in its own browser tab, or its own window in ACORN Desktop. The conversation goes along, and what Oakley does still happens in the ACORN workspace.
- **Check this answer** in Oakley's chat has Oakley compare its last answer with what it read for it, and quote what those files contradict or do not support. Small local models such as `llama3.1:8b` may not check at all; the chat then says so.
- Oakley looks around while its chat is open: at the message box while you write, at new replies and at what you point at, and now and then at another part of the chat. It leans curiously toward a starter question that you point at.
- Oakley reacts to what happens: it stretches when it wakes, hops when its chat opens, nods when you send a message, blinks twice when it is done answering, wiggles when everything you validate is valid and winks when the chat closes. When you leave it alone, it sometimes falls asleep and sometimes looks bored.
- Oakley's chat shows its connection below the message box: whether it is ready or what is missing, what answers, where that runs and how many loaded files it can share.
- Oakley's setup steps show commands and settings as highlighted code blocks, each with a copy button in its corner, and choose the program, installation and shell with small toggles. Shell code everywhere also highlights the name of each command, such as `acorn`.
- System notifications from Oakley, with its own picture, when an answer is ready, when it needs your OK or when it could not finish while ACORN is in the background or Oakley is hidden. Selecting one opens the chat. **Settings → Oakley assistant → System notifications** turns them on in a browser, and they start on in ACORN Desktop.
- `acorn check` warns about deprecated and unknown SPDX license IDs. If the license list is not downloaded or cannot be read, it says that they were not checked.
- `acorn check` warns about unknown hardware names and properties.
- `raid` can hold the owner and agency of a RAiD, so a record exports to RAiD without extra options. An imported RAiD keeps them.
- RAiD exports turn keywords into ANZSRC subjects and include the embargo date. They warn about keywords that RAiD does not list.
- Errors in RADS lists name the position of each bad entry.
- DataCite and RAiD exports and the research graph recognize identifiers written as plain text, and a ROR written without a `scheme`.
- The browser workspace's Convert page changes the file format of any JSON, JSONC, YAML, TOML or ZON data when **ANY** is chosen as the standard, or when Auto finds no conversion for a standard. It also writes research activity data as TOML.
- The browser workspace has a **WebMCP** page. It says whether your browser supports WebMCP, lists every tool that an agent can run with its input, and links each tool to the page where you can do the same yourself.
- The browser workspace loads and saves `.jsonc`, `.toml` and `.zonf` files.
- Workspaces that contain images are saved in WebKit private windows. One image used to stop every file from being saved, so all of them were gone after a reload.
- Content added to the browser workspace without a folder of its own, such as an opened file or a Convert result, goes into a folder named for the current date (`YYYY-MM-DD`).
- Files and folders opened on Home keep loading when you go to another page before they are read. If you change the workspace in the meantime, they are not loaded and a message says so.
- The browser workspace's Portfolio lists only projects with an index file, such as `index.json` or `index.yaml`. Other valid activities, such as records among a plan's assets, stay in the file tree. When no loaded file is a project, Portfolio shows its empty screen.
- Files kept in the browser workspace can be renamed and deleted one at a time, from the file tree or the details drawer, on touch screens too. Renaming changes only the name; the file type stays the same.
- Every asset of a plan in the browser workspace has a download button beside its full-screen button, which is now the only control that opens it full screen. Text and code assets, and the source of Pikchr and Mermaid diagrams, are highlighted code blocks with a copy button.
- YAML front matter in Markdown is highlighted as YAML in the browser workspace, both in code blocks at any length and in the editor.
- **Copy result** is gone from the browser workspace's results, since each code block has its own copy button. **Download result** is at the right.
- An identifier opened from its **Inspect** button in the browser workspace is detected automatically. It used to be checked as the type last chosen on the Inspect page, so a valid ROR could be reported as an invalid DOI.
- RAiD imports leave out identifiers, subject links and embargo dates that they cannot read, and warn about each one.
- `acorn gather` adds typed dates, people, organizations and awards from DOE CODE and RAiD records to research activity candidates. Stored values are kept, and values that differ are recorded in provenance. New drafts name funders in `meta.funders` instead of the older `meta.sponsors`.
- `acorn format --enrich` adds the release date, people and awards of the matching DOE CODE record. Your values are kept, and values that differ are reported. A DOE CODE record with a different DOI is no longer used.
- `acorn format --enrich` shows what it added, what conflicts, which lookups failed and which text fields are still empty. `--report` writes the same result to a JSON file.
- `acorn format --enrich --inference` asks a model of your choice for text for empty fields, using one `--evidence` document. `--inference acp` asks Claude, Codex, GitHub Copilot or OpenCode on your computer, without tools. Proposals are only shown, unless you accept them with `--interactive`.
- `acorn gather --enrich` also matches controlled vocabularies, shows the same result as `format`, and accepts `--report`, `--inference` and `--evidence`. It never saves a proposal.
- **Enrich metadata** in ACORN Desktop lists what was added, conflicts, failed lookups and empty fields. One failed lookup no longer discards the rest. You can also ask a model for text for empty fields, using a document from the workspace, and accept each proposal yourself.
- Your own web pages and programs can use `acorn serve assistant`. `--profile general` offers chat and data that passes your JSON Schema, and `--profile research` offers answers, summaries, gaps, claims and metadata suggestions with quotes that ACORN looked up in the documents you sent. ACORN also checks identifiers, dates and keywords, and compares Big-O expressions, without a network. A `research` model can use ACORN's tools to find identifiers, validate, convert and assess metadata, and compare or score texts, and each reply lists the tools it used. With `lookups` in a profile's settings, it can also find DOIs, ORCIDs and RORs in public registries. The `assistant.profiles` setting adds instructions and limits of your own. [Use the assistant in your own app](docs/src/packages/acorn-assistant.md) has the guide, with a small browser client to copy. No profile is on by default.
- GitHub Copilot CLI works wherever Claude, Codex and OpenCode do: `acorn infer`, `acorn ask` and `acorn check --suggest-fixes` with `--agent copilot`, `acorn serve assistant --agent copilot`, the assistant that acornd runs, agent bindings for MCP tools, and Oakley, suggested fixes and saved credentials in ACORN Desktop. `acorn doctor` checks whether it is installed.
- `acorn infer run` and `acorn check --suggest-fixes` have `--no-tools`, which runs an agent without its own tools in an empty temporary folder. ACORN Desktop now always runs agents this way for Oakley and suggested fixes. It needs version 2.17.0 of the Codex adapter or OpenCode 2.2.6, or later.
- Text that contains `{{`, `{%` or `{#` can be sent to a model. `acorn infer` and suggested fixes used to refuse it as an unfinished template.
- ACORN Desktop on Windows can use GitHub Copilot when you are signed in only through the GitHub CLI.
- `--timeout` works above 30 seconds with Ollama and OpenAI-compatible endpoints in `acorn infer`, `acorn gather` and `acorn format`. Longer requests used to stop at 30 seconds.
- `acorn export --schema --browser-storage` prints the JSON or YAML schema of what the browser workspace keeps in local storage.
- The `acorn-wasm` package has `exportSchema`, and the WebMCP tools include `acorn_export_schema`. Both return the JSON Schema of a metadata standard or of the browser storage, as JSON or YAML.
- `acorn format --interactive` accepts a choice for a record that still has other invalid or missing fields.
- `#[derive(Validate)]` in `acorn-schema` has `angle` and `unique` rules. `range` also takes `exclusive_min`, `exclusive_max` or a named Rust range, never accepts NaN and says what the limits are. `length` can count bytes of text or of JSON. The `Validate` page on docs.rs lists every built-in validator.
- The `CITATION.cff` that GitLab work-item intake generates keeps ORCIDs, full names, organization authors, the release date and valid licenses from the source `CITATION.cff`.
- `acorn intake run --index` can promote dates, rights and funding from labelled items in logbook entries. The preview explains each value that contradicts the record, and those entries stay unarchived.
- RAiD imports leave out start dates that are only a year or month, and warn about each one. They used to write an invalid date.

## [0.7.1](https://code.ornl.gov/research-enablement/acorn/compare/v0.7.0..v0.7.1) - 2026-11-26

