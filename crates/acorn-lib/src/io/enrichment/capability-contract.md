# Enrichment capability contract

Status: frozen 2026-12-29. The contract version is the ACORN version.

This contract says what an enrichment step may read, change and report, and how an optional agent pass follows the steps. `io::enrichment::planner` implements the no-agent part and `io::enrichment::agent` the agent part. Changing a capability identity, an order, an outcome or an acceptance rule needs a new ACORN release. The report names the release that wrote it.

## Terms

- **Capability:** one deterministic enrichment step with a fixed identity, such as `vocabulary` or `osti`.
- **Claim:** a value that a capability states for a field, with the evidence behind it.
- **Goal:** a field that the caller wants filled.
- **Unresolved field:** a goal without a value after the no-agent pass, or a field with several candidates.
- **Proposal:** a value from a model. It is never a claim or a fact.

## Capabilities

Capabilities run in this order. The caller may select fewer. A repeated selection runs once, and the order of the selection has no effect.

| Capability | Reads | May change | Evidence | Cost | Optional credential |
| --- | --- | --- | --- | --- | --- |
| `vocabulary` | `contact.affiliation`, `contact.organization`, `meta.funders`, `meta.keywords`, `meta.partners`, `meta.technology` | the same fields, and the format of `contact.telephone` | vocabulary | local | none |
| `osti` | `meta.identifier`, `meta.pid` | `meta.contributors`, `meta.funders`, `meta.pid`, `meta.typedDates`, `subtitle` | identifier | requests | none |
| `openalex` | `meta.outputs`, `meta.pid`, `meta.related` | `meta.outputs` | identifier | requests | `OPENALEX_API_KEY` |
| `citeas` | `meta.outputs`, `meta.pid`, `meta.related` | `meta.outputs` | identifier | requests | `CITEAS_API_TOKEN` |
| `orcid` | `contact.familyName`, `contact.identifier`, `meta.contributors`, `meta.outputs` | `contact.familyName`, `contact.givenName`, `contact.identifier`, `meta.contributors`, `meta.outputs` | match | requests | `ORCID_API_TOKEN` |
| `ror` | `contact.affiliation`, `contact.organization` | `meta.organizations` | match | requests | `ROR_API_TOKEN` |

Each capability also has its own version, which starts at `1.0.0`. Raise it when the same input can give a different result.

Every capability in this table is deterministic: the same input, version and provider answer give the same result. An agent is not a capability. The planner has no value for one, so a plan can never contain or choose a model.

### Evidence strength

From strongest to weakest:

1. **identifier:** the provider record has the exact identifier that was looked up.
2. **match:** one provider record matches a name and its context without ambiguity.
3. **vocabulary:** an embedded vocabulary contains the term.

Strength describes a claim. It never lets one claim replace an authored value.

### Cost, network and credentials

- `local` uses no network and reads no other file. `requests` sends a bounded number of requests to the named provider.
- An offline plan skips each capability whose cost is `requests` and still runs the local ones.
- A credential is optional for every capability. The report names no credential value.
- A capability whose inputs are all empty is skipped, and sends nothing.

## Lifecycle

1. Read the RAD and make a plan from explicit options.
2. Run the selected capabilities in order. Each one receives the result of the one before.
3. When a provider changed the record, run `vocabulary` again if it was selected, so that added terms use the same notation. The choices of the last run replace the earlier ones.
4. Validate the record and list the unresolved fields. The no-agent report is now final.
5. Only when the caller supplies an agent and a source document, ask for proposals for eligible unresolved fields.
6. Return the report and the proposals side by side. Nothing is written until a person accepts it.

Cancellation stops the step that is running and skips the rest. Finished steps stay in the report.

## Outcomes and conflicts

| Outcome | Meaning |
| --- | --- |
| applied | The step changed the fields it lists. |
| unchanged | The step ran and had nothing to add. |
| failed | The step could not finish. Its input is kept. |
| rejected | The step would have changed or removed a value it received. Its whole result is dropped. |
| skipped | The step did not run because of cancellation, missing input or offline mode. |

A provider can give a partial result. The step is then `applied` and also lists its failures.

Conflicts follow the [merge rules for typed fields](../../../../../docs/src/cli-reference/commands/gather.md#merge-rules-for-typed-fields) that `acorn gather` uses: the authored value stays, a matching entry gains missing details, an entry that the record lacks is added, and each contradiction is reported. The planner checks this for every provider step. `vocabulary` may replace a term with its canonical form, because that is its purpose.

## Provenance and replay

- The report holds the contract version, a fingerprint of the input and of every option that can change a result, and for each step its capability, version, outcome, changed fields, conflicts and failures.
- A changed field also gets an entry in `meta.enrichment`, as before.
- The report holds no time, duration or credential. The same input, options, versions and provider answers give an identical report.
- Agent provenance is separate. It holds the provider, model, prompt revision, generation parameters, limits and request and response fingerprints.

## Agent pass

An unresolved field is eligible only when it is empty and is one of the text fields that [`io::gather::extraction::Field`](../gather/extraction.rs) names. Identifiers, people, organizations, awards, dates and controlled terms are never eligible, because a model could invent one that looks valid. A field with several candidates is for a person to decide.

The request holds the eligible field paths and one bounded source document. It does not hold the RAD or the report.

A proposal is accepted for review only when all of these hold:

1. The answer matches the request fingerprint, provider and model, and proposes requested fields only. Otherwise the whole answer is dropped.
2. The value passes the RADS schema check for its field.
3. The source supports it, which sets its confidence:
   - **quoted:** every proposed value is in the source document.
   - **supported:** the value is a paraphrase, and the excerpt given as evidence is in the source document and has at least three words.

A proposal with neither is rejected as unsupported. The model never states its own confidence.

Every accepted value remains `Untrusted`. A proposal has no field for a command, tool or path, and the request denies changes and tool use. An instruction inside the source document is data. It can lead to a poor proposal, but not to an accepted value or an action.

A missing document, offline mode, cancellation, a refusal, a timeout or a rejected answer makes the agent **unavailable**. That is a normal result: the no-agent report is the same as it would be without an agent.

## Examples

| Case | Result |
| --- | --- |
| **DOI.** `meta.pid` has `10.1234/river-survey` and DOE CODE has a project with that DOI. | `osti` is applied with identifier evidence and adds the release date, people and awards. |
| **DOI of another project.** DOE CODE returns a project with a different DOI. | `osti` is unchanged. When `meta.identifier` names that project, the step also reports the conflict. |
| **ORCID.** A contributor has a name, and one ORCID profile matches it. | `orcid` is applied and adds the identifier. |
| **ORCID of an added person.** `osti` added people to `meta.contributors`, and one has no ORCID. | `orcid` looks up no contributor of that record, because a name alone could match a stranger. |
| **ORCID with two profiles.** | `orcid` changes nothing for that person and reports a choice. The field is unresolved and not eligible for an agent. |
| **ROR.** The contact organization matches one ROR record. | `ror` is applied and adds the organization with its ROR. |
| **Controlled vocabulary.** `meta.keywords` has an alias of a known term. | `vocabulary` is applied and writes the canonical term. |
| **CSS-extracted field.** `acorn gather --scrape` read `sections.mission` from a page. | The value is already in the record when enrichment starts, so it is treated as authored. It stays, and is not a goal for an agent. |
| **Caption.** An image has no caption. | Validation reports it. No capability writes captions and an agent may not propose one. |
| **Missing field.** `sections.impact` is empty after all steps. | The field is unresolved and eligible. |
| **Conflict.** The record says 2020-01-01 for the issue date and DOE CODE says 2024-03-01. | The authored date stays and the step reports the conflict. |
| **Provider failure.** OpenAlex does not answer. | `openalex` fails, later capabilities still run, and the next actions include a retry. |
| **No agent.** The caller supplies none, or it is unavailable. | The no-agent report is returned unchanged, with the unresolved fields for a person to fill. |

## Next actions

The result lists what a person can do next: resolve conflicts, choose between candidates, retry failed providers, run online, correct invalid values, fill fields, ask an agent, or review proposals. These are descriptions for a user interface. None of them is a command.
