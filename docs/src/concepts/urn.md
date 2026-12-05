# Uniform Resource Names

ACORN treats a generic [RFC 8141](https://www.rfc-editor.org/rfc/rfc8141.html) Uniform Resource Name (URN) as a first-class persistent identifier. The portable `URN` type and `PID::URN` classification take part in parsing, normalization, validation, discovery, typed RAD identifiers, WebAssembly, WebMCP, and the browser's Discover and Inspect tools.

Acceptance is local and syntactic. A valid URN has the RFC 8141 generic shape. ACORN does not check that its namespace is registered with [IANA](https://www.iana.org/assignments/urn-namespaces), that the namespace-specific string follows that namespace's rules, that the name was assigned, or that it resolves.

## Syntax

A URN has an assigned name and up to three optional components:

```text
urn:<NID>:<NSS>[?+<r-component>][?=<q-component>][#<f-component>]
```

| Part | ACORN rule |
| --- | --- |
| Scheme | `urn:`, matched case-insensitively |
| Namespace identifier (NID) | 2 to 32 ASCII letters, digits, or hyphens; starts and ends with a letter or digit |
| Namespace-specific string (NSS) | Nonempty RFC 3986 `pchar` text, with `/` allowed after the first character |
| r-component | Optional resolution parameters after `?+` |
| q-component | Optional query parameters after `?=`; may follow an r-component |
| f-component | Optional fragment after `#`; may be empty |

Every part must be ASCII, and each `%` must start a complete hexadecimal percent triplet. Stray `?` delimiters, repeated `#` characters, an empty NSS, and NIDs with a leading or trailing hyphen are rejected.

## Normalization and equivalence

Normalization follows RFC 8141 generic rules and changes as little as possible:

- The `urn` scheme and the NID are lowercased.
- Hexadecimal digits in percent triplets are uppercased.
- NSS case is preserved, percent triplets are never decoded, and optional-component text is kept as written.

`URN:NBN:de:bvb:19-146642` normalizes to `urn:nbn:de:bvb:19-146642`. Displayed and serialized values keep their r-, q-, and f-components.

Generic equivalence compares only the normalized assigned name. `urn:example:a123?=lang=en#intro` and `urn:EXAMPLE:a123` are equivalent, and they share one identity in the research graph. Namespaces may define stricter equivalence rules, but ACORN applies only the generic ones.

## Specialized parsers

When a more specific ACORN parser recognizes a URN, that parser wins. `urn:isbn:0451450523` is classified and validated as an ISBN, and discovery reports it once, not again as a generic URN. Malformed URN-shaped text is neither downgraded to an ordinary URL nor accepted as an unknown identifier.

ACORN never builds a URN by prefixing a native identifier. RFC 8141 leaves encoding to each namespace's rules.

## Validation in records

Authored URNs use the existing typed identifier structures. No dedicated RAD field holds them.

```json
{
  "scheme": "URN",
  "value": "urn:uuid:f81d4fae-7dec-11d0-a765-00a0c91e6bf6"
}
```

A `TypedIdentifier` with the `URN` scheme is validated by the generic parser. Custom schemes and HTTP(S)-only fields keep their existing rules. In Rust, `validation::rules::urn` and `#[validate(urn)]` apply the same check.

DataCite's `URN` related-identifier type is a vocabulary value. ACORN does not treat every existing DataCite `URN` value as proof of RFC 8141 syntax. The RAD-to-DataCite crosswalk still labels patent identifiers as `URN`, because DataCite has no patent type, and it still reports that approximation as a warning.

## Discovery, gather, and resolution

`acorn gather` and the browser's Discover tool find URNs in unstructured text. Surrounding prose punctuation and unmatched closing parentheses are trimmed. Discovered URNs are kept as normalized evidence in reports and discovery history.

A generic URN can name any kind of resource, so it never creates or merges a project candidate. Reviewed resolution supports provider-backed identifiers such as DOI, Handle, and ORCID. It reports a generic URN as unsupported, and ACORN does not guess an HTTP resolver or send the URN over the network.

## ACORN graph URNs

The research graph names its nodes `urn:acorn:graph:node:<kind>:<hex>` and its classes and predicates under `urn:acorn:graph:*`. These values pass the generic parser unchanged and round-trip through Inspect and Discover. Graph identity and Turtle output are byte-stable.

`acorn` is not a registered IANA namespace. These IRIs are stable names inside ACORN output, not globally assigned or resolvable identifiers.

## Rust and browser APIs

`acorn_schema::pid::URN` is available in alloc-only and WebAssembly builds. It exposes `namespace_identifier`, `namespace_specific_string`, and the optional `r_component`, `q_component`, and `f_component` fields. Its `PersistentIdentifier` methods behave as follows:

| Method | Result |
| --- | --- |
| `schema_uri()` | `urn` |
| `identifier()` | Normalized `<NID>:<NSS>` |
| `prefix()` | NID |
| `suffix()` | NSS |
| `url()` | Empty, because a URN is not a locator |

`assigned_name()` returns `urn:<NID>:<NSS>`, and `equivalence_key()` returns the RFC 8141 generic comparison key. `Display` writes the complete normalized URN with its optional components.

The WebAssembly package and WebMCP tools accept `urn` as an identifier kind for inspection and discovery. Both work on supplied strings without network access. A `valid` status means the value passed local syntax checks and was normalized.

See [Persistent identifier lifecycle](persistent-identifiers.md) for how URNs fit the shared discovery, normalization, and resolution pipeline.
