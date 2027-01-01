# acorn-assistant

The service behind browser Oakley, and behind other apps that open one of the operator's profiles. It answers questions about research activity data through a configured model provider, an
installed Claude, Codex, GitHub Copilot or OpenCode agent, or a deterministic fixture that needs no network.

The wire contract has two parts:

- [`contract.md`](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-web/assistant/contract.md) for Oakley
- [`profiles.md`](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-assistant/contract/profiles.md) for other apps: chat, data
  that passes the app's own JSON Schema, and research answers whose quotes are looked up in the documents sent

[Use the assistant in your own app](https://acorn.ornl.gov/packages/acorn-assistant.html) is the guide for developers, and
[`client/`](https://code.ornl.gov/research-enablement/acorn/-/tree/main/crates/acorn-assistant/client) has a browser client and an example page.

The service cannot read files or run commands. The model of a research profile can ask for a fixed list of ACORN's text-only tools, and
for lookups in public research registries when the operator sets `lookups`. A proposal card is text for review and is checked against the exact
source that was sent.

## Features

| Feature | Contents |
| --- | --- |
| `alloc` | Contract types and limits, proposal checks and the fixture provider. No I/O; builds for `wasm32-unknown-unknown`. |
| `std` (default) | The same modules with the standard library. |
| `server` | The HTTP host: settings and secrets, sessions, origin and rate checks, profiles, schema and quote checks, ACORN's tools, the OpenAI-compatible client, and the `Agent` and `Lookups` interfaces. |

`acorn serve assistant` runs the host. `acornd` can keep it running. This crate never starts an agent or asks a registry: the caller implements `Lookups` and `Agent` and
passes it to the server, as `acorn serve assistant` does with its tools turned off.
