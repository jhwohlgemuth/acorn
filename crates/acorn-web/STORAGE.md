# Browser storage

What the ACORN browser workspace keeps on the reader's device, how each value is shaped, and what removes it. Update this file when you add, rename or remove a stored value.

Browsers keep storage per site address, not per path. Two copies of ACORN on one address, such as `/` and `/acorn`, therefore share everything here.

## Where data goes

| Storage | Lasts | Holds |
| --- | --- | --- |
| Local storage | Until it is cleared | Choices, bookmarks, history, Oakley's notes and view positions |
| IndexedDB | Until it is cleared, or the browser needs space | Workspace files, opened folders and presentations |
| Session storage | Until the tab closes | Repository tokens, and the state handed to a new editor window |

Files, tool input and repository tokens do not belong in local storage. The one exception is the workspace fallback below, for browsers without IndexedDB.

## Names

Local and session storage keys are `acorn.v1.<namespace>.<name>`. The version comes first, so all keys of one version sort together. The namespace says what kind of value it is, which decides what removes it, and the name says what part of the app it belongs to.

| Namespace | Holds | Removed by |
| --- | --- | --- |
| `appearance` | How the app looks | Clear saved settings |
| `bookmarks` | Bookmarks, by page | Clear bookmarks, Delete all data |
| `credentials` | Repository tokens, in session storage only | Closing the tab, Delete all data |
| `handoff` | State passed to a new window, in session storage only | The window that reads it |
| `history` | Recent inputs | Delete all data |
| `layout` | How pages are arranged, and which tab each one shows | Clear saved settings |
| `message` | Nothing: these name messages between open windows | Never stored |
| `notes` | What Oakley noted for later chats | Delete notes, Delete all data |
| `settings` | Choices made in a Settings section | Clear saved settings |
| `state` | Values that are only on or off, or a set of them. Each is named for the state that is not the default, so a missing value means the default: `closed` for something that starts open, `open` for something that starts closed | Clear saved settings |
| `view` | Where someone left a graph or the globe | Clear saved settings |
| `workspace` | Loaded files, and the notice that they changed | Delete all data |

Three values differ from their namespace, as the tables below show: Delete all data also removes graph views and saved searches, because both can name the reader's files, and nothing removes the debug log choice.

One `state` key cannot be named for the state that differs from the default: Oakley starts hidden in a browser and shown in the desktop app, so no name fits both.

`appearance`, `layout`, `settings` and `state` hold choices rather than anything from the reader's files, so those four can be exported; see [Settings file](#settings-file).

IndexedDB databases have their own version number and cannot be renamed without copying their contents, so their names do not follow this pattern.

## Local storage

"Clear saved settings" is under Settings → Appearance. "Delete all data" and "Clear bookmarks" are under Settings → Browser storage.

### Choices

| Key | Value | Read limit | Removed by |
| --- | --- | --- | --- |
| `acorn.v1.appearance.grid-accent` | `clu`, `neon`, `quorra`, `rinzler` or `tron` | Listed values only | Clear saved settings |
| `acorn.v1.appearance.oakley` | `theme`, `smooth` or `retro` | Listed values only | Clear saved settings |
| `acorn.v1.appearance.oakley-dock` | `bottom`, `right` or `top`: the screen edge that holds Oakley | Listed values only | Clear saved settings |
| `acorn.v1.appearance.syntax-theme` | Name of a code color theme, or `auto` | Listed values only | Clear saved settings |
| `acorn.v1.appearance.theme` | `dark`, `grid`, `light`, `retro`, `system` or `uswds` | Listed values only | Clear saved settings |
| `acorn.v1.layout.dashboard` | `{ "schema": 2, "pages": { "portfolio": { "tiles": [ … ] } } }`; each tile has `id` and `size`, and `form`, `cell` or `hidden` when they differ from the defaults | 4,096 characters | Clear saved settings |
| `acorn.v1.layout.tabs` | `{ "<page>": "<tab>" }` for `bots`, `code`, `desktop`, `planning` and `review` | 2,048 bytes | Clear saved settings |
| `acorn.v1.settings.loader` | `{ "skippedFolders": "name, name" }`: at most 32 names of up to 128 bytes | 16 KiB | Clear saved settings |
| `acorn.v1.settings.pages` | Each page's Settings section; see [below](#page-settings) | 64 KiB | Clear saved settings; Delete all data removes only the searches in it |
| `acorn.v1.settings.portfolio` | Portfolio's `sort`, `descending`, `layout`, `tagSort`, `tagDescending`, `tagMatchAll` and `dashboardSource`, all as text | 2,048 bytes | Clear saved settings |
| `acorn.v1.state.debug-log.open` | `true` or `false`: whether the debug log panel shows | None | Nothing; turn it off in Settings |
| `acorn.v1.state.oakley.hidden` | `true` or `false`; when absent, hidden in a browser and shown in the desktop app | None | Clear saved settings |
| `acorn.v1.state.oakley.notices` | `true` or `false`: whether Oakley sends system notifications; when absent, off in a browser and on in the desktop app. A browser that does not allow them leaves them off | None | Clear saved settings |
| `acorn.v1.state.saved-note.hidden` | `true` or `false` | None | Clear saved settings |
| `acorn.v1.state.settings-sections.open` | `{ "<section id>": true }`: which sections of the Settings page are open | 2,048 characters | Clear saved settings |
| `acorn.v1.state.sidebar.closed` | `true` or `false` | None | Clear saved settings |
| `acorn.v1.state.tour.completed` | `true`, or absent | None | Clear saved settings |

### View positions

| Key | Value | Read limit | Removed by |
| --- | --- | --- | --- |
| `acorn.v1.view.graph` | `{ version, signature, key, camera, nodes }` for the last research graph | 500,000 characters | Clear saved settings, Delete all data |
| `acorn.v1.view.planning-graph` | The same for the last planning graph | 500,000 characters | Clear saved settings, Delete all data |
| `acorn.v1.view.globe` | `{ "layer": "<basemap>", "view": { mode, longitude, latitude, height, heading, pitch, roll } }` | None; the view is range-checked | Clear saved settings |

`signature` ties a graph view to the graph that it was drawn from, so another graph starts fresh. Node IDs in `key` and `nodes` contain the workspace paths of the loaded files: in hexadecimal for activities in the research graph, as plain text in the planning graph.

### Bookmarks and history

| Key | Value | Limit | Removed by |
| --- | --- | --- | --- |
| `acorn.v1.bookmarks.planning` | `[{ "plan": "<id>", "phase": "<id>" }]`, newest first; `phase` is absent for a whole plan | 200 entries, 64 KiB | Clear bookmarks, Delete all data |
| `acorn.v1.bookmarks.portfolio` | `[{ "activity": "<workspace path>" }]`, newest first | 200 entries, 64 KiB | Clear bookmarks, Delete all data |
| `acorn.v1.history.bucket` | `{ "repositories": [ … ], "refs": [ … ] }`, newest first | 20 of each, 2,048 characters an entry | Clear recent bucket inputs, Delete all data |

### Notes

| Key | Value | Limit | Removed by |
| --- | --- | --- | --- |
| `acorn.v1.notes.oakley` | `[{ "id": 1, "saved": "<YYYY-MM-DD>", "text": "<note>" }]`, oldest first | 50 notes, 2,000 characters each | The delete button of each note and Delete all notes, both under Settings → Oakley assistant; Delete all data |

Oakley writes these through its `save_note` action and gets them back in each chat that shares content. A note can quote the reader's files, so notes are not in the [settings file](#settings-file). When 50 are saved, another one is refused and no old one is dropped.

### Workspace

| Key | Value | Removed by |
| --- | --- | --- |
| `acorn.v1.workspace.changed` | Notice of the latest save: its revision, the one before it, and the paths it changed. Other windows use it to read only those files | Nothing; Delete all data replaces it with an empty notice |
| `acorn.v1.workspace.fallback` | The whole workspace as JSON, only where IndexedDB is unavailable. ACORN allows 33 MiB, but browsers usually allow about 5 MiB | Delete all data |
| `acorn.workspace.v1` | The workspace as older versions saved it, moved to IndexedDB on the next visit | The move, Delete all data |

## Page settings

`acorn.v1.settings.pages` is one JSON object with an entry for each Settings section that differs from its defaults:

```json
{
  "graph.diagram": {
    "open": true,
    "values": {
      "query": "bamboo",
      "searchOptions": { "caseSensitive": false, "regex": false, "wholeWord": true }
    }
  },
  "tool.review": { "values": { "fuzzy": "relaxed" } }
}
```

| Field | Meaning |
| --- | --- |
| Section ID | `PageSection::id`: the page, then the section. Renaming one forgets what people saved under it |
| `open` | Whether the section is open; absent when that is how it starts |
| `values` | Choices by name; absent when every choice is at its default |

| Section IDs | Values |
| --- | --- |
| `portfolio.dashboard` | `tileControls` |
| `desktop.export` | `schema`, `standard`, `format`, `scope`, `target`, `since`, `through`, `fullTimestamp`, `aspectLabels`, `aspectScores` |
| `graph.diagram` | `query`, `searchOptions`, `entity`, `relationship`, `sort`, `neighborhood`, `focusRadius` |
| `graph.entities` | `query`, `searchOptions`, `entity`, `descending` |
| `graph.relationships` | `query`, `searchOptions`, `relationship`, `sort`, `descending` |
| `planning.graph` | `relationship`, `status`, `neighborhood`, `focusRadius` |
| `planning.overview` | `query`, `searchOptions`, `kind`, `status`, `impact`, `faded`, `grouped` |
| `planning.phases` | `query`, `searchOptions`, `attention`, `status`, `impact`, `faded` |
| `planning.search` | `query`, `searchOptions`, `filters` |
| `planning.phase-tags`, `planning.plan-tags` | `query`, `searchOptions`, `show`, `sort`, `descending`, `matchAll` |
| `portfolio.tags` | `query`, `searchOptions`, `show`; the tag order is in `acorn.v1.settings.portfolio` |
| `results.<tool>` | `sort` and `descending`, with `hidden`, `query` and `searchOptions` where the result has those controls |
| `tool.review`, `tool.<tool>` | Fields of `Request`, without `input`, `after`, `contact` and `localIdentifier` |

`<tool>` is `Tool::slug`, such as `crosswalk`. FAIR, readability and metadata standards share `tool.review`.

How it is read and written:

- **Saving** reads the stored object, changes one value and writes it back, so windows do not undo each other's choices in other settings. When two windows change the same setting, the later one wins.
- **Defaults** are never written. When nothing differs, the key is removed.
- **Limits:** a value over 4 KiB is left out, and an object over 64 KiB is not written.
- **Reading** falls back to the default for a value that is missing or has the wrong type. Unknown sections and values are kept. If any section has the wrong shape, the whole object counts as empty.
- **Links:** the Graph page's `entity` and `relationship` are saved only when someone picks them, not when a link sets them.
- **Delete all data** removes the values named `query` and `filters` from every section, because searches can come from the reader's files. Other choices stay.
- **When storage fails,** the page still works, but choices are not kept.

The code is in `src/page_settings/mod.rs`, and the [browser spec](README.md#browser-specs) `page-settings` checks each section in a browser.

## Settings file

**Export settings** and **Import settings**, under Settings → Appearance, carry choices to another browser or session in one JSON file. Each value sits under its namespace, with the rest of its key as its name:

```json
{
  "format": "acorn.settings",
  "version": 1,
  "appearance": { "theme": "dark" },
  "settings": { "loader": { "skippedFolders": "dist, target" } },
  "state": { "sidebar.closed": true }
}
```

- **In the file:** every key under [Choices](#choices) that has a saved value, except the debug log choice.
- **Not in the file:** loaded files, bookmarks, Oakley's notes, recent inputs, graph and globe views, repository tokens, and the searches in page settings.
- **Import replaces** all of those choices, so one that the file leaves out goes back to its default. The page uses them after a reload.
- **Checks:** a file over 256 KiB, another kind of file, one from a newer version, or one known value that ACORN cannot use changes nothing. Names that this version does not know are left out and counted.

The code is in `src/settings_file/mod.rs`, and the rules are those under [Checks](#checks).

The WebMCP tool `acorn_validate_workspace_settings` checks the text of such a file with the same rules and imports nothing. It gives an error for each value that ACORN cannot use and a warning for each one that this version does not know.

## Checks

`acorn_schema::browser_storage` lists every local storage key in this file with the values that it may hold. Import, export, the startup check and `acorn_validate_workspace_settings` all use that list. `acorn export --schema --browser-storage` prints it as a JSON schema, without the length limits, and so does the WebMCP tool `acorn_export_schema`.

When ACORN starts, it checks local storage and adds a line to the debug log for each value that it cannot use, such as `saved value acorn.v1.view.graph is not JSON`. A line names the key and the reason, never the value, because that can be private. Nothing is changed or removed: whatever reads the value uses its default. Turn the log on under Settings → Debugging.

| Reason | Means |
| --- | --- |
| is not JSON | The text is damaged |
| is longer than ACORN reads | The value is over its limit above |
| is not one that this version reads | The value has another form, or is not one of the listed choices |
| is not a value that this version uses | The key starts with `acorn.` but is not listed here |

The two `workspace` values are not part of this check. The workspace checks its own copy when it opens it, and the change notice has no fixed form.

## IndexedDB

| Database | Stores | Removed by |
| --- | --- | --- |
| `acorn.workspace`, version 3 | `state`, `files`, `manifests` and `blobs`; see [Workspace scale](README.md#workspace-scale) | Delete all data |
| `acorn.local-sources`, version 1 | `sources`: the name and load mode of each opened folder, with a read-only folder handle where the browser supports one, for **Refresh** | Opening other files or folders, removing the source, Delete all data |
| `acorn.presentations.v1`, version 1 | `decks`: the latest four presentations | Delete all data |

## Session storage

| Key | Value | Removed by |
| --- | --- | --- |
| `acorn.v1.credentials.repository` | `{ "schema": 2, "credentials": [{ kind, host, token }] }`, on secure pages only | Closing the tab, removing tokens in Settings, Delete all data |
| `acorn.v1.handoff.editor` | Tool state for a new editor window | The new window, once it has read it |

Two older keys, `acorn.workspace-consent.v1` in local storage and `acorn.repository-credential.v1` in session storage, are only ever removed.

## Messages between windows

These names store nothing. Open windows use them to tell each other what changed.

| Name | Says |
| --- | --- |
| `acorn.v1.message.drafts` | The unsaved Review text of a file changed, also by Oakley |
| `acorn.v1.message.review` | Which review tool a window shows |
| `acorn.v1.message.theme` | The theme or code colors changed |
| `acorn.v1.message.tool.<tool>` | A tool's input or result changed |
| `acorn.v1.message.workspace` | The loaded files changed |

## Earlier names

Before the names above, each key had its version at the end or no version. A script in `index.html` moves what was saved under those names before anything reads it, and keeps the newer value when both exist.

| Earlier name | Name now |
| --- | --- |
| `acorn-debug-log` | `acorn.v1.state.debug-log.open` |
| `acorn-oakley-avatar` | `acorn.v1.appearance.oakley` |
| `acorn-oakley-hidden` | `acorn.v1.state.oakley.hidden` |
| `acorn-saved-note-hidden` | `acorn.v1.state.saved-note.hidden` |
| `acorn-sidebar-collapsed` | `acorn.v1.state.sidebar.closed` |
| `acorn.bucket-history.v1` | `acorn.v1.history.bucket` |
| `acorn.dashboard.layout.v1` | `acorn.v1.layout.dashboard` |
| `acorn.geospatial.v1` | `acorn.v1.view.globe` |
| `acorn.graph.view.v1` | `acorn.v1.view.graph` |
| `acorn.grid.accent.v1` | `acorn.v1.appearance.grid-accent` |
| `acorn.loader.v1` | `acorn.v1.settings.loader` |
| `acorn.planning.bookmarks.v1` | `acorn.v1.bookmarks.planning` |
| `acorn.planning.network.view.v1` | `acorn.v1.view.planning-graph` |
| `acorn.portfolio.bookmarks.v1` | `acorn.v1.bookmarks.portfolio` |
| `acorn.portfolio.v1` | `acorn.v1.settings.portfolio` |
| `acorn.repository-credentials.v2` | `acorn.v1.credentials.repository` |
| `acorn.settings.sections.v1` | `acorn.v1.state.settings-sections.open` |
| `acorn.syntax.theme.v1` | `acorn.v1.appearance.syntax-theme` |
| `acorn.tabs.v1` | `acorn.v1.layout.tabs` |
| `acorn.theme.v1` | `acorn.v1.appearance.theme` |
| `acorn.tour.completed.v1` | `acorn.v1.state.tour.completed` |
| `acorn.workspace.fallback.v1` | `acorn.v1.workspace.fallback` |

`acorn.workspace.changed.v1` is removed instead of moved, because it only matters to windows that are open at the time.

## Adding a value

1. For a choice in a page's Settings section, use `PageSection` in `src/page_settings/mod.rs`. Saving, Reset and clearing then need no other code.
2. For anything else, pick a namespace under [Names](#names). Add one only when what removes the value fits none of them.
3. Limit its size, and use a default when it cannot be read.
4. Add it to `assets/scripts/clear-appearance.js` if it is a choice, or to `assets/scripts/clear-app-data.js` if it comes from the reader's files.
5. When older data can no longer be read as it is, use the next version in the key, or raise a version inside the value.
6. Add its key to `crates/acorn-schema/src/util/constants/workspace/keys.rs`, called after its namespace and name, such as `VIEW_GRAPH`. Rust code uses that constant; scripts write the key out. If it is in local storage, also add it to `STORED_VALUES` in `crates/acorn-schema/src/browser_storage/mod.rs` with the values that it may hold. A settings file then carries it if it is a choice. A test compares that list with the tables here, in the same order.
7. List it here. `scripts/storage-keys.test.mjs` fails when a key in the code is missing from this file, and the browser spec `page-settings` checks the **Removed by** column in a browser.
