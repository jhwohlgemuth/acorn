# acorn-assistant

The service behind browser Oakley. It answers questions about research activity data through a configured model provider, an
installed Claude, Codex, GitHub Copilot or OpenCode agent, or a deterministic fixture that needs no network.

The wire contract is [`contract.md`](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-web/assistant/contract.md).
The service cannot read files, run commands or call ACORN operations. A proposal card is text for review and is checked against the exact
source that was sent.

## Features

| Feature | Contents |
| --- | --- |
| `alloc` | Contract types and limits, proposal checks and the fixture provider. No I/O; builds for `wasm32-unknown-unknown`. |
| `std` (default) | The same modules with the standard library. |
| `server` | The HTTP host: settings and secrets, sessions, origin and rate checks, the OpenAI-compatible client and the `Agent` interface. |

`acorn serve assistant` runs the host. `acornd` can keep it running. This crate never starts an agent: the caller implements `Agent` and
passes it to the server, as `acorn serve assistant` does with its tools turned off.
