# Use the assistant in your own app

[`acorn serve assistant`](../cli-reference/commands/serve.md#oakleys-assistant-service) answers Oakley, the chat assistant in ACORN. It can answer your app too: a web page, or a program on the same computer. Your app gets chat, data in a form it chooses, and answers that quote the documents it sends. The model's key, the choice of model and the instructions stay with the person who runs the service.

This page takes you from an empty folder to a page that handles every error. The [contract](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-assistant/contract/profiles.md) has every field and limit, and its [JSON Schema](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-assistant/contract/profiles.schema.json) has an example of each request and reply.

## Start the service

An app opens a **profile**, an assistant that the service offers by name. There are none until you ask for them. Two are built in:

| Profile | For |
| --- | --- |
| `general` | Chat, with or without documents, and data in your own form |
| `research` | Tasks whose answers quote the documents you send |

Start with the `fixture` provider. Its replies are fixed, so you can build and test without a model:

```sh
acorn serve assistant --provider fixture --profile general --profile research --origin http://localhost:8000
```

`--origin` is the address of your page: scheme, host and port, without a path. Repeat it for more. The command prints the service's own origin and an **access bearer**, the password that opens sessions.

For real answers, leave out `--provider fixture`. The service then uses `llama3.1:8b` in Ollama, or [the model or installed agent you choose](../cli-reference/commands/serve.md#oakleys-assistant-service).

## Connect a page

Copy [`acorn-assistant.mjs`](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-assistant/client/acorn-assistant.mjs) into your app. It is one file without dependencies. [`example.html`](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-assistant/client/example.html) beside it is a complete page that uses it. Put both in a folder and serve it:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

The server has to send `.mjs` files as JavaScript. If the page says that its script has not loaded, as can happen with Python on Windows, use another server or this command:

```sh
python -c "import http.server as s; h = s.SimpleHTTPRequestHandler; h.extensions_map['.mjs'] = 'text/javascript'; s.ThreadingHTTPServer(('127.0.0.1', 8000), h).serve_forever()"
```

Open `http://localhost:8000/example.html`, enter the access bearer and select **Connect**.

The client has two steps, because people should know where their words go before anything is sent:

```js
import { connect } from './acorn-assistant.mjs';

const assistant = await connect({ origin: 'http://127.0.0.1:8787', access, profile: 'general' });
notice.textContent = `${assistant.service.model}: ${assistant.service.data_handling}`;

agree.addEventListener('click', () => assistant.allow());
```

`connect` sends no message. `ask` refuses to send until you call `allow`. Call it only when the person has read the notice and agreed.

```js
const { text } = await assistant.ask({ message: 'What is a data dictionary?' });
reply.textContent = text;
```

The client sends the conversation along with each message, and drops the oldest part when it gets too long. `clear()` starts a new conversation.

**Ask the person for the access bearer.** Do not put it in the page's source, a URL or browser storage. Anyone who has it can use the service from an allowed page or from any program.

**Show replies as text**, with `textContent` or your framework's text binding. A model wrote them, and a document can mislead a model: in [our tests](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-assistant/contract/acceptance.md), a small local model did what a comment hidden in a document told it to, every time in chat. Claude ignored the comment. Never treat a reply as HTML, a command, a path or a link to follow.

## Send documents

```js
const documents = [{ label: 'notes.txt', text: await file.text() }];
const { text } = await assistant.ask({ message: 'What changed in June?', documents });
```

A request takes up to 8 documents and 120 KiB in total. The service reads only the text you send. It cannot open files or links.

## Get data in your own form

On a `general` profile, pass a [JSON Schema](https://json-schema.org) as `output`:

```js
const schema = {
    type: 'object',
    additionalProperties: false,
    required: ['sample', 'rate'],
    properties: { sample: { type: 'string' }, rate: { type: 'number' } },
};
const { data } = await assistant.ask({ message: 'Which sample corroded fastest?', documents, output: { schema } });
```

The service checks the data against your schema and refuses anything else with `output_invalid`. The check covers the form and not the facts. Keep schemas small and describe each property, because the model reads them. Every `$ref` has to point into the schema itself.

## Get answers with quotes

A `research` profile takes a `task`:

| Task | Answer |
| --- | --- |
| `answer` | Answers the message. This is the default. |
| `summarize` | Gives main points and caveats |
| `gaps` | Names missing information, weak evidence and next steps |
| `claims` | Lists the claims in the documents as `items` |
| `metadata` | Suggests titles, keywords, identifiers and other metadata as `items` |

```js
const papers = await connect({ origin, access, profile: 'research' });
// Show papers.service.data_handling, and call papers.allow() when the person agrees.
const { text, citations, items } = await papers.ask({ message: 'List the claims.', documents, task: 'claims' });
```

With the fixture provider and the document `Corrosion slowed in sample A.`, the reply is:

```json
{
  "text": "Fixture claims reply.",
  "citations": [{ "document": 0, "quote": "Corrosion slowed in sample A." }],
  "items": [{ "kind": "factual", "text": "Corrosion slowed in sample A.", "citations": [0] }],
  "omitted": 0,
  "identifiers": [],
  "tools": [],
  "provenance": { "provider": "fixture", "model": "fixture-1" }
}
```

`document` is a position in the documents you sent. The numbers in an item's `citations` are positions in the reply's `citations`.

The service looks up every quote and drops those it cannot find, and then every item without a quote. `omitted` says how many items were dropped. **A quote therefore proves that the words are in the document. It does not prove that they support the statement beside them, or that the document is right.** Show quotes next to what they support, so that people can judge. Suggested metadata is a draft to review, not a valid research activity record.

ACORN checks what it can without a network. Before the model reads your documents, the service tells it which identifiers are well-formed and how the Big-O expressions compare. The reply lists those identifiers in `identifiers`. After a `metadata` task, identifiers, dates and known keywords have a `check`:

```json
{
  "kind": "identifier",
  "text": "0000-0002-1825-0098",
  "citations": [0],
  "check": { "valid": false, "scheme": "ORCID", "value": "https://orcid.org/0000-0002-1825-0098" }
}
```

This one has a wrong check digit, so show it as a mistake to correct. No `check` means that ACORN has no rule for the value. A valid identifier is only well-formed: it can still name nothing, or something else.

### Let the model use ACORN

The model of a `research` profile can ask ACORN to find identifiers, compare Big-O expressions, validate, assess, convert or describe metadata, match keywords, score readability and compare texts. You only ask in plain words:

```js
const { text, tools } = await papers.ask({ message: 'Is document 0 a valid DataCite record?', documents });
```

`tools` lists what was used, with the result that ACORN gave. Show it with the answer, because the model can describe a result wrongly:

```json
[{ "name": "validate_metadata", "input": { "content": { "document": 0 }, "standard": "datacite" }, "output": { "valid": false, "more": 0, "problems": [{ "severity": "error", "path": "/", "message": "…" }] } }]
```

Each round of tools asks the model once more, up to three times, so these answers take longer. Small local models choose tools less reliably. These tools read only what you sent.

### Look things up

A profile of your own can also ask public registries, for example for the DOI of a title, the ORCID of a person or the ROR of an organization. Set `"lookups": true` [in its configuration](#make-a-profile-of-your-own). It is off by default, also for the built-in `research` profile.

| Registry | Used for |
| --- | --- |
| OpenAlex | The DOI, year and authors of a publication or dataset |
| ORCID | The ORCID of a researcher |
| ROR | The ROR of an organization |
| OSTI | Software of the US Department of Energy |
| CiteAs | The citation of a DOI |
| Handle System, Software Heritage | Whether a DOI, Handle or SWHID exists |

**A lookup sends words that the model picks, and they can come from your documents.** Each field is at most 200 characters, and nothing else is sent. Leave lookups off for documents whose titles, names or topics must not leave your computer. `service.data_handling` names the registries, so that people know before they agree, and `tools` shows exactly what was sent and to which `source`.

A registry returns candidates. Let people confirm that one is right before you use its identifier. With `--offline`, lookups are off.

OpenAlex gives each address a small free quota a day. Set `OPENALEX_API_KEY` for the service to use your own.

## Handle errors

`connect` and `ask` reject with an `AssistantError` whose `code` says what to do:

| `code` | What to do |
| --- | --- |
| `unreachable` | Check that the service runs and that `--origin` names your page. A browser does not say which of the two is wrong. |
| `unauthenticated` | The access bearer is wrong, or the session ended. Connect again. |
| `unknown_profile` | The service has no profile of that name. |
| `not_allowed` | Ask the person first, then call `allow`. |
| `service_changed` | Another model answers now. Connect again and show the new notice. |
| `invalid_request` | The message, a document or the schema is too long or unusable. |
| `payload_too_large` | The whole request is too large. |
| `busy`, `rate_limited` | Wait for `retryAfter` seconds. `busy` means that this session, or all apps together, have too many requests in progress. |
| `output_invalid` | The data does not fit the schema or is too large. Simplify the schema or ask for less. |
| `output_truncated` | The model stopped at its length limit. Ask for less, or split the request. |
| `timeout` | The model was too slow, or the browser or a proxy stopped waiting. Ask for less, or raise the profile's `deadlineMs`. |
| `provider_failed` | The model failed. The service's log says more. |
| `invalid_reply` | The reply does not keep to the contract. Check that `origin` is an ACORN service. |

To cancel, pass the `signal` of an `AbortController` to `ask`. `ask` then rejects with an `AbortError` and the service stops the model.

With the fixture provider, these messages produce the cases that are hard to reach: `fixture:slow`, `fixture:timeout`, `fixture:provider-error`, `fixture:truncated` and `fixture:markup`. The last one returns HTML, so you can see that your page shows it as text.

A session answers one request at a time. To send several at once, call `connect` once for each.

## Use it from a program

A program needs no client, and no `--origin`, because it sends no `Origin` header. Open a session with the access bearer:

```sh
curl -s http://127.0.0.1:8787/v1/sessions \
  -H "Authorization: Bearer $ACCESS" \
  -H 'Content-Type: application/json' \
  -d '{"profile": "general"}'
```

Then ask with the `session` from the reply:

```sh
curl -s http://127.0.0.1:8787/v1/chat \
  -H "Authorization: Bearer $SESSION" \
  -H 'Content-Type: application/json' \
  -d '{"message": "Hello", "turns": []}'
```

```json
{ "text": "Fixture general reply.", "provenance": { "provider": "fixture", "model": "fixture-1" } }
```

A program keeps the conversation itself and sends it in `turns`.

## Make a profile of your own

Profiles in an [ACRE configuration](../cli-reference/configuration.md) can have their own instructions and limits:

```jsonc
{
  "assistant": {
    "origins": ["https://app.example.org"],
    "profiles": {
      "papers": {
        "use": "research",
        "title": "Paper helper",
        "instructions": { "file": "~/.config/acorn/papers.md" },
        "lookups": true,
        "deadlineMs": 600000
      }
    }
  }
}
```

| Setting | Meaning | Default | Range |
| --- | --- | --- | --- |
| `use` | `general` or `research` | required | |
| `title` | Name for people | the profile's name | 1 to 128 characters |
| `instructions` | File with text that follows the built-in instructions | none | 16 KiB |
| `lookups` | Lets a `research` profile [ask public registries](#look-things-up) | `false` | |
| `deadlineMs` | Longest time for one request | 120,000 | 100 to 1,800,000 |
| `messageBytes` | Largest `message` | 8,192 | 8,192 to 2,097,152 |
| `dataBytes` | Largest `data` | 65,536 | 65,536 to 524,288 |

Without `--profile`, the service offers every configured profile. `--profile` chooses some of them by name, and the built-in ones too.

Apps can see a profile's name, title, kind and limits, and whether it looks things up, but never its instructions. An app with instructions of its own puts them at the start of `message`.

### How long a reply can be

Three limits apply, and a long reply can meet any of them:

- The service returns at most 16,384 characters of `text`, and `dataBytes` of `data`.
- It asks a provider for at most 16,384 tokens, which is about 64 KiB of English text. A reply that is cut off there gets `output_truncated`. An installed agent sets its own limit.
- The whole reply must be ready before the deadline. In 2 minutes, a model that writes 30 tokens per second finishes about 3,600 tokens, or 14 KiB.

Nothing arrives until the reply is complete, so tell people that it can take a while.

## Before you publish

- **Cost.** Any allowed page with the access bearer can spend your model quota. All apps on one service share its bearer and its profiles. Run a second service, with another `--bind` and `--access-file`, to keep apps apart.
- **Content security policy.** If your page has one, add the service to it: `connect-src 'self' http://127.0.0.1:8787`.
- **Chrome and Edge** ask the person to allow access to the local network when a public page reaches a service on their computer.
- **Safari** does not let an HTTPS page reach `http://127.0.0.1`. Those people need a service with an HTTPS address. Safari also gives up after about a minute without a reply, whatever the deadline is, and the client reports `timeout`. Ask for little at a time there. Chrome, Edge and Firefox wait much longer; 400 seconds worked.
- **A shared server** needs HTTPS. Keep the service on loopback and put an HTTPS proxy in front of it. Set the proxy's read timeout longer than the longest `deadlineMs`, and its largest request body to at least 1 MiB, plus twice what `messageBytes` adds to its default. Many proxies stop waiting after 60 seconds, and the service then cancels the request.
- **Installed agents** answer up to four app requests at once, besides Oakley's four. More requests wait, and the wait counts toward the deadline. The service turns an agent's tools off, and discards a reply when the agent reports that it used one. Codex and GitHub Copilot still start the MCP servers in the configuration of the account that runs the service.
- **Logs** hold the path, status and duration of a request. They never hold messages, documents, replies or bearers.

[Oakley's reply format](../browser/oakley-replies.md) and the actions described there belong to ACORN's own workspace. Other apps do not get them.
