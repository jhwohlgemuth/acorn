# Oakley's reply format

A model that answers as [Oakley](./oakley.md) returns one JSON object. This page is for people who choose or test a model, connect their own provider, or read a reply in a log.

```json
{
  "text": "The title must be text, so I am opening the project.",
  "grounding": "diagnostic",
  "references": [{ "diagnostic": 0 }],
  "actions": [{ "name": "open_file", "input": { "path": "my-project/index.json" } }]
}
```

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | string, up to 16,384 characters | The answer, in Markdown. It can be empty only when there are actions. |
| `grounding` | `"diagnostic"`, `"general"` or `"unsupported"` | `diagnostic` means that the answer is about validation findings of the selected file, `general` covers everything else Oakley can answer, and `unsupported` is a request it does not handle. |
| `references` | list of `{ "diagnostic": number }`, up to 16 | The findings that the answer is about, counted from 0. |
| `actions` | list of `{ "name", "input" }`, up to 8 | What to do in the workspace before Oakley answers. |
| `proposals` | list of `{ "summary", "diagnostic", "edits" }`, up to 4 | Changes to the selected file that you can accept or decline. `diagnostic` is optional. Each edit has the exact text `expected`, which must occur once in the file, and its `replacement`. |

ACORN checks every field. It drops references to findings that were not sent and proposals that do not apply. An action that was not offered, is malformed or is too large does not run; it shows as a failed step, and the model gets the reason so that it can try another way. A reply that is not JSON is shown as a general answer.

## Actions

Every request lists the actions that the model may use, each with a description and a JSON Schema of its input. ACORN runs them in order and sends the results back with the same question, until a reply has no actions.

| Purpose | Names |
| --- | --- |
| Read | `find_related`, `list_changes`, `list_files`, `read_file`, `read_prompt`, `read_skill`, `search_files` |
| Show | `close_details`, `open_file`, `open_page`, `open_plan`, `present`, `show_in_graph` |
| Edit files | `create_file`, `delete_file`, `discard_changes`, `edit_file`, `rename_file`, `save_file`, `write_file` |
| Check | `assess_aspect`, `validate_file` |
| Other | `delete_note`, `download_file`, `load_sample`, `save_note`, `set_appearance` |

The workspace also offers its WebMCP tools, whose names start with `acorn_`. They work on the text in their input and change nothing in the workspace.

## Replies of the assistant service

`acorn serve assistant` returns the checked reply to the browser with these differences:

- `cards` holds the findings and proposals to show, in place of `proposals`.
- `refused` lists the actions that the service did not pass on, each with its reason.
- `provenance` names the provider and the model that answered.

The [assistant contract](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-web/assistant/contract.md) describes the requests, replies, limits and errors of the service. Its [JSON Schema](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-web/assistant/bridge.schema.json) has examples of each.
