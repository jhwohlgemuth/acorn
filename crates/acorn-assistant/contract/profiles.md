# Assistant contract for other apps

Status: version 1. The ACORN assistant service, `acorn serve assistant`, answers Oakley in the browser workspace, and it answers other apps that open one of the operator's profiles. This is the wire contract for those apps. An app can be a web page or a program on the same computer. [`profiles.schema.json`](profiles.schema.json) is its machine-readable form and [`conformance.mjs`](conformance.mjs) checks a service against it. When two of them disagree, fix whichever is wrong in the same change.

Oakley uses the same two paths without a profile, and [its own contract](../../acorn-web/assistant/contract.md) describes its requests and replies. Once a released ACORN serves either, a breaking change needs a new path prefix.

## Rules that apply everywhere

- **Encoding.** Every body is UTF-8 JSON with `Content-Type: application/json`. Objects reject unknown fields, and an optional field is left out, never `null`. Byte limits count UTF-8 bytes, and "serialized" means the compact JSON form. The schema's `maxLength` values count characters and are only a coarse first check.
- **Untrusted text.** A model can be wrong, and a document can mislead it. Show `text`, `data`, `quote` and every other string in a reply as text, never as HTML, a command, a path or an instruction.
- **No authority.** The service cannot open files, run commands, or write or change anything. A `general` profile answers from what the request holds. For research, the service also runs [ACORN's checks](#checks-by-acorn) and the [ACORN tools](#acorns-tools) that the model asks for, from a fixed list. They work on the text that was sent. Only a profile with `lookups` also asks public registries.
- **No stored conversations.** The service keeps only the in-memory session between requests. The app sends the history it wants the model to see.
- **Origins.** A browser sends an `Origin` header, which must be on the operator's list exactly. A request without that header is accepted with the right bearer, so a program that is not a page needs only the bearer.
- **Browser options.** A page sends `credentials: "omit"`, `redirect: "error"`, `cache: "no-store"` and `referrerPolicy: "no-referrer"`.

## Profiles

The operator configures named profiles, and an app opens one by name. A profile decides what the service does and how much it accepts. An app cannot read or replace its instructions, and cannot choose the provider, model, URL or key. An app with instructions of its own puts them at the start of `message`, where they rank as the user's words.

| Kind | For |
| --- | --- |
| `general` | Chat, with or without documents, and data in the app's own form |
| `research` | Tasks whose answers quote the documents the app sends |

With no profiles configured, the service answers Oakley alone.

## Connect: `POST /v1/sessions`

Header `Authorization: Bearer <access>`, with the operator's access bearer. Body: `{"profile": "papers"}`. A name has 1 to 64 lowercase letters, digits and hyphens and starts with a letter. Without `profile`, the session is Oakley's.

Reply `201`:

| Field | Type | Meaning |
| --- | --- | --- |
| `session` | 43 base64url characters | Session bearer. Keep it in memory only. |
| `expires_in` | integer, 60 to 1800 | Seconds until an idle session expires. |
| `service` | `{provider, model, data_handling}` | Where messages go. Show `data_handling` before the person agrees to send. On a profile with `lookups` it also names the registries. |
| `profile` | `{name, title, kind, lookups, deadline_ms, message_bytes, data_bytes}` | The profile and its limits. `lookups` is true when the model can [ask public registries](#lookups). Only the operator can turn it on. |

| Limit | Meaning | Default | Range |
| --- | --- | --- | --- |
| `deadline_ms` | Longest time for one request | 120,000 | 100 to 1,800,000 |
| `message_bytes` | Largest `message`, in UTF-8 bytes | 8,192 | 8,192 to 2,097,152 |
| `data_bytes` | Largest serialized `data` | 65,536 | 65,536 to 524,288 |

Connecting sends no message. A session belongs to one profile, and takes only the requests described here. An Oakley session refuses them with `invalid_request`. A session answers one request at a time, so an app that sends several at once opens a session for each.

## Ask: `POST /v1/chat`

Header `Authorization: Bearer <session>`.

| Field | Type | Limit |
| --- | --- | --- |
| `message` | string, not blank | The profile's `message_bytes` |
| `turns` | array of `{role, text}`, required, may be empty | At most 18 entries and 24 KiB serialized. `role` is `user`, with at most 8,192 characters of `text`, or `assistant`, with at most 16,384. |
| `documents` | optional array of `{label, text}` | 1 to 8 entries and 120 KiB serialized in total. `label` has 1 to 256 characters. `text` is not blank. |
| `output` | optional `{schema}`, `general` profiles only | 16 KiB serialized. `schema` is a JSON Schema written as an object. |
| `task` | optional, `research` profiles only | `answer`, the default, `summarize`, `gaps`, `claims` or `metadata`. Every task except `answer` needs a document. |

The turn limit does not follow `message_bytes`. Leave a longer earlier message out of `turns`.

The whole body is at most 1 MiB, plus two bytes for every byte by which the largest `message_bytes` of any configured profile passes 8,192. Two, because JSON writes a quotation mark, a backslash or a line break as two bytes. A larger declared length gets `413 payload_too_large` before the body is read. A larger body without a declared length gets `422 invalid_request`.

Reply `200`:

| Field | Present | Meaning |
| --- | --- | --- |
| `provenance` | always | `{provider, model}`. When it differs from the session's `service`, the service changed: discard the reply and ask for consent again. |
| `text` | always, except with `output` | Plain text or Markdown, 1 to 16,384 characters. The service leaves out anything longer. |
| `data` | only with `output` | JSON that passed the app's schema, at most `data_bytes` serialized. |
| `citations` | `research` only, may be empty | At most 256 of `{document, quote}`, room for every quote of every item. `document` is a position in the request's `documents`. `quote` has 1 to 1,024 characters and is an exact substring of that document's `text`. |
| `items` | `claims` and `metadata` only, may be empty | At most 64 of `{kind, text, citations, check}`. `text` has 1 to 1,024 characters, and `citations` holds 1 to 4 positions in the reply's `citations`. `check` is present only for the `metadata` that [ACORN checks](#checks-by-acorn). |
| `omitted` | with `items` | How many items the model wrote that the service left out. When it is not 0, the list may be incomplete. |
| `identifiers` | `research` only, may be empty | At most 64 of `{valid, scheme, value}`: the persistent identifiers that ACORN found in the documents and the message, as in `check`. |
| `tools` | `research` only, may be empty | At most 8 of `{name, input, output, source}`: the [tools](#acorns-tools) used for this reply, in order. `output` is absent when a tool failed or its result was too large. `source` names the registry of a lookup. |

### Data in the app's own form

The service checks the data against `output.schema` itself, whatever the provider promises. It refuses a schema with `invalid_request`, before it asks a model, when:

- it does not compile,
- a `$ref` or `$dynamicRef` does not start with `#`, because the service fetches nothing,
- a `pattern` needs look-around or back-references, or is too large, because the service matches patterns in linear time,
- it nests too deeply or takes too much work. Each part counts as often as a check reaches it, so references and nested `unevaluatedProperties` or `unevaluatedItems` add up, or
- a part below the root has an `$id`, or an `id` in draft 4.

Data that does not pass, that is larger than `data_bytes`, or that holds too many values for a schema of that size gets `502 output_invalid`. The service does not repair it or ask the model again. The work for one value times the number of values can be at most 200 million.

The service checks two schemas or replies at a time. Others wait, and the wait counts toward their deadline.

### Research tasks

| Task | `text` | `items` |
| --- | --- | --- |
| `answer` | An answer to the message | |
| `summarize` | Main points and caveats | |
| `gaps` | Missing information, weak evidence and next steps | |
| `claims` | A short overview | `factual`, `causal`, `predictive`, `normative` or `comparative` |
| `metadata` | A short overview | `title`, `description`, `keyword`, `identifier`, `person`, `organization`, `funding` or `date` |

The service looks for each quote in the document that the model named. It reads any run of white space as one space, and returns the document's own text. It drops a quote that it cannot find, then every item left without a quote. It also drops an `identifier` that is not written in one of its own quotes, and every item after the 64th. `omitted` counts the items dropped.

### Checks by ACORN

The service runs these checks on every research request, without a network and without being asked.

Before the model reads a research request, the service looks through the documents and the first 128 KiB of the message. It tells the model which persistent identifiers are well-formed, at most 64, and how every two Big-O expressions compare, for at most eight expressions written as `O(...)`. Every variable counts as growing. The service does not check whether the model's `text` follows these results.

After the model replies, the service adds `check` to suggested metadata that ACORN has a rule for. It is `{valid, scheme, value}`:

| `kind` | `valid` is true when | `scheme` and `value` |
| --- | --- | --- |
| `identifier` | It is well-formed, with correct check digits where its type has them | The type, such as `DOI`, `ORCID`, `ROR` or `ISBN`, and the identifier in its standard form. `scheme` is absent for a number that can be an ORCID or an ISNI. |
| `date` | It is a day, month or year of the calendar, written `YYYY-MM-DD`, `YYYY-MM` or `YYYY`, or a full timestamp | |
| `keyword` | It is in ACORN's keyword vocabulary | `ACORN` and the term of the vocabulary |

An item without `check` is one that ACORN has no rule for, such as a grant number, a name or a keyword outside the vocabulary. It is not wrong. An item whose `check` is not valid is kept, because the mistake can be in the document. `valid` does not say that an identifier exists or belongs to what the document describes.

**What a quote proves.** A checked quote proves that the words are in the document. It does not prove that the quote supports the statement beside it, or that the document is right. A person has to read both.

`metadata` suggests values for a person to review. It does not produce a valid research activity record.

### ACORN's tools

The model of a research profile can ask for these tools, and for nothing else. The service runs them and asks the model again with the results. A request can use 8 tools in 3 rounds, all within its deadline, so a reply that uses tools takes longer.

| `name` | `input` | Result |
| --- | --- | --- |
| `find_identifiers` | `{text}` | Every persistent identifier in a text, and whether it is well-formed |
| `compare_big_o` | `{left, right}` | Which of two bounds grows faster |
| `validate_metadata` | `{content, standard, format}` | Problems of a metadata record |
| `assess_fair` | `{content, standard, format}` | What a record lacks to be findable, accessible, interoperable and reusable |
| `convert_metadata` | `{content, from, to, format}` | The record in another standard, and what was lost |
| `describe_standard` | `{standard}` | The fields of a metadata standard |
| `match_keywords` | `{terms}` | Matching terms of ACORN's vocabulary |
| `check_readability` | `{text}` | Readability scores |
| `compare_texts` | `{before, after}` | How alike two texts are, and their differences |

These work on text, without a network. `{"document": 0}` in an `input` stands for the text of that document.

An app cannot ask for a tool itself. Show people what was used: a result in `tools` comes from ACORN or a registry, but the `text` that describes it was written by the model, and the service does not compare the two.

### Lookups

On a profile with `lookups`, the model can also ask public registries:

| `name` | `input` | `source` |
| --- | --- | --- |
| `find_work` | `{title}` | `OpenAlex` |
| `find_person` | `{family_name, given_names, organization}` | `ORCID` |
| `find_organization` | `{organization}` | `ROR` |
| `find_doe_software` | `{query}` | `OSTI`, which lists software of the US Department of Energy |
| `get_citation` | `{doi}` | `CiteAs` |
| `resolve_identifier` | `{identifier}` | `Handle System` for a DOI or Handle, `Software Heritage` for a SWHID |

The model chooses the words, and a document can mislead it. So a lookup can send words of a document to a registry. To limit that, each field has at most 200 characters, a lookup does not take `{"document": 0}`, and the two that take an identifier send only a well-formed one. No lookup opens an address that the model or a document names. `input` in `tools` is exactly what was sent, also when `output` is absent.

A search returns candidates. That a registry has a record does not prove that it is the one a document means.

## Errors

Every error reply has the body `{"error": <code>}`, plus `retry_after` in seconds, from 1 to 3600, on `429`. It never holds text from the request, the configuration or the provider.

| Status | `error` | When |
| --- | --- | --- |
| 401 | `unauthenticated` | The bearer is missing, wrong or expired, or is the access bearer on `/v1/chat`. |
| 403 | `origin_forbidden` | `Origin` is not allowed. A browser cannot read this body and reports a network error. |
| 404 | `not_found` | Unknown path. |
| 405 | `method_not_allowed` | A method other than `POST`, or `OPTIONS` for preflight. |
| 413 | `payload_too_large` | The declared length is over the limit. |
| 415 | `unsupported_media_type` | The body is not declared as JSON. |
| 422 | `invalid_request` | Bad JSON, an unknown field, a broken limit, a request for the other kind of profile or for Oakley, or an unusable schema. |
| 422 | `unknown_profile` | The service has no profile of that name. |
| 429 | `busy` | The session is answering another request, or apps already have 100 requests in progress. |
| 429 | `rate_limited` | The rate limit of the session was reached, or the limit on new sessions, which apps share with each other and not with Oakley. |
| 502 | `output_invalid` | The reply does not fit `output.schema` or is over `data_bytes`. |
| 502 | `output_truncated` | The provider reports that it cut the reply off. Ask for less, or split the request. |
| 502 | `provider_failed` | The provider failed or its reply could not be used. |
| 504 | `timeout` | The profile's deadline passed. |

## Length, time and cancellation

The service asks an OpenAI-compatible endpoint for at most 16,384 output tokens, and for 8,192 and then 4,096 when the endpoint answers 400. An installed agent gets no such bound. A long reply can therefore meet the token bound, and get `output_truncated`, or the deadline, and get `timeout`. To write 16,384 tokens, a model needs about 140 tokens per second with a deadline of 2 minutes, and about 9 with one of 30 minutes.

Nothing is sent until the whole reply is ready. A proxy or client that gives up sooner than `deadline_ms` ends the request, and the service treats a closed connection as cancellation: it stops the provider and frees the session. That is also how an app cancels.

Every round of tools asks the model once more. Each lookup gets at most 20 seconds, and one that takes longer counts as failed.

An installed agent answers at most four requests from apps at once, besides Oakley's. A fifth waits, and the wait counts toward its deadline.

## Fixture provider

The `fixture` provider answers without network access. The examples in the schema are its replies. It writes its replies as a model does, and they pass through the same checks.

- With `output`, it returns the first entry of the schema's `examples`. Without one, the reply is `502 output_invalid`.
- On a research profile it quotes the first line of each document, and for `metadata` also the first line that holds an identifier starting with `10.`. It adds an invented quote and an item without evidence, which the service must drop.
- On a research profile, `fixture:tools` first asks for `compare_big_o`, then replies as usual. The fixture never asks for a lookup.
- `fixture:markup` returns HTML as its text, so that an app can test that it shows text.
- `fixture:slow` waits 5 seconds. `fixture:timeout` never answers. `fixture:provider-error` gets `502 provider_failed`, and `fixture:truncated` gets `502 output_truncated`.
