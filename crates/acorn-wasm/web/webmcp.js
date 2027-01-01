const BIG_O_DOMINANCE = Object.freeze(["equivalent", "incomparable", "left", "right", "undetermined"]);
const BIG_O_INPUT_LIMIT = 256;
const BIG_O_TOOL_NAME = "acorn_compare_big_o";
const CROSSWALK_PAIRS = Object.freeze([
    "datacite:dublin-core",
    "dublin-core:datacite",
    "dublin-core:dublin-core",
    "dublin-core:research-activity-data",
    "raid:research-activity-data",
    "research-activity-data:datacite",
    "research-activity-data:dublin-core",
    "research-activity-data:raid",
]);
const CROSSWALK_TOOL_NAME = "acorn_crosswalk_metadata";
const DIAGNOSTIC_LIMIT = 100;
const DIFF_INPUT_LIMIT = 128 * 1024;
const DIFF_MODES = Object.freeze(["json-patch", "unified"]);
const DIFF_TOOL_NAME = "acorn_diff_content";
const DISCOVERY_TOOL_NAME = "acorn_discover_persistent_identifiers";
const FAIR_TOOL_NAME = "acorn_assess_fair_metadata";
const FORMAT_TOOL_NAME = "acorn_format_metadata";
const FORMATS = Object.freeze(["cff", "json", "jsonc", "json-ld", "markdown", "rdf-xml", "text", "turtle", "yaml", "zon"]);
const IDENTIFIER_INPUT_LIMIT = 2 * 1024;
const IDENTIFIER_KINDS = Object.freeze(["ark", "arxiv", "doi", "handle", "isbn", "isni", "orcid", "patent", "raid", "ror", "rrid", "swhid", "urn"]);
const IDENTIFIER_TOOL_NAME = "acorn_inspect_persistent_identifier";
const JSON_INPUT_LIMIT = 256 * 1024;
const METADATA_STANDARDS = Object.freeze([
    "citation-file-format",
    "ckan",
    "datacite",
    "dublin-core",
    "document",
    "invenio",
    "kitfile",
    "modelkit",
    "raid",
    "research-activity-data",
    "text",
]);
const PARSE_ACRE_FORMATS = Object.freeze(["json", "jsonc", "ron", "toml", "yaml"]);
const PARSE_ACRE_TOOL_NAME = "acorn_parse_acre_metadata";
const OUTPUT_LIMIT = 256 * 1024;
const READABILITY_INPUT_LIMIT = 16 * 1024;
const READABILITY_METRICS = Object.freeze(["ari", "cli", "fkgl", "fres", "gfi", "lix", "smog"]);
const READABILITY_TOOL_NAME = "acorn_check_readability";
const SYMBOL_GROWTH = Object.freeze(["fixed-log-base", "fixed-positive", "growing", "shrinking-positive"]);
const SCHEMA_FORMATS = Object.freeze(["json", "yaml"]);
const SCHEMA_SOURCES = Object.freeze([
    "application-configuration-research-enablement",
    "browser-storage",
    "citation-file-format",
    "ckan",
    "czml",
    "datacite",
    "dcat",
    "document",
    "dublin-core",
    "huwise",
    "invenio",
    "kitfile",
    "modelkit",
    "raid",
    "research-activity-data",
    "text",
]);
const SCHEMA_TOOL_NAME = "acorn_export_schema";
const VALIDATE_METADATA_TOOL_NAME = "acorn_validate_metadata_standard";
const VALIDATE_WORKSPACE_SETTINGS_TOOL_NAME = "acorn_validate_workspace_settings";
const VALIDATION_TOOL_NAME = "acorn_validate_research_activity";
const encoder = new TextEncoder();

class AdapterError extends Error {
    constructor(code, message) {
        super(message);
        this.code = code;
    }
}

const annotations = Object.freeze({
    consequentialHint: false,
    readOnlyHint: true,
    untrustedContentHint: true,
});

const bigOInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        assumptions: {
            additionalProperties: { enum: SYMBOL_GROWTH, type: "string" },
            default: {},
            description: "Optional growth assumptions keyed by symbols used in either expression.",
            maxProperties: 64,
            propertyNames: { maxLength: BIG_O_INPUT_LIMIT, type: "string" },
            type: "object",
        },
        left: { description: "Left Big-O expression.", maxLength: BIG_O_INPUT_LIMIT, type: "string" },
        right: { description: "Right Big-O expression.", maxLength: BIG_O_INPUT_LIMIT, type: "string" },
    },
    required: ["left", "right"],
    type: "object",
});

const fairInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        json: { description: "Raw JSON metadata to assess.", maxLength: JSON_INPUT_LIMIT, type: "string" },
        resource: { description: "Optional stable resource label or URI.", maxLength: IDENTIFIER_INPUT_LIMIT, type: "string" },
        standard: { description: "Metadata standard represented by the JSON.", enum: METADATA_STANDARDS, type: "string" },
    },
    required: ["json", "standard"],
    type: "object",
});
const formatInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        content: { description: "CFF, DataCite, Dublin Core, Invenio, Research Activity, or ACRE metadata to normalize in memory. JSONC comments are removed.", maxLength: JSON_INPUT_LIMIT, type: "string" },
        format: { enum: ["cff", "json", "json-ld", "jsonc", "markdown", "rdf-xml", "toml", "turtle", "yaml", "zon"], type: "string" },
        fuzzy: { description: "Vocabulary matching policy (default: strict). ACRE ignores it.", enum: ["off", "relaxed", "strict"], type: "string" },
        standard: { enum: ["application-configuration-research-enablement", "citation-file-format", "datacite", "dublin-core", "invenio", "research-activity-data"], type: "string" },
    },
    required: ["content", "format", "standard"],
    type: "object",
});

const crosswalkInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        contact: { description: "ContactPoint seed required for Dublin Core or RAiD imports to RAD.", type: "object" },
        content: { description: "Complete source metadata document.", maxLength: JSON_INPUT_LIMIT, type: "string" },
        format: { description: "Source document format.", enum: FORMATS, type: "string" },
        localIdentifier: { description: "Local RAD identifier required for Dublin Core imports and optional for RAiD imports.", maxLength: IDENTIFIER_INPUT_LIMIT, type: "string" },
        source: { description: "Source metadata standard.", enum: ["datacite", "dublin-core", "raid", "research-activity-data"], type: "string" },
        target: { description: "Target metadata standard.", enum: ["datacite", "dublin-core", "raid", "research-activity-data"], type: "string" },
    },
    required: ["content", "format", "source", "target"],
    type: "object",
});

const diffInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        after: { description: "Content after the change.", maxLength: DIFF_INPUT_LIMIT, type: "string" },
        before: { description: "Content before the change.", maxLength: DIFF_INPUT_LIMIT, type: "string" },
        mode: { description: "Unified text diff or RFC 6902 JSON Patch.", enum: DIFF_MODES, type: "string" },
    },
    required: ["after", "before", "mode"],
    type: "object",
});

const discoveryInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        text: { description: "Text in which to discover persistent identifiers.", maxLength: READABILITY_INPUT_LIMIT, minLength: 1, type: "string" },
    },
    required: ["text"],
    type: "object",
});

const identifierInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        kind: {
            description: "Optional persistent identifier kind to validate strictly.",
            enum: IDENTIFIER_KINDS,
            type: "string",
        },
        value: {
            description: "Research identifier to classify, validate, and normalize without resolving it.",
            maxLength: IDENTIFIER_INPUT_LIMIT,
            minLength: 1,
            type: "string",
        },
    },
    required: ["value"],
    type: "object",
});

const readabilityInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        metric: {
            description: "Readability metric to calculate.",
            enum: READABILITY_METRICS,
            type: "string",
        },
        text: {
            description: "UTF-8 prose to assess without reading external resources.",
            maxLength: READABILITY_INPUT_LIMIT,
            minLength: 1,
            type: "string",
        },
    },
    required: ["metric", "text"],
    type: "object",
});

const validationInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        json: {
            description: "Raw Research Activity JSON to parse and validate.",
            maxLength: JSON_INPUT_LIMIT,
            type: "string",
        },
        fuzzy: {
            description: "Controlled-vocabulary advisory policy (default: relaxed).",
            enum: ["off", "relaxed", "strict"],
            type: "string",
        },
    },
    required: ["json"],
    type: "object",
});

const settingsValidationInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        json: { description: "Text of a settings file exported from ACORN Settings.", maxLength: JSON_INPUT_LIMIT, type: "string" },
    },
    required: ["json"],
    type: "object",
});

const metadataValidationStandards = Object.freeze(["acre", "application-configuration-research-enablement", ...METADATA_STANDARDS]);
const metadataValidationInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        content: { description: "Complete metadata document to validate.", maxLength: JSON_INPUT_LIMIT, type: "string" },
        format: { description: "Document format.", enum: FORMATS, type: "string" },
        standard: { description: "Portable metadata standard to validate against.", enum: metadataValidationStandards, type: "string" },
    },
    required: ["content", "format", "standard"],
    type: "object",
});
const schemaExportInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        format: { default: "json", description: "Syntax to write the schema in (default: json).", enum: SCHEMA_FORMATS, type: "string" },
        schema: {
            description: "Metadata standard to describe, or browser-storage for what the ACORN browser workspace keeps in local storage.",
            enum: SCHEMA_SOURCES,
            type: "string",
        },
    },
    required: ["schema"],
    type: "object",
});
const parseAcreInputSchema = Object.freeze({
    additionalProperties: false,
    properties: {
        content: { description: "Complete ACRE document. It carries no secret values.", maxLength: JSON_INPUT_LIMIT, type: "string" },
        format: { description: "ACRE document syntax. RON requires a WASM build with the ron feature.", enum: PARSE_ACRE_FORMATS, type: "string" },
    },
    required: ["content", "format"],
    type: "object",
});

function byteLength(value) {
    return encoder.encode(value).byteLength;
}

function cancelled(signal) {
    if (signal?.aborted) {
        throw new AdapterError("cancelled", "The ACORN operation was cancelled.");
    }
}

function emit(onInvocation, event) {
    try {
        onInvocation?.(event);
    } catch {
        // Consumer status reporting must not change tool execution.
    }
}

function failure(code, message) {
    const output = { error: { code, message }, ok: false };
    let boundedOutput = output;
    if (byteLength(JSON.stringify(output)) > OUTPUT_LIMIT) {
        boundedOutput = { error: { code: "result_too_large", message: "The ACORN error exceeded the 256 KiB output limit." }, ok: false };
    }
    return boundedOutput;
}

function isRecord(value) {
    return value !== null && typeof value === "object" && !Array.isArray(value);
}

function normalize(value, seen = new WeakSet()) {
    if (value === null || typeof value === "boolean" || typeof value === "string") {
        return value;
    }
    if (typeof value === "number") {
        return Number.isFinite(value) ? value : null;
    }
    if (value === undefined) {
        return undefined;
    }
    if (typeof value !== "object") {
        throw new AdapterError("execution_failed", "ACORN returned a value that cannot be represented as JSON.");
    }
    if (seen.has(value)) {
        throw new AdapterError("execution_failed", "ACORN returned a cyclic value that cannot be represented as JSON.");
    }
    seen.add(value);
    const normalized = Array.isArray(value)
        ? value.map((item) => normalize(item, seen) ?? null)
        : Object.fromEntries(
              [...(value instanceof Map ? value.entries() : Object.entries(value))]
                  .map(([key, item]) => {
                      if (typeof key !== "string") {
                          throw new AdapterError("execution_failed", "ACORN returned a map with a non-string key.");
                      }
                      return [key, normalize(item, seen)];
                  })
                  .filter(([, item]) => item !== undefined),
          );
    seen.delete(value);
    return normalized;
}

function resultEnvelope(result) {
    const output = { ok: true, result };
    const serialized = JSON.stringify(output);
    return byteLength(serialized) <= OUTPUT_LIMIT
        ? output
        : failure("result_too_large", "The ACORN result exceeded the 256 KiB output limit.");
}

function validateKeys(input, allowed, required = allowed) {
    if (!isRecord(input)) {
        throw new AdapterError("invalid_arguments", "Tool arguments must be an object.");
    }
    const keys = Object.keys(input);
    if (keys.some((key) => !allowed.includes(key)) || required.some((key) => !keys.includes(key))) {
        throw new AdapterError("invalid_arguments", `Tool arguments must contain required fields and only: ${allowed.join(", ")}.`);
    }
}

function identifierResult(value) {
    const normalized = normalize(value);
    const fields = ["candidates", "kind", "normalized", "status"];
    if (!isRecord(normalized) || Object.keys(normalized).length !== fields.length || fields.some((field) => !(field in normalized))) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid identifier result.");
    }
    if (!Array.isArray(normalized.candidates) || !normalized.candidates.every((kind) => IDENTIFIER_KINDS.includes(kind))) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid identifier result.");
    }
    const valid = normalized.status === "valid"
        && IDENTIFIER_KINDS.includes(normalized.kind)
        && typeof normalized.normalized === "string"
        && normalized.normalized.length > 0
        && normalized.candidates.length === 0;
    const invalid = normalized.status === "invalid"
        && normalized.kind === null
        && normalized.normalized === null
        && normalized.candidates.length === 0;
    const ambiguous = normalized.status === "ambiguous"
        && normalized.kind === null
        && normalized.normalized === null
        && normalized.candidates.length === 2
        && normalized.candidates[0] === "isni"
        && normalized.candidates[1] === "orcid";
    if (!(valid || invalid || ambiguous)) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid identifier result.");
    }
    return normalized;
}

function validationResult(value) {
    if (!isRecord(value) || typeof value.valid !== "boolean" || !Array.isArray(value.diagnostics)) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid validation result.");
    }
    const diagnostics = value.diagnostics.slice(0, DIAGNOSTIC_LIMIT).map((diagnostic) => normalize(diagnostic));
    const vocabularyFuzzy = value.vocabularyFuzzy ?? null;
    if (vocabularyFuzzy !== null && !["off", "relaxed", "strict"].includes(vocabularyFuzzy)) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid vocabulary fuzzy mode.");
    }
    return {
        diagnosticCount: value.diagnostics.length,
        diagnostics,
        truncated: value.diagnostics.length > DIAGNOSTIC_LIMIT,
        valid: value.valid,
        ...(vocabularyFuzzy === null ? {} : { vocabularyFuzzy }),
    };
}
function formatResult(value, format, standard) {
    const result = normalize(value);
    if (!isRecord(result)
        || Object.keys(result).sort().join(",") !== "changed,content,format,standard,vocabularyFuzzy"
        || typeof result.changed !== "boolean"
        || typeof result.content !== "string"
        || result.format !== format
        || result.standard !== standard
        || !["off", "relaxed", "strict"].includes(result.vocabularyFuzzy)) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid format result.");
    }
    return result;
}

function readabilityResult(value) {
    const normalized = normalize(value);
    if (!isRecord(normalized) || !Array.isArray(normalized.checks) || !Array.isArray(normalized.summary)) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid readability result.");
    }
    if (normalized.checks.some((check) => !isRecord(check) || !Number.isFinite(check.score) || !Number.isFinite(check.threshold))) {
        throw new AdapterError("execution_failed", "Readability is unavailable for the supplied text.");
    }
    return normalized;
}

function assessFairArguments(input) {
    validateKeys(input, ["json", "resource", "standard"], ["json", "standard"]);
    if (typeof input.json !== "string" || !METADATA_STANDARDS.includes(input.standard)) {
        throw new AdapterError("invalid_arguments", "FAIR assessment requires JSON and a supported metadata standard.");
    }
    if (input.resource !== undefined && (typeof input.resource !== "string" || input.resource.trim().length === 0)) {
        throw new AdapterError("invalid_arguments", "FAIR resource must be a non-empty string when supplied.");
    }
    if (byteLength(input.json) > JSON_INPUT_LIMIT || (input.resource !== undefined && byteLength(input.resource) > IDENTIFIER_INPUT_LIMIT)) {
        throw new AdapterError("input_too_large", "FAIR assessment input exceeded its UTF-8 byte limit.");
    }
    return input;
}

function bigOArguments(input) {
    validateKeys(input, ["assumptions", "left", "right"], ["left", "right"]);
    if (typeof input.left !== "string" || typeof input.right !== "string") {
        throw new AdapterError("invalid_arguments", "Big-O comparison requires left and right expression strings.");
    }
    if (input.assumptions !== undefined && !isRecord(input.assumptions)) {
        throw new AdapterError("invalid_arguments", "Big-O assumptions must be an object when supplied.");
    }
    const assumptions = input.assumptions || {};
    const assumptionNames = Object.keys(assumptions);
    if (Object.values(assumptions).some((growth) => !SYMBOL_GROWTH.includes(growth))) {
        throw new AdapterError("invalid_arguments", "Big-O assumptions contain an unsupported growth value.");
    }
    if (
        byteLength(input.left) > BIG_O_INPUT_LIMIT
        || byteLength(input.right) > BIG_O_INPUT_LIMIT
        || assumptionNames.length > 64
        || assumptionNames.some((name) => byteLength(name) > BIG_O_INPUT_LIMIT)
    ) {
        throw new AdapterError("input_too_large", "Big-O comparison input exceeded its UTF-8 byte or assumption-count limit.");
    }
    return { assumptions, left: input.left, right: input.right };
}

function bigOResult(value) {
    const normalized = normalize(value);
    const fields = ["assumptions", "dominance", "left", "right"];
    const valid = isRecord(normalized)
        && Object.keys(normalized).length === fields.length
        && fields.every((field) => field in normalized)
        && isRecord(normalized.assumptions)
        && Object.values(normalized.assumptions).every((growth) => SYMBOL_GROWTH.includes(growth))
        && BIG_O_DOMINANCE.includes(normalized.dominance)
        && typeof normalized.left === "string"
        && typeof normalized.right === "string";
    if (!valid) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid Big-O comparison result.");
    }
    return normalized;
}

function bigOWasmError(error) {
    let message;
    if (typeof error === "string") {
        message = error;
    } else if (error !== null && error !== undefined) {
        message = error.message;
    }
    const requestError = (
        typeof message === "string"
        && (
            message.startsWith("invalid left Big-O expression:")
            || message.startsWith("invalid right Big-O expression:")
            || message.startsWith("growth assumption `")
        )
    );
    let mapped = error;
    if (requestError) {
        mapped = new AdapterError("invalid_arguments", message);
    }
    return mapped;
}

function crosswalkArguments(input) {
    validateKeys(input, ["contact", "content", "format", "localIdentifier", "source", "target"], ["content", "format", "source", "target"]);
    if (typeof input.content !== "string" || !FORMATS.includes(input.format) || !CROSSWALK_PAIRS.includes(`${input.source}:${input.target}`)) {
        throw new AdapterError("invalid_arguments", "Crosswalk requires content, a supported format, and a supported source-target pair.");
    }
    if (input.contact !== undefined && !isRecord(input.contact)) {
        throw new AdapterError("invalid_arguments", "Crosswalk contact must be an object when supplied.");
    }
    if (["dublin-core", "raid"].includes(input.source) && input.target === "research-activity-data" && !isRecord(input.contact)) {
        throw new AdapterError("invalid_arguments", `${input.source} to RAD conversion requires a contact seed.`);
    }
    if (input.source === "dublin-core" && input.target === "research-activity-data" && typeof input.localIdentifier !== "string") {
        throw new AdapterError("invalid_arguments", "Dublin Core to RAD conversion requires a localIdentifier.");
    }
    if (input.localIdentifier !== undefined && (typeof input.localIdentifier !== "string" || input.localIdentifier.trim().length === 0)) {
        throw new AdapterError("invalid_arguments", "Crosswalk localIdentifier must be a non-empty string when supplied.");
    }
    let contactJson;
    try {
        contactJson = input.contact === undefined ? undefined : JSON.stringify(input.contact);
    } catch {
        throw new AdapterError("invalid_arguments", "Crosswalk contact must be representable as JSON.");
    }
    if (
        byteLength(input.content) > JSON_INPUT_LIMIT
        || (contactJson !== undefined && byteLength(contactJson) > JSON_INPUT_LIMIT)
        || (input.localIdentifier !== undefined && byteLength(input.localIdentifier) > IDENTIFIER_INPUT_LIMIT)
    ) {
        throw new AdapterError("input_too_large", "Crosswalk input exceeded its UTF-8 byte limit.");
    }
    return { ...input, contactJson };
}

function crosswalkResult(value) {
    const normalized = normalize(value);
    if (!isRecord(normalized) || typeof normalized.content !== "string" || normalized.format !== "json" || !Array.isArray(normalized.warnings)) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid crosswalk result.");
    }
    return normalized;
}

function diffArguments(input) {
    validateKeys(input, ["after", "before", "mode"]);
    if (typeof input.after !== "string" || typeof input.before !== "string" || !DIFF_MODES.includes(input.mode)) {
        throw new AdapterError("invalid_arguments", "Diff requires before and after strings and a supported mode.");
    }
    if (byteLength(input.after) > DIFF_INPUT_LIMIT || byteLength(input.before) > DIFF_INPUT_LIMIT) {
        throw new AdapterError("input_too_large", "Diff content exceeded the 128 KiB per-value UTF-8 input limit.");
    }
    return input;
}

function diffResult(value) {
    const normalized = normalize(value);
    const validUnified = normalized?.mode === "unified" && typeof normalized.changed === "boolean" && typeof normalized.diff === "string";
    const validPatch = normalized?.mode === "json-patch" && typeof normalized.changed === "boolean" && Array.isArray(normalized.operations);
    if (!(validUnified || validPatch)) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid diff result.");
    }
    return normalized;
}

function discoveryArguments(input) {
    validateKeys(input, ["text"]);
    if (typeof input.text !== "string" || input.text.trim().length === 0) {
        throw new AdapterError("invalid_arguments", "Identifier discovery requires non-empty text.");
    }
    if (byteLength(input.text) > READABILITY_INPUT_LIMIT) {
        throw new AdapterError("input_too_large", "Identifier discovery text exceeded the 16 KiB UTF-8 input limit.");
    }
    return input;
}

function discoveryResult(value) {
    const normalized = normalize(value);
    const valid = isRecord(normalized)
        && Number.isSafeInteger(normalized.count)
        && normalized.count >= 0
        && typeof normalized.truncated === "boolean"
        && Array.isArray(normalized.identifiers)
        && normalized.count >= normalized.identifiers.length
        && normalized.identifiers.length <= 100
        && normalized.truncated === (normalized.count > normalized.identifiers.length)
        && normalized.identifiers.every((identifier) => isRecord(identifier)
            && IDENTIFIER_KINDS.includes(identifier.kind)
            && typeof identifier.normalized === "string")
        && (normalized.ambiguous === undefined || (Array.isArray(normalized.ambiguous)
            && normalized.ambiguous.length <= 100
            && normalized.ambiguous.every((identifier) => isRecord(identifier)
                && Array.isArray(identifier.candidates)
                && identifier.candidates.every((kind) => IDENTIFIER_KINDS.includes(kind))
                && typeof identifier.value === "string")));
    if (!valid) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid identifier discovery result.");
    }
    return normalized;
}

function fairResult(value) {
    const normalized = normalize(value);
    if (!isRecord(normalized) || !Array.isArray(normalized.findings) || normalized.findings.length !== 41 || !isRecord(normalized.profile)) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid FAIR assessment result.");
    }
    return normalized;
}

function identifierArguments(input) {
    validateKeys(input, ["kind", "value"], ["value"]);
    if (typeof input.value !== "string" || input.value.trim().length === 0) {
        throw new AdapterError("invalid_arguments", "Identifier inspection requires a non-empty value.");
    }
    if (input.kind !== undefined && (typeof input.kind !== "string" || !IDENTIFIER_KINDS.includes(input.kind))) {
        throw new AdapterError("invalid_arguments", "Unsupported persistent identifier kind.");
    }
    if (byteLength(input.value) > IDENTIFIER_INPUT_LIMIT) {
        throw new AdapterError("input_too_large", "Persistent identifier exceeded the 2 KiB UTF-8 input limit.");
    }
    return input;
}

function acreParseArguments(input) {
    validateKeys(input, ["content", "format"]);
    if (typeof input.content !== "string" || !PARSE_ACRE_FORMATS.includes(input.format)) {
        throw new AdapterError("invalid_arguments", "ACRE parsing requires content and a supported format.");
    }
    if (byteLength(input.content) > JSON_INPUT_LIMIT) {
        throw new AdapterError("input_too_large", "ACRE content exceeded the 256 KiB UTF-8 input limit.");
    }
    return input;
}
function acreParseResult(value) {
    const normalized = normalize(value);
    const schemaVersion = normalized?.schemaVersion ?? null;
    const validShape = isRecord(normalized)
        && typeof normalized.valid === "boolean"
        && Array.isArray(normalized.diagnostics)
        && (schemaVersion === null || typeof schemaVersion === "string")
        && Object.keys(normalized).every((key) => ["configuration", "diagnostics", "schemaVersion", "valid"].includes(key));
    const configuration = normalized?.valid === true ? normalized.configuration : undefined;
    const configurationShape = normalized?.valid === true
        ? typeof configuration === "string"
        : normalized?.configuration === undefined;
    if (!validShape || !configurationShape) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid ACRE parse result.");
    }
    return {
        ...(configuration === undefined ? {} : { configuration }),
        diagnostics: normalized.diagnostics.slice(0, DIAGNOSTIC_LIMIT).map((diagnostic) => normalize(diagnostic)),
        schemaVersion,
        valid: normalized.valid,
    };
}
function schemaExportArguments(input) {
    validateKeys(input, ["format", "schema"], ["schema"]);
    const { format = "json", schema } = input;
    if (!SCHEMA_SOURCES.includes(schema) || !SCHEMA_FORMATS.includes(format)) {
        throw new AdapterError("invalid_arguments", "Schema export requires a supported schema name and json or yaml as the format.");
    }
    return { format, schema };
}
function schemaExportResult(value, format, schema) {
    const result = normalize(value);
    if (!isRecord(result)
        || Object.keys(result).sort().join(",") !== "content,format,schema"
        || typeof result.content !== "string"
        || result.format !== format
        || result.schema !== schema) {
        throw new AdapterError("execution_failed", "ACORN returned an invalid schema result.");
    }
    // Indentation is a third of the largest schema, which would not fit the output limit with it.
    return format === "json" ? { ...result, content: JSON.stringify(JSON.parse(result.content)) } : result;
}
function metadataValidationArguments(input) {
    validateKeys(input, ["content", "format", "standard"]);
    if (typeof input.content !== "string" || !FORMATS.includes(input.format) || !metadataValidationStandards.includes(input.standard)) {
        throw new AdapterError("invalid_arguments", "Metadata validation requires content, a supported format, and a supported standard.");
    }
    if (byteLength(input.content) > JSON_INPUT_LIMIT) {
        throw new AdapterError("input_too_large", "Metadata content exceeded the 256 KiB UTF-8 input limit.");
    }
    return input;
}
function formatArguments(input) {
    validateKeys(input, ["content", "format", "fuzzy", "standard"], ["content", "format", "standard"]);
    const acre = input.standard === "application-configuration-research-enablement" && ["json", "jsonc", "toml", "yaml"].includes(input.format);
    const cff = input.standard === "citation-file-format" && ["cff", "json", "yaml"].includes(input.format);
    const datacite = input.standard === "datacite" && ["json", "yaml"].includes(input.format);
    const invenio = input.standard === "invenio" && ["json", "yaml"].includes(input.format);
    const dublinCore = input.standard === "dublin-core" && ["json", "json-ld", "rdf-xml", "turtle", "yaml"].includes(input.format);
    const rad = input.standard === "research-activity-data" && ["json", "jsonc", "markdown", "yaml", "zon"].includes(input.format);
    if (typeof input.content !== "string" || !(acre || cff || datacite || dublinCore || invenio || rad)
        || (input.fuzzy !== undefined && !["off", "relaxed", "strict"].includes(input.fuzzy))) {
        throw new AdapterError("invalid_arguments", "Formatting requires a supported ACRE, CFF, DataCite, Dublin Core, Invenio, or RAD syntax and vocabulary policy.");
    }
    if (byteLength(input.content) > JSON_INPUT_LIMIT) {
        throw new AdapterError("input_too_large", "Metadata content exceeded the 256 KiB UTF-8 input limit.");
    }
    return input;
}

function readabilityArguments(input) {
    validateKeys(input, ["metric", "text"]);
    if (typeof input.text !== "string" || input.text.trim().length === 0 || typeof input.metric !== "string") {
        throw new AdapterError("invalid_arguments", "Readability requires non-empty text and a supported metric.");
    }
    if (!READABILITY_METRICS.includes(input.metric)) {
        throw new AdapterError("invalid_arguments", "Unsupported readability metric.");
    }
    if (byteLength(input.text) > READABILITY_INPUT_LIMIT) {
        throw new AdapterError("input_too_large", "Readability text exceeded the 16 KiB UTF-8 input limit.");
    }
    return input;
}

function validationArguments(input) {
    validateKeys(input, ["fuzzy", "json"], ["json"]);
    if (typeof input.json !== "string") {
        throw new AdapterError("invalid_arguments", "Validation requires a JSON string.");
    }
    if (byteLength(input.json) > JSON_INPUT_LIMIT) {
        throw new AdapterError("input_too_large", "Research Activity JSON exceeded the 256 KiB UTF-8 input limit.");
    }
    if (input.fuzzy !== undefined && !["off", "relaxed", "strict"].includes(input.fuzzy)) {
        throw new AdapterError("invalid_arguments", "Unsupported vocabulary fuzzy mode.");
    }
    return input;
}

function settingsValidationArguments(input) {
    validateKeys(input, ["json"]);
    if (typeof input.json !== "string") {
        throw new AdapterError("invalid_arguments", "Settings validation requires a JSON string.");
    }
    if (byteLength(input.json) > JSON_INPUT_LIMIT) {
        throw new AdapterError("input_too_large", "Settings JSON exceeded the 256 KiB UTF-8 input limit.");
    }
    return input;
}

function defaultModelContext() {
    return typeof document === "object" ? document.modelContext : undefined;
}

/**
 * Create an ACORN WebMCP adapter around initialized WASM bindings.
 *
 * Importing this module has no registration or network side effects.
 */
export function createAcornWebMcpAdapter(bindings, options = {}) {
    if (
        typeof bindings?.assessFairMetadata !== "function"
        || typeof bindings?.checkReadability !== "function"
        || typeof bindings.compareBigO !== "function"
        || typeof bindings?.crosswalkMetadata !== "function"
        || typeof bindings?.diffContent !== "function"
        || typeof bindings?.discoverPersistentIdentifiers !== "function"
        || typeof bindings?.exportSchema !== "function"
        || typeof bindings?.formatMetadata !== "function"
        || typeof bindings?.inspectPersistentIdentifier !== "function"
        || typeof bindings?.parseAcreMetadata !== "function"
        || typeof bindings?.validateMetadataStandard !== "function"
        || typeof bindings?.validateResearchActivity !== "function"
        || typeof bindings?.validateWorkspaceSettings !== "function"
    ) {
        throw new TypeError("Initialized ACORN WASM bindings are required.");
    }
    if (options.onInvocation !== undefined && typeof options.onInvocation !== "function") {
        throw new TypeError("onInvocation must be a function when supplied.");
    }
    let active = false;
    let installation;
    const run = async (tool, signal, operation) => {
        if (active) {
            return failure("busy", "Another ACORN operation is already running.");
        }
        active = true;
        emit(options.onInvocation, { phase: "started", tool });
        let output;
        try {
            cancelled(signal);
            output = resultEnvelope(await operation());
            cancelled(signal);
        } catch (error) {
            output = error instanceof AdapterError
                ? failure(error.code, error.message)
                : failure("execution_failed", "ACORN could not complete the operation.");
        } finally {
            active = false;
        }
        emit(options.onInvocation, { output, phase: "finished", tool });
        return output;
    };
    const assessFairMetadata = (input, execution = {}) => run(FAIR_TOOL_NAME, execution.signal, () => {
        const { json, resource, standard } = assessFairArguments(input);
        return fairResult(bindings.assessFairMetadata(json, standard, resource));
    });
    const checkReadability = (input, execution = {}) => run(READABILITY_TOOL_NAME, execution.signal, () => {
        const { metric, text } = readabilityArguments(input);
        return readabilityResult(bindings.checkReadability(text, metric));
    });
    const compareBigO = (input, execution = {}) => run(BIG_O_TOOL_NAME, execution.signal, () => {
        const comparison = bigOArguments(input);
        let result;
        try {
            result = bigOResult(bindings.compareBigO(comparison));
        } catch (error) {
            throw bigOWasmError(error);
        }
        return result;
    });
    const crosswalkMetadata = (input, execution = {}) => run(CROSSWALK_TOOL_NAME, execution.signal, () => {
        const { contactJson, content, format, localIdentifier, source, target } = crosswalkArguments(input);
        return crosswalkResult(bindings.crosswalkMetadata(
            content,
            format,
            source,
            target,
            contactJson,
            localIdentifier,
        ));
    });
    const diffContent = (input, execution = {}) => run(DIFF_TOOL_NAME, execution.signal, () => {
        const { after, before, mode } = diffArguments(input);
        return diffResult(bindings.diffContent(before, after, mode));
    });
    const discoverPersistentIdentifiers = (input, execution = {}) => run(DISCOVERY_TOOL_NAME, execution.signal, () => {
        const { text } = discoveryArguments(input);
        return discoveryResult(bindings.discoverPersistentIdentifiers(text));
    });
    const exportSchema = (input, execution = {}) => run(SCHEMA_TOOL_NAME, execution.signal, () => {
        const { format, schema } = schemaExportArguments(input);
        return schemaExportResult(bindings.exportSchema(schema, format), format, schema);
    });
    const formatMetadata = (input, execution = {}) => run(FORMAT_TOOL_NAME, execution.signal, () => {
        const { content, format, fuzzy, standard } = formatArguments(input);
        let result;
        try {
            result = formatResult(bindings.formatMetadata(content, standard, format, fuzzy), format, standard);
        } catch (error) {
            if (typeof error === "string" && error.startsWith("Format output exceeds")) {
                throw new AdapterError("result_too_large", "The ACORN result exceeded the 256 KiB output limit.");
            }
            if (typeof error === "string") {
                throw new AdapterError("invalid_arguments", `Metadata could not be formatted as ${standard} ${format.toUpperCase()}.`);
            }
            throw error;
        }
        return result;
    });
    const inspectPersistentIdentifier = (input, execution = {}) => run(IDENTIFIER_TOOL_NAME, execution.signal, () => {
        const { kind, value } = identifierArguments(input);
        return identifierResult(bindings.inspectPersistentIdentifier(value, kind));
    });
    const parseAcreMetadata = (input, execution = {}) => run(PARSE_ACRE_TOOL_NAME, execution.signal, () => {
        const { content, format } = acreParseArguments(input);
        let result;
        try {
            result = acreParseResult(bindings.parseAcreMetadata(content, format));
        } catch (error) {
            if (typeof error === "string" && error.startsWith("unsupported-format:")) {
                throw new AdapterError("unsupported_format", error.slice("unsupported-format:".length).trim());
            }
            throw error;
        }
        return result;
    });
    const validateMetadataStandard = (input, execution = {}) => run(VALIDATE_METADATA_TOOL_NAME, execution.signal, () => {
        const { content, format, standard } = metadataValidationArguments(input);
        return validationResult(bindings.validateMetadataStandard(content, standard, format));
    });
    const validateResearchActivity = (input, execution = {}) => run(VALIDATION_TOOL_NAME, execution.signal, () => {
        const { fuzzy, json } = validationArguments(input);
        return validationResult(bindings.validateResearchActivity(json, fuzzy));
    });
    const validateWorkspaceSettings = (input, execution = {}) => run(VALIDATE_WORKSPACE_SETTINGS_TOOL_NAME, execution.signal, () => {
        const { json } = settingsValidationArguments(input);
        return validationResult(bindings.validateWorkspaceSettings(json));
    });
    const tools = [
        {
            annotations,
            description: "Assess supplied JSON metadata against ACORN's 41 portable RDA FAIR indicators.",
            execute: (input, execution) => assessFairMetadata(input, execution),
            inputSchema: fairInputSchema,
            name: FAIR_TOOL_NAME,
            title: "Assess FAIR metadata",
        },
        {
            annotations,
            description: "Assess supplied prose with an ACORN readability metric.",
            execute: (input, execution) => checkReadability(input, execution),
            inputSchema: readabilityInputSchema,
            name: READABILITY_TOOL_NAME,
            title: "Check readability",
        },
        {
            annotations,
            description: "Compare two supplied Big-O expressions under optional symbol-growth assumptions.",
            execute: (input, execution) => compareBigO(input, execution),
            inputSchema: bigOInputSchema,
            name: BIG_O_TOOL_NAME,
            title: "Compare Big-O expressions",
        },
        {
            annotations,
            description: "Convert supplied metadata through an existing typed, loss-aware ACORN crosswalk.",
            execute: (input, execution) => crosswalkMetadata(input, execution),
            inputSchema: crosswalkInputSchema,
            name: CROSSWALK_TOOL_NAME,
            title: "Crosswalk metadata",
        },
        {
            annotations,
            description: "Compare supplied content as a unified text diff or RFC 6902 JSON Patch.",
            execute: (input, execution) => diffContent(input, execution),
            inputSchema: diffInputSchema,
            name: DIFF_TOOL_NAME,
            title: "Diff content",
        },
        {
            annotations,
            description: "Discover and normalize persistent identifiers in supplied text without resolving them.",
            execute: (input, execution) => discoverPersistentIdentifiers(input, execution),
            inputSchema: discoveryInputSchema,
            name: DISCOVERY_TOOL_NAME,
            title: "Discover persistent identifiers",
        },
        {
            annotations,
            description: "Get the JSON Schema of a metadata standard that ACORN models, or of what its browser workspace keeps in local storage.",
            execute: (input, execution) => exportSchema(input, execution),
            inputSchema: schemaExportInputSchema,
            name: SCHEMA_TOOL_NAME,
            title: "Export schema",
        },
        {
            annotations,
            description: "Normalize supplied CFF, DataCite, Dublin Core, Invenio, ACRE, or Research Activity metadata in memory. JSONC comments are removed. Valid ACRE TOML is kept.",
            execute: (input, execution) => formatMetadata(input, execution),
            inputSchema: formatInputSchema,
            name: FORMAT_TOOL_NAME,
            title: "Format metadata",
        },
        {
            annotations,
            description: "Classify, validate, and normalize one supplied research identifier without resolving it.",
            execute: (input, execution) => inspectPersistentIdentifier(input, execution),
            inputSchema: identifierInputSchema,
            name: IDENTIFIER_TOOL_NAME,
            title: "Inspect persistent identifier",
        },
        {
            annotations,
            description: "Parse and validate a supplied ACRE document, returning canonical JSON only when it is valid.",
            execute: (input, execution) => parseAcreMetadata(input, execution),
            inputSchema: parseAcreInputSchema,
            name: PARSE_ACRE_TOOL_NAME,
            title: "Parse ACRE metadata",
        },
        {
            annotations,
            description: "Parse and validate supplied content against a portable metadata standard.",
            execute: (input, execution) => validateMetadataStandard(input, execution),
            inputSchema: metadataValidationInputSchema,
            name: VALIDATE_METADATA_TOOL_NAME,
            title: "Validate metadata standard",
        },
        {
            annotations,
            description: "Parse and validate supplied ACORN Research Activity JSON.",
            execute: (input, execution) => validateResearchActivity(input, execution),
            inputSchema: validationInputSchema,
            name: VALIDATION_TOOL_NAME,
            title: "Validate research activity",
        },
        {
            annotations,
            description: "Check a supplied ACORN settings file and name each value that cannot be imported. Nothing is imported or changed.",
            execute: (input, execution) => validateWorkspaceSettings(input, execution),
            inputSchema: settingsValidationInputSchema,
            name: VALIDATE_WORKSPACE_SETTINGS_TOOL_NAME,
            title: "Validate workspace settings",
        },
    ];
    const install = (modelContext = defaultModelContext()) => {
        if (installation !== undefined) {
            throw new Error("This ACORN WebMCP adapter is already installed.");
        }
        const controller = new AbortController();
        let disposed = false;
        let handle;
        const dispose = () => {
            if (!disposed) {
                disposed = true;
                controller.abort();
                if (installation === handle) {
                    installation = undefined;
                }
            }
        };
        const ready = (async () => {
            if (typeof modelContext?.registerTool !== "function") {
                return disposed ? "disposed" : "unsupported";
            }
            try {
                for (const tool of tools) {
                    await modelContext.registerTool(
                        tool,
                        { signal: controller.signal },
                    );
                    if (disposed) {
                        return "disposed";
                    }
                }
                return disposed ? "disposed" : "installed";
            } catch (error) {
                controller.abort();
                if (disposed) {
                    return "disposed";
                }
                installation = undefined;
                throw new Error("ACORN WebMCP tool registration failed.", { cause: error });
            }
        })();
        handle = Object.freeze({ dispose, ready });
        installation = handle;
        return handle;
    };
    return Object.freeze({
        assessFairMetadata,
        checkReadability,
        compareBigO,
        crosswalkMetadata,
        diffContent,
        discoverPersistentIdentifiers,
        exportSchema,
        formatMetadata,
        inspectPersistentIdentifier,
        install,
        parseAcreMetadata,
        tools: Object.freeze(tools.map(Object.freeze)),
        validateMetadataStandard,
        validateResearchActivity,
        validateWorkspaceSettings,
    });
}
