import assert from "node:assert/strict";
import test from "node:test";

import { createAcornWebMcpAdapter } from "./webmcp.js";

const bigOValue = (overrides = {}) => ({
    assumptions: { n: "growing" },
    dominance: "left",
    left: "O(n^2)",
    right: "O(n log n)",
    ...overrides,
});

const identifierValue = (overrides = {}) => ({
    candidates: [],
    kind: "doi",
    normalized: "10.1000/182",
    status: "valid",
    ...overrides,
});

const readabilityValue = (overrides = {}) => ({
    checks: [
        {
            category: "readability",
            message: "FKGL = 4/12",
            metric: "fkgl",
            score: 4,
            severity: "info",
            success: true,
            threshold: 12,
            uri: undefined,
            ...overrides,
        },
    ],
    summary: [["Readability items found", "1"]],
});

const fairValue = () => ({
    findings: Array.from({ length: 41 }, (_, index) => ({ indicator: { id: `RDA-${index}` }, state: "indeterminate" })),
    profile: { resource: "memory://metadata", total: { indeterminate: 41, notApplicable: 0, supported: 0, unsupported: 0 } },
});

const bindings = (overrides = {}) => ({
    assessFairMetadata: () => fairValue(),
    checkReadability: () => readabilityValue(),
    compareBigO: () => bigOValue(),
    crosswalkMetadata: (_content, _format, source, target) => ({ content: "{}", format: "json", source, target, warnings: [] }),
    diffContent: () => ({ changed: true, diff: "--- before\n+++ after", mode: "unified" }),
    discoverPersistentIdentifiers: () => ({ count: 1, identifiers: [{ kind: "doi", normalized: "10.1000/182" }], truncated: false }),
    exportSchema: (schema, format) => ({ content: "{}", format, schema }),
    formatMetadata: (content, _standard, format) => ({ changed: true, content, format, standard: "research-activity-data", vocabularyFuzzy: "strict" }),
    inspectPersistentIdentifier: () => identifierValue(),
    parseAcreMetadata: () => ({ configuration: "{\"schemaVersion\":\"2.0.0\"}", diagnostics: [], schemaVersion: "2.0.0", valid: true }),
    validateMetadataStandard: () => ({ diagnostics: [], valid: true }),
    validateResearchActivity: () => ({ diagnostics: [], valid: true, value: { private: true } }),
    validateWorkspaceSettings: () => ({ diagnostics: [], valid: true, value: null, vocabularyFuzzy: null }),
    ...overrides,
});

class FakeModelContext {
    constructor(rejectedTool) {
        this.rejectedTool = rejectedTool;
        this.tools = new Map();
    }

    async registerTool(tool, { signal } = {}) {
        if (tool.name === this.rejectedTool) {
            throw new Error("registration rejected");
        }
        if (signal?.aborted) {
            throw signal.reason;
        }
        this.tools.set(tool.name, tool);
        signal?.addEventListener("abort", () => this.tools.delete(tool.name), { once: true });
    }
}

class PendingModelContext extends FakeModelContext {
    constructor() {
        super();
        this.pending = new Promise((resolve) => {
            this.release = resolve;
        });
    }

    async registerTool(tool, options) {
        await this.pending;
        return super.registerTool(tool, options);
    }
}

test("argument validation enforces exact fields and UTF-8 byte limits", async () => {
    let calls = 0;
    const adapter = createAcornWebMcpAdapter(
        bindings({
            checkReadability: () => {
                calls += 1;
                return readabilityValue();
            },
        }),
    );
    assert.equal((await adapter.checkReadability({ metric: "fkgl" })).error.code, "invalid_arguments");
    assert.equal((await adapter.checkReadability({ extra: true, metric: "fkgl", text: "Text." })).error.code, "invalid_arguments");
    assert.equal((await adapter.checkReadability({ metric: "unknown", text: "Text." })).error.code, "invalid_arguments");
    assert.equal((await adapter.checkReadability({ metric: "fkgl", text: "é".repeat(8 * 1024) })).ok, true);
    assert.equal((await adapter.checkReadability({ metric: "fkgl", text: `${"é".repeat(8 * 1024)}x` })).error.code, "input_too_large");
    assert.equal((await adapter.validateResearchActivity({ fuzzy: "strict", json: "{}" })).ok, true);
    assert.equal((await adapter.validateResearchActivity({ fuzzy: "unknown", json: "{}" })).error.code, "invalid_arguments");
    assert.equal(calls, 1);
});

test("binding failures are redacted", async () => {
    const adapter = createAcornWebMcpAdapter(
        bindings({
            validateResearchActivity: () => {
                throw new Error("private input and /local/path");
            },
        }),
    );
    assert.deepEqual(await adapter.validateResearchActivity({ json: "{}" }), {
        error: { code: "execution_failed", message: "ACORN could not complete the operation." },
        ok: false,
    });
});

test("Big-O comparison forwards canonical and explicit-assumption requests", async () => {
    const calls = [];
    const adapter = createAcornWebMcpAdapter(bindings({
        compareBigO: (input) => {
            calls.push(input);
            return bigOValue({ assumptions: input.assumptions });
        },
    }));
    assert.deepEqual((await adapter.compareBigO({ left: "O(n^2)", right: "O(n log n)" })).result, {
        assumptions: {},
        dominance: "left",
        left: "O(n^2)",
        right: "O(n log n)",
    });
    assert.deepEqual((await adapter.compareBigO({
        assumptions: { m: "fixed-positive", n: "growing" },
        left: "O(n * m)",
        right: "O(n)",
    })).result.assumptions, { m: "fixed-positive", n: "growing" });
    assert.deepEqual(calls, [
        { assumptions: {}, left: "O(n^2)", right: "O(n log n)" },
        { assumptions: { m: "fixed-positive", n: "growing" }, left: "O(n * m)", right: "O(n)" },
    ]);
});

test("Big-O comparison enforces arguments and maps request errors", async () => {
    let calls = 0;
    const adapter = createAcornWebMcpAdapter(bindings({
        compareBigO: ({ left }) => {
            calls += 1;
            if (left === "O(n+)") {
                throw "invalid left Big-O expression: expected a term";
            }
            if (left === "O(m)") {
                throw new Error("growth assumption `n` does not reference either expression");
            }
            return bigOValue();
        },
    }));
    assert.equal((await adapter.compareBigO({ left: "O(n)", right: 1 })).error.code, "invalid_arguments");
    assert.equal((await adapter.compareBigO({ extra: true, left: "O(n)", right: "O(1)" })).error.code, "invalid_arguments");
    assert.equal((await adapter.compareBigO({ assumptions: { n: "unknown" }, left: "O(n)", right: "O(1)" })).error.code, "invalid_arguments");
    assert.equal((await adapter.compareBigO({ left: "O(n+)", right: "O(n)" })).error.code, "invalid_arguments");
    assert.equal((await adapter.compareBigO({ assumptions: { n: "growing" }, left: "O(m)", right: "O(1)" })).error.code, "invalid_arguments");
    assert.equal((await adapter.compareBigO({ left: "é".repeat(128), right: "O(1)" })).ok, true);
    assert.equal((await adapter.compareBigO({ left: `${"é".repeat(128)}x`, right: "O(1)" })).error.code, "input_too_large");
    const assumptions = Object.fromEntries(Array.from({ length: 65 }, (_, index) => [`n${index}`, "growing"]));
    assert.equal((await adapter.compareBigO({ assumptions, left: "O(n)", right: "O(1)" })).error.code, "input_too_large");
    const oversizedName = "n".repeat(300 * 1024);
    assert.equal((await adapter.compareBigO({ assumptions: { [oversizedName]: "growing" }, left: "O(n)", right: "O(1)" })).error.code, "input_too_large");
    assert.equal(calls, 3);
});

test("Big-O comparison rejects malformed results and honors cancellation", async () => {
    const adapter = createAcornWebMcpAdapter(bindings({ compareBigO: () => ({ dominance: "left" }) }));
    assert.equal((await adapter.compareBigO({ left: "O(n)", right: "O(1)" })).error.code, "execution_failed");
    const controller = new AbortController();
    controller.abort();
    assert.equal((await adapter.compareBigO(
        { left: "O(n)", right: "O(1)" },
        { signal: controller.signal },
    )).error.code, "cancelled");
});

test("new portable tools validate arguments and forward normalized values", async () => {
    const calls = [];
    const adapter = createAcornWebMcpAdapter(bindings({
        assessFairMetadata: (...args) => {
            calls.push(["fair", ...args]);
            return fairValue();
        },
        crosswalkMetadata: (...args) => {
            calls.push(["crosswalk", ...args]);
            return { content: "{}", format: "json", source: args[2], target: args[3], warnings: [] };
        },
        diffContent: (...args) => {
            calls.push(["diff", ...args]);
            return { changed: true, mode: "json-patch", operations: [{ op: "replace", path: "/title", value: "After" }] };
        },
        discoverPersistentIdentifiers: (...args) => {
            calls.push(["discover", ...args]);
            return { count: 1, identifiers: [{ kind: "doi", normalized: "10.1000/182" }], truncated: false };
        },
        validateMetadataStandard: (...args) => {
            calls.push(["validate", ...args]);
            return { diagnostics: [], valid: true };
        },
    }));
    assert.equal((await adapter.assessFairMetadata({ json: "{}", standard: "datacite" })).result.findings.length, 41);
    assert.equal((await adapter.crosswalkMetadata({ content: "{}", format: "json", source: "research-activity-data", target: "datacite" })).ok, true);
    assert.equal((await adapter.diffContent({ after: "{\"title\":\"After\"}", before: "{\"title\":\"Before\"}", mode: "json-patch" })).result.mode, "json-patch");
    assert.equal((await adapter.discoverPersistentIdentifiers({ text: "doi:10.1000/182" })).result.identifiers[0].kind, "doi");
    assert.equal((await adapter.validateMetadataStandard({ content: "{}", format: "json", standard: "datacite" })).result.valid, true);
    assert.deepEqual(calls, [
        ["fair", "{}", "datacite", undefined],
        ["crosswalk", "{}", "json", "research-activity-data", "datacite", undefined, undefined],
        ["diff", "{\"title\":\"Before\"}", "{\"title\":\"After\"}", "json-patch"],
        ["discover", "doi:10.1000/182"],
        ["validate", "{}", "datacite", "json"],
    ]);
});

test("crosswalk enforces supported pairs and RAD import context", async () => {
    const adapter = createAcornWebMcpAdapter(bindings());
    assert.equal((await adapter.crosswalkMetadata({ content: "{}", format: "json", source: "datacite", target: "raid" })).error.code, "invalid_arguments");
    assert.equal((await adapter.crosswalkMetadata({ content: "{}", format: "json", source: "raid", target: "research-activity-data" })).error.code, "invalid_arguments");
    assert.equal((await adapter.crosswalkMetadata({ content: "{}", format: "json-ld", source: "dublin-core", target: "research-activity-data" })).error.code, "invalid_arguments");
    assert.equal((await adapter.crosswalkMetadata({
        contact: { email: "person@example.org", name: "Example Person" },
        content: "{}",
        format: "json-ld",
        source: "dublin-core",
        target: "research-activity-data",
    })).error.code, "invalid_arguments");
    assert.equal((await adapter.crosswalkMetadata({
        contact: { email: "person@example.org", name: "Example Person" },
        content: "{}",
        format: "turtle",
        localIdentifier: "browser-import",
        source: "dublin-core",
        target: "research-activity-data",
    })).ok, true);
    assert.equal((await adapter.crosswalkMetadata({
        contact: { email: "person@example.org", name: "Example Person" },
        content: "{}",
        format: "json",
        source: "raid",
        target: "research-activity-data",
    })).ok, true);
    const contact = {};
    contact.self = contact;
    assert.equal((await adapter.crosswalkMetadata({
        contact,
        content: "{}",
        format: "json",
        source: "raid",
        target: "research-activity-data",
    })).error.code, "invalid_arguments");
});

test("diff and discovery enforce independent UTF-8 limits", async () => {
    const adapter = createAcornWebMcpAdapter(bindings());
    assert.equal((await adapter.diffContent({ after: "", before: "é".repeat(64 * 1024), mode: "unified" })).ok, true);
    assert.equal((await adapter.diffContent({ after: "", before: `${"é".repeat(64 * 1024)}x`, mode: "unified" })).error.code, "input_too_large");
    assert.equal((await adapter.discoverPersistentIdentifiers({ text: "é".repeat(8 * 1024) })).ok, true);
    assert.equal((await adapter.discoverPersistentIdentifiers({ text: `${"é".repeat(8 * 1024)}x` })).error.code, "input_too_large");
});

test("bindings are required for every installed tool", () => {
    assert.throws(
        () => createAcornWebMcpAdapter({ checkReadability: () => readabilityValue(), validateResearchActivity: () => ({}) }),
        /bindings are required/,
    );
});

test("busy and cancellation policies avoid overlapping binding calls", async () => {
    const controller = new AbortController();
    const adapter = createAcornWebMcpAdapter(
        bindings({
            checkReadability: () => {
                controller.abort();
                return readabilityValue();
            },
        }),
    );
    const first = adapter.validateResearchActivity({ json: "{}" });
    assert.equal((await adapter.validateResearchActivity({ json: "{}" })).error.code, "busy");
    assert.equal((await first).ok, true);
    assert.equal((await adapter.checkReadability({ metric: "fkgl", text: "Text." }, { signal: controller.signal })).error.code, "cancelled");
});

test("identifier inspection enforces optional kind and UTF-8 byte limits", async () => {
    const calls = [];
    const adapter = createAcornWebMcpAdapter(
        bindings({
            inspectPersistentIdentifier: (value, kind) => {
                calls.push([value, kind]);
                return identifierValue({ kind: kind ?? "doi" });
            },
        }),
    );
    assert.equal((await adapter.inspectPersistentIdentifier({ value: "10.1000/182" })).ok, true);
    assert.equal((await adapter.inspectPersistentIdentifier({ kind: "doi", value: "10.1000/182" })).ok, true);
    assert.equal((await adapter.inspectPersistentIdentifier({ kind: "unknown", value: "10.1000/182" })).error.code, "invalid_arguments");
    assert.equal((await adapter.inspectPersistentIdentifier({ extra: true, value: "10.1000/182" })).error.code, "invalid_arguments");
    assert.equal((await adapter.inspectPersistentIdentifier({ value: " " })).error.code, "invalid_arguments");
    assert.equal((await adapter.inspectPersistentIdentifier({ value: "é".repeat(1024) })).ok, true);
    assert.equal((await adapter.inspectPersistentIdentifier({ value: `${"é".repeat(1024)}x` })).error.code, "input_too_large");
    assert.deepEqual(calls, [
        ["10.1000/182", undefined],
        ["10.1000/182", "doi"],
        ["é".repeat(1024), undefined],
    ]);
});

test("identifier inspection preserves valid invalid and ambiguous results", async () => {
    const values = [
        identifierValue(),
        identifierValue({ candidates: [], kind: null, normalized: null, status: "invalid" }),
        identifierValue({ candidates: ["isni", "orcid"], kind: null, normalized: null, status: "ambiguous" }),
    ];
    const adapter = createAcornWebMcpAdapter(bindings({ inspectPersistentIdentifier: () => values.shift() }));
    assert.equal((await adapter.inspectPersistentIdentifier({ value: "10.1000/182" })).result.status, "valid");
    assert.equal((await adapter.inspectPersistentIdentifier({ value: "invalid" })).result.status, "invalid");
    assert.deepEqual((await adapter.inspectPersistentIdentifier({ value: "0000-0002-2057-9115" })).result.candidates, ["isni", "orcid"]);
});

test("identifier inspection and discovery accept generic URN results", async () => {
    const calls = [];
    const urn = { candidates: [], kind: "urn", normalized: "urn:example:A%2Fb", status: "valid" };
    const adapter = createAcornWebMcpAdapter(bindings({
        discoverPersistentIdentifiers: () => ({ count: 1, identifiers: [{ kind: "urn", normalized: "urn:example:A%2Fb" }], truncated: false }),
        inspectPersistentIdentifier: (value, kind) => {
            calls.push([value, kind]);
            return identifierValue(urn);
        },
    }));
    assert.deepEqual((await adapter.inspectPersistentIdentifier({ kind: "urn", value: "urn:example:A%2fb" })).result, urn);
    assert.equal((await adapter.discoverPersistentIdentifiers({ text: "urn:example:A%2fb" })).result.identifiers[0].kind, "urn");
    assert.deepEqual(calls, [["urn:example:A%2fb", "urn"]]);
});
test("identifier inspection rejects malformed binding results", async () => {
    const adapter = createAcornWebMcpAdapter(bindings({ inspectPersistentIdentifier: () => ({ status: "valid" }) }));
    assert.equal((await adapter.inspectPersistentIdentifier({ value: "10.1000/182" })).error.code, "execution_failed");
});
test("format metadata accepts bounded CFF, DataCite, Dublin Core, Invenio, and RAD syntax pairs and validates the result", async () => {
    const calls = [];
    const adapter = createAcornWebMcpAdapter(bindings({
        formatMetadata: (...args) => {
            calls.push(args);
            return { changed: true, content: "{\"title\":\"Formatted\"}", format: args[2], standard: args[1], vocabularyFuzzy: args[3] ?? "strict" };
        },
    }));
    const input = { content: "{}", format: "json", standard: "research-activity-data" };
    assert.equal((await adapter.formatMetadata(input)).result.content, "{\"title\":\"Formatted\"}");
    assert.equal((await adapter.formatMetadata({ ...input, fuzzy: "off" })).result.vocabularyFuzzy, "off");
    assert.equal((await adapter.formatMetadata({ ...input, format: "jsonc" })).result.format, "jsonc");
    assert.equal((await adapter.formatMetadata({ ...input, format: "markdown" })).result.format, "markdown");
    assert.equal((await adapter.formatMetadata({ ...input, format: "yaml" })).result.format, "yaml");
    assert.equal((await adapter.formatMetadata({ ...input, format: "zon" })).result.format, "zon");
    for (const format of ["cff", "json", "yaml"]) {
        assert.equal((await adapter.formatMetadata({ ...input, format, standard: "citation-file-format" })).result.format, format);
    }
    for (const format of ["json", "yaml"]) {
        assert.equal((await adapter.formatMetadata({ ...input, format, standard: "datacite" })).result.standard, "datacite");
        assert.equal((await adapter.formatMetadata({ ...input, format, standard: "invenio" })).result.standard, "invenio");
    }
    for (const format of ["json", "json-ld", "rdf-xml", "turtle", "yaml"]) {
        assert.equal((await adapter.formatMetadata({ ...input, format, standard: "dublin-core" })).result.standard, "dublin-core");
    }
    assert.deepEqual(calls, [["{}", "research-activity-data", "json", undefined], ["{}", "research-activity-data", "json", "off"], ["{}", "research-activity-data", "jsonc", undefined], ["{}", "research-activity-data", "markdown", undefined], ["{}", "research-activity-data", "yaml", undefined], ["{}", "research-activity-data", "zon", undefined], ["{}", "citation-file-format", "cff", undefined], ["{}", "citation-file-format", "json", undefined], ["{}", "citation-file-format", "yaml", undefined], ["{}", "datacite", "json", undefined], ["{}", "invenio", "json", undefined], ["{}", "datacite", "yaml", undefined], ["{}", "invenio", "yaml", undefined], ["{}", "dublin-core", "json", undefined], ["{}", "dublin-core", "json-ld", undefined], ["{}", "dublin-core", "rdf-xml", undefined], ["{}", "dublin-core", "turtle", undefined], ["{}", "dublin-core", "yaml", undefined]]);
    for (const invalid of [
        { ...input, extra: true },
        { ...input, format: "cff" },
        { ...input, format: "markdown", standard: "citation-file-format" },
        { ...input, fuzzy: "unknown" },
        { ...input, standard: "datacite", format: "jsonc" },
        { ...input, standard: "invenio", format: "jsonc" },
        { ...input, standard: "dublin-core", format: "jsonc" },
        { ...input, standard: "application-configuration-research-enablement", format: "markdown" },
        { content: "{}", format: "json" },
    ]) {
        assert.equal((await adapter.formatMetadata(invalid)).error.code, "invalid_arguments");
    }
    assert.equal((await adapter.formatMetadata({ ...input, content: "é".repeat(128 * 1024) })).ok, true);
    assert.equal((await adapter.formatMetadata({ ...input, content: `${"é".repeat(128 * 1024)}x` })).error.code, "input_too_large");
});
test("format metadata maps parse, output, cancellation, and malformed results", async () => {
    const input = { content: "{}", format: "json", standard: "research-activity-data" };
    const parse = createAcornWebMcpAdapter(bindings({ formatMetadata: () => { throw "Invalid research activity JSON"; } }));
    assert.equal((await parse.formatMetadata(input)).error.code, "invalid_arguments");
    const large = createAcornWebMcpAdapter(bindings({ formatMetadata: () => { throw "Format output exceeds 256 KiB"; } }));
    assert.equal((await large.formatMetadata(input)).error.code, "result_too_large");
    const malformed = createAcornWebMcpAdapter(bindings({ formatMetadata: () => ({ content: "{}" }) }));
    assert.equal((await malformed.formatMetadata(input)).error.code, "execution_failed");
    const wrongSyntax = createAcornWebMcpAdapter(bindings({ formatMetadata: () => ({ changed: true, content: "{}", format: "json", standard: "research-activity-data", vocabularyFuzzy: "strict" }) }));
    assert.equal((await wrongSyntax.formatMetadata({ ...input, format: "yaml" })).error.code, "execution_failed");
    const cancelled = new AbortController();
    cancelled.abort();
    assert.equal((await malformed.formatMetadata(input, { signal: cancelled.signal })).error.code, "cancelled");
});

test("ACRE parsing rejects unknown fields, bounds content, and reports unsupported RON", async () => {
    const calls = [];
    const adapter = createAcornWebMcpAdapter(bindings({
        parseAcreMetadata: (content, format) => {
            calls.push([content, format]);
            if (typeof format === "string" && format.startsWith("unsupported")) throw `unsupported-format: ${format}`;
            return { configuration: "{\"schemaVersion\":\"2.0.0\"}", diagnostics: [], schemaVersion: "2.0.0", valid: true };
        },
    }));
    const input = { content: "{\"schemaVersion\":\"2.0.0\"}", format: "json" };
    assert.equal((await adapter.parseAcreMetadata(input)).ok, true);
    assert.equal((await adapter.parseAcreMetadata({ ...input, extra: true })).error.code, "invalid_arguments");
    assert.equal((await adapter.parseAcreMetadata({ content: `${"é".repeat(128 * 1024)}x`, format: "toml" })).error.code, "input_too_large");
    const ron = createAcornWebMcpAdapter(bindings({
        parseAcreMetadata: () => { throw "unsupported-format: RON is not a supported ACRE syntax in this build; enable the ron feature"; },
    }));
    assert.equal((await ron.parseAcreMetadata({ content: "{}", format: "ron" })).error.code, "unsupported_format");
    const cancelled = new AbortController();
    cancelled.abort();
    assert.equal((await adapter.parseAcreMetadata(input, { signal: cancelled.signal })).error.code, "cancelled");
    const first = adapter.parseAcreMetadata(input);
    assert.equal((await adapter.parseAcreMetadata(input)).error.code, "busy");
    assert.equal((await first).ok, true);
    assert.deepEqual(calls[0], [input.content, "json"]);
    const context = new FakeModelContext();
    assert.equal(await adapter.install(context).ready, "installed");
    assert.equal(context.tools.get("acorn_parse_acre_metadata").inputSchema.additionalProperties, false);
    assert.deepEqual(context.tools.get("acorn_parse_acre_metadata").inputSchema.properties.format.enum, ["json", "jsonc", "ron", "toml", "yaml"]);
    assert.equal(context.tools.get("acorn_validate_metadata_standard").inputSchema.properties.standard.enum.includes("acre"), true);
    assert.equal(context.tools.get("acorn_validate_metadata_standard").inputSchema.properties.standard.enum.includes("application-configuration-research-enablement"), true);
    assert.equal(context.tools.get("acorn_assess_fair_metadata").inputSchema.properties.standard.enum.includes("acre"), false);
});
test("schema export defaults to JSON, accepts only known schemas and checks the result", async () => {
    const calls = [];
    const adapter = createAcornWebMcpAdapter(bindings({
        exportSchema: (schema, format) => { calls.push([schema, format]); return { content: format === "json" ? "{\n  \"type\": \"object\"\n}" : "type: object\n", format, schema }; },
    }));
    const expected = (schema, format) => ({ ok: true, result: { content: format === "json" ? "{\"type\":\"object\"}" : "type: object\n", format, schema } });
    assert.deepEqual(await adapter.exportSchema({ schema: "browser-storage" }), expected("browser-storage", "json"));
    assert.deepEqual(await adapter.exportSchema({ format: "yaml", schema: "datacite" }), expected("datacite", "yaml"));
    for (const input of [{}, { schema: "oci" }, { format: "toml", schema: "datacite" }, { output: "schema.json", schema: "datacite" }]) {
        assert.equal((await adapter.exportSchema(input)).error.code, "invalid_arguments", JSON.stringify(input));
    }
    assert.deepEqual(calls, [["browser-storage", "json"], ["datacite", "yaml"]]);
    const mismatched = createAcornWebMcpAdapter(bindings({ exportSchema: (_schema, format) => ({ content: "{}", format, schema: "raid" }) }));
    assert.equal((await mismatched.exportSchema({ schema: "datacite" })).error.code, "execution_failed");
});
test("settings validation passes on diagnostics, rejects unknown fields and bounds the file", async () => {
    const calls = [];
    const diagnostics = [{ code: "settings-value", path: "appearance.theme" }];
    const adapter = createAcornWebMcpAdapter(bindings({
        validateWorkspaceSettings: (json) => { calls.push(json); return { diagnostics, valid: false, value: null, vocabularyFuzzy: null }; },
    }));
    assert.deepEqual(await adapter.validateWorkspaceSettings({ json: "{}" }), { ok: true, result: { diagnosticCount: 1, diagnostics, truncated: false, valid: false } });
    assert.deepEqual(calls, ["{}"]);
    assert.equal((await adapter.validateWorkspaceSettings({ json: "{}", apply: true })).error.code, "invalid_arguments");
    assert.equal((await adapter.validateWorkspaceSettings({ json: {} })).error.code, "invalid_arguments");
    assert.equal((await adapter.validateWorkspaceSettings({ json: `${"é".repeat(128 * 1024)}x` })).error.code, "input_too_large");
    assert.equal(calls.length, 1);
    const context = new FakeModelContext();
    assert.equal(await adapter.install(context).ready, "installed");
    const { annotations, inputSchema } = context.tools.get("acorn_validate_workspace_settings");
    assert.deepEqual([annotations.readOnlyHint, inputSchema.additionalProperties, inputSchema.required], [true, false, ["json"]]);
});
test("installation cleans up partial registration and permits retry", async () => {
    const adapter = createAcornWebMcpAdapter(bindings());
    const failing = new FakeModelContext("acorn_inspect_persistent_identifier");
    await assert.rejects(adapter.install(failing).ready, /registration failed/);
    assert.equal(failing.tools.size, 0);
    assert.equal((await adapter.validateResearchActivity({ json: "{}" })).ok, true);
    const succeeding = new FakeModelContext();
    const installation = adapter.install(succeeding);
    assert.equal(await installation.ready, "installed");
    assert.deepEqual([...succeeding.tools.keys()], [
        "acorn_assess_fair_metadata",
        "acorn_check_readability",
        "acorn_compare_big_o",
        "acorn_crosswalk_metadata",
        "acorn_diff_content",
        "acorn_discover_persistent_identifiers",
        "acorn_export_schema",
        "acorn_format_metadata",
        "acorn_inspect_persistent_identifier",
        "acorn_parse_acre_metadata",
        "acorn_validate_metadata_standard",
        "acorn_validate_research_activity",
        "acorn_validate_workspace_settings",
    ]);
    installation.dispose();
    assert.equal(succeeding.tools.size, 0);
});

test("installation handles unsupported, duplicate, and disposed states", async () => {
    const adapter = createAcornWebMcpAdapter(bindings());
    const unsupported = adapter.install(undefined);
    assert.equal(await unsupported.ready, "unsupported");
    assert.throws(() => adapter.install(undefined), /already installed/);
    unsupported.dispose();
    const context = new FakeModelContext();
    const installed = adapter.install(context);
    assert.equal(await installed.ready, "installed");
    installed.dispose();
    installed.dispose();
    assert.equal(context.tools.size, 0);
});

test("installation can be disposed while registration is pending", async () => {
    const adapter = createAcornWebMcpAdapter(bindings());
    const context = new PendingModelContext();
    const installation = adapter.install(context);
    installation.dispose();
    context.release();
    assert.equal(await installation.ready, "disposed");
    assert.equal(context.tools.size, 0);
});

test("installation registers strict schemas and safety annotations", async () => {
    const context = new FakeModelContext();
    const adapter = createAcornWebMcpAdapter(bindings());
    const installation = adapter.install(context);
    assert.equal(await installation.ready, "installed");
    const readability = context.tools.get("acorn_check_readability");
    const bigO = context.tools.get("acorn_compare_big_o");
    const identifier = context.tools.get("acorn_inspect_persistent_identifier");
    const metadata = context.tools.get("acorn_validate_metadata_standard");
    const validation = context.tools.get("acorn_validate_research_activity");
    assert.deepEqual(readability.annotations, {
        consequentialHint: false,
        readOnlyHint: true,
        untrustedContentHint: true,
    });
    assert.equal(readability.inputSchema.additionalProperties, false);
    assert.deepEqual(readability.inputSchema.required, ["metric", "text"]);
    assert.deepEqual(readability.inputSchema.properties.metric.enum, ["ari", "cli", "fkgl", "fres", "gfi", "lix", "smog"]);
    assert.equal(bigO.inputSchema.additionalProperties, false);
    assert.deepEqual(bigO.inputSchema.required, ["left", "right"]);
    assert.equal(bigO.inputSchema.properties.assumptions.maxProperties, 64);
    assert.equal(bigO.inputSchema.properties.assumptions.propertyNames.maxLength, 256);
    assert.deepEqual(bigO.inputSchema.properties.assumptions.additionalProperties.enum, [
        "fixed-log-base",
        "fixed-positive",
        "growing",
        "shrinking-positive",
    ]);
    assert.equal(identifier.inputSchema.additionalProperties, false);
    assert.deepEqual(identifier.inputSchema.required, ["value"]);
    assert.deepEqual(identifier.inputSchema.properties.kind.enum, [
        "ark",
        "arxiv",
        "doi",
        "handle",
        "isbn",
        "isni",
        "orcid",
        "patent",
        "raid",
        "ror",
        "rrid",
        "swhid",
        "urn",
    ]);
    assert.equal(validation.inputSchema.additionalProperties, false);
    assert.deepEqual(validation.inputSchema.required, ["json"]);
    assert.deepEqual(validation.inputSchema.properties.fuzzy.enum, ["off", "relaxed", "strict"]);
    assert.deepEqual(metadata.inputSchema.required, ["content", "format", "standard"]);
    assert.deepEqual(context.tools.get("acorn_diff_content").inputSchema.properties.mode.enum, ["json-patch", "unified"]);
    assert.deepEqual(context.tools.get("acorn_crosswalk_metadata").inputSchema.required, ["content", "format", "source", "target"]);
    installation.dispose();
});

test("invocation events report equivalent manual results", async () => {
    const events = [];
    const adapter = createAcornWebMcpAdapter(bindings(), { onInvocation: (event) => events.push(event) });
    const output = await adapter.checkReadability({ metric: "fkgl", text: "A complete sentence." });
    assert.equal(output.ok, true);
    assert.deepEqual(events.map(({ phase, tool }) => ({ phase, tool })), [
        { phase: "started", tool: "acorn_check_readability" },
        { phase: "finished", tool: "acorn_check_readability" },
    ]);
    assert.deepEqual(events.at(-1).output, output);
});

test("non-finite readability scores become bounded errors", async () => {
    const adapter = createAcornWebMcpAdapter(bindings({ checkReadability: () => readabilityValue({ score: null }) }));
    assert.deepEqual(await adapter.checkReadability({ metric: "fkgl", text: "No terminal punctuation" }), {
        error: { code: "execution_failed", message: "Readability is unavailable for the supplied text." },
        ok: false,
    });
});

test("readability preserves binding results for every supported metric", async () => {
    const metrics = ["ari", "cli", "fkgl", "fres", "gfi", "lix", "smog"];
    const calls = [];
    const adapter = createAcornWebMcpAdapter(
        bindings({
            checkReadability: (text, metric) => {
                calls.push([text, metric]);
                return readabilityValue({ metric });
            },
        }),
    );
    for (const metric of metrics) {
        const output = await adapter.checkReadability({ metric, text: "Unicode prose: café." });
        assert.equal(output.result.checks[0].metric, metric);
    }
    assert.deepEqual(calls, metrics.map((metric) => ["Unicode prose: café.", metric]));
});

test("normalization converts maps, omits undefined values, and rejects cycles", async () => {
    const params = new Map([["nested", new Map([["value", 1]])], ["omitted", undefined]]);
    const adapter = createAcornWebMcpAdapter(
        bindings({
            validateResearchActivity: () => ({
                diagnostics: [{ code: "invalid", kind: "validation", message: "Invalid", params, path: "title" }],
                valid: false,
            }),
        }),
    );
    const output = await adapter.validateResearchActivity({ json: "{}" });
    assert.deepEqual(output.result.diagnostics[0].params, { nested: { value: 1 } });
    const cyclic = {};
    cyclic.self = cyclic;
    const cyclicAdapter = createAcornWebMcpAdapter(
        bindings({
            validateResearchActivity: () => ({
                diagnostics: [{ code: "invalid", kind: "validation", message: "Invalid", params: cyclic, path: null }],
                valid: false,
            }),
        }),
    );
    assert.equal((await cyclicAdapter.validateResearchActivity({ json: "{}" })).error.code, "execution_failed");
});

test("output bounds reject oversized normalized results", async () => {
    const adapter = createAcornWebMcpAdapter(
        bindings({
            validateResearchActivity: () => ({
                diagnostics: [{ code: "invalid", kind: "validation", message: "x".repeat(256 * 1024), params: {}, path: null }],
                valid: false,
            }),
        }),
    );
    assert.equal((await adapter.validateResearchActivity({ json: "{}" })).error.code, "result_too_large");

    const errorAdapter = createAcornWebMcpAdapter(bindings({
        compareBigO: () => {
            throw `invalid left Big-O expression: ${"x".repeat(300 * 1024)}`;
        },
    }));
    const output = await errorAdapter.compareBigO({ left: "O(n)", right: "O(1)" });
    assert.equal(output.error.code, "result_too_large");
    assert.ok(Buffer.byteLength(JSON.stringify(output), "utf8") <= 256 * 1024);
});

test("tool execution returns direct structured envelopes", async () => {
    const context = new FakeModelContext();
    const adapter = createAcornWebMcpAdapter(bindings());
    const installation = adapter.install(context);
    await installation.ready;
    const tool = context.tools.get("acorn_validate_research_activity");
    assert.deepEqual(await tool.execute({ json: "{}" }, {}), {
        ok: true,
        result: { diagnosticCount: 0, diagnostics: [], truncated: false, valid: true },
    });
    installation.dispose();
});

test("validation preserves order, caps diagnostics, and never echoes the value", async () => {
    const diagnostics = Array.from({ length: 101 }, (_, index) => ({
        code: "invalid",
        kind: "validation",
        message: `Issue ${index}`,
        params: {},
        path: `items.${index}`,
    }));
    const adapter = createAcornWebMcpAdapter(
        bindings({ validateResearchActivity: () => ({ diagnostics, valid: false, value: { secret: true } }) }),
    );
    const output = await adapter.validateResearchActivity({ json: "{}" });
    assert.equal(output.result.diagnosticCount, 101);
    assert.equal(output.result.diagnostics.length, 100);
    assert.equal(output.result.diagnostics[0].path, "items.0");
    assert.equal(output.result.diagnostics.at(-1).path, "items.99");
    assert.equal(output.result.truncated, true);
    assert.equal("value" in output.result, false);
});

test("validation enforces the 256 KiB byte limit before invoking WASM", async () => {
    let calls = 0;
    const adapter = createAcornWebMcpAdapter(
        bindings({
            validateResearchActivity: () => {
                calls += 1;
                return { diagnostics: [], valid: true };
            },
        }),
    );
    assert.equal((await adapter.validateResearchActivity({ json: "x".repeat(256 * 1024) })).ok, true);
    assert.equal((await adapter.validateResearchActivity({ json: "x".repeat(256 * 1024 + 1) })).error.code, "input_too_large");
    assert.equal(calls, 1);
});
