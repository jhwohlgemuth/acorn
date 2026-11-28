# Native host adapters

`acorn-host` exposes concrete native capabilities for small downstream tools. It has no default features, and each capability is additive:

| Feature | Capability |
|---|---|
| `fs` | UTF-8 reads, checksums, executable permissions, file URIs, safe relative paths, platform project-cache namespaces, and temporary directories |
| `config` | Caller-owned JSON, strict JSONC, YAML, and YML deserialization plus ordered path discovery |
| `http` | Async clients, exact authority policy, redirect revalidation, bounded probes, and diagnostic redaction |
| `netrc` | Explicit, bounded netrc parsing/loading and selected-origin HTTPS Basic authentication; no OAuth dependency |
| `download` | Bounded streaming, optional checksums, partial cleanup, and no-clobber installation |
| `source` | Local, file-URI, and HTTP source reads plus bounded noninteractive Git probes |
| `terminal` | ANSI styling for labels, which remain available as plain text without this feature |

Select only the features a tool uses:

```sh
cargo add acorn-core --no-default-features --features alloc
cargo add acorn-cmd --no-default-features
cargo add acorn-host --no-default-features --features fs,config,http,download,netrc,source,terminal
```

HTTP allow-list entries are exact `HOST` or `HOST:PORT` authorities. Empty lists are unrestricted. Original requests and every redirect are checked; credentials, queries, and fragments are removed from diagnostics. `HEAD` probes use a bounded `GET` fallback for servers that reject `HEAD`.

The `netrc` feature has no ambient credential discovery or activation. Call `netrc::load` with `NetrcSelection::Home` or `NetrcSelection::File(path)` and pass the result to an explicit netrc HTTP, source, or download method. The loader refuses offline use, missing or malformed files, oversized files, and non-regular files. On Unix it also refuses files readable or writable by group or others. Windows users must protect the file with an appropriate ACL. Home selection uses `.netrc`, with `_netrc` as a Windows fallback only when `.netrc` is absent. A selected path is never replaced by home discovery.

The supported dialect accepts `machine`, `login`, and `password` records, comments, quoted values, and escapes. Duplicate machine records and incomplete credentials fail; `default` does not supply credentials and `macdef` bodies are skipped. Credentials match hostnames exactly, without suffix matching. Explicit request authentication and provider credentials take precedence. Netrc Basic credentials are sent only to explicitly authorized HTTPS origins; redirects to another origin do not inherit them, and HTTPS-to-HTTP downgrades never receive them. Callers must authorize a destination origin separately if it needs its own credentials. Anonymous methods remain anonymous, even when a home netrc exists.

JSONC accepts line and block comments plus trailing commas while retaining JSON's quoted property names and double-quoted strings. `resolve_config_path` returns an explicit path unchanged or searches caller-supplied default names in order. `project_cache_directory` creates and returns a stable `SafePath` namespace beneath the application's platform cache root; callers that need unique children add them themselves.

Downloads write a sibling partial file, enforce optional size and checksum expectations, clean the partial on failure, and atomically create the destination without replacing an existing file. Workflow policy such as offline mode, required checksums, retry strategy, and executable installation remains with the caller.

The runnable fixture under `tests/downstream-host` demonstrates a manifest that depends only on `acorn-core`, `acorn-cmd`, and `acorn-host`, including a renamed `acorn-cmd` dependency.
