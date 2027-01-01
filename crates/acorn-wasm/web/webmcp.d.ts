export type BigODominance = "equivalent" | "incomparable" | "left" | "right" | "undetermined";
export type CrosswalkSource = "datacite" | "dublin-core" | "raid" | "research-activity-data";
export type CrosswalkTarget = "datacite" | "dublin-core" | "raid" | "research-activity-data";
export type DiffMode = "json-patch" | "unified";
export type ErrorCode =
    | "busy"
    | "cancelled"
    | "execution_failed"
    | "input_too_large"
    | "invalid_arguments"
    | "result_too_large"
    | "unsupported_format";
export type IdentifierInspectionStatus = "ambiguous" | "invalid" | "valid";
export type IdentifierKind = "ark" | "arxiv" | "doi" | "handle" | "isbn" | "isni" | "orcid" | "patent" | "raid" | "ror" | "rrid" | "swhid" | "urn";
export type InstallationStatus = "disposed" | "installed" | "unsupported";
export type AcreFormat = "json" | "jsonc" | "ron" | "toml" | "yaml";
export type MetadataFormat = "cff" | "json" | "jsonc" | "json-ld" | "markdown" | "rdf-xml" | "text" | "toml" | "turtle" | "yaml" | "zon";
export type MetadataStandard =
    | "citation-file-format"
    | "ckan"
    | "datacite"
    | "dublin-core"
    | "document"
    | "invenio"
    | "kitfile"
    | "modelkit"
    | "raid"
    | "research-activity-data"
    | "text";
export type ReadabilityMetric = "ari" | "cli" | "fkgl" | "fres" | "gfi" | "lix" | "smog";
export type SymbolGrowth = "fixed-log-base" | "fixed-positive" | "growing" | "shrinking-positive";
export type SchemaFormat = "json" | "yaml";
export type SchemaSource =
    | "application-configuration-research-enablement"
    | "browser-storage"
    | "citation-file-format"
    | "ckan"
    | "czml"
    | "datacite"
    | "dcat"
    | "document"
    | "dublin-core"
    | "huwise"
    | "invenio"
    | "kitfile"
    | "modelkit"
    | "raid"
    | "research-activity-data"
    | "text";
export type ToolName =
    | "acorn_assess_fair_metadata"
    | "acorn_check_readability"
    | "acorn_compare_big_o"
    | "acorn_crosswalk_metadata"
    | "acorn_diff_content"
    | "acorn_discover_persistent_identifiers"
    | "acorn_export_schema"
    | "acorn_format_metadata"
    | "acorn_inspect_persistent_identifier"
    | "acorn_parse_acre_metadata"
    | "acorn_validate_metadata_standard"
    | "acorn_validate_research_activity"
    | "acorn_validate_workspace_settings";
export type ToolResult<T> = { ok: true; result: T } | { error: { code: ErrorCode; message: string }; ok: false };

export interface BigOComparisonInput {
    assumptions?: Record<string, SymbolGrowth>;
    left: string;
    right: string;
}

export interface BigOComparisonOutput {
    assumptions: Record<string, SymbolGrowth>;
    dominance: BigODominance;
    left: string;
    right: string;
}

export interface ContentDiffJsonPatchResult {
    changed: boolean;
    mode: "json-patch";
    operations: unknown[];
}

export interface ContentDiffUnifiedResult {
    changed: boolean;
    diff: string;
    mode: "unified";
}

export type ContentDiffResult = ContentDiffJsonPatchResult | ContentDiffUnifiedResult;

export interface CrosswalkInput {
    contact?: Record<string, unknown>;
    content: string;
    format: MetadataFormat;
    localIdentifier?: string;
    source: CrosswalkSource;
    target: CrosswalkTarget;
}

export interface CrosswalkResult {
    content: string;
    format: "json";
    source: CrosswalkSource;
    target: CrosswalkTarget;
    warnings: CrosswalkWarning[];
}

export interface CrosswalkWarning {
    details: string | null;
    field: string;
    from: string;
    lossType: string;
    to: string;
}

export interface Diagnostic {
    category: "schema" | "link" | "prose" | "quality" | "compute" | "fair" | "readability" | "crosswalk";
    code: string | null;
    kind: "parse" | "validation";
    message: string;
    params: Record<string, unknown>;
    path: string | null;
    severity: "error" | "info" | "suggestion" | "warning";
}

export interface AmbiguousIdentifier {
    candidates: IdentifierKind[];
    value: string;
}

export interface DiscoveredIdentifier {
    kind: IdentifierKind;
    normalized: string;
}

export interface FairAssessmentResult {
    findings: Array<Record<string, unknown>>;
    profile: Record<string, unknown>;
}
export interface FormatMetadataInput {
    content: string;
    format: "cff" | "json" | "json-ld" | "jsonc" | "markdown" | "rdf-xml" | "toml" | "turtle" | "yaml" | "zon";
    fuzzy?: "off" | "relaxed" | "strict";
    standard: "application-configuration-research-enablement" | "citation-file-format" | "datacite" | "dublin-core" | "invenio" | "research-activity-data";
}

export interface FormatMetadataResult {
    changed: boolean;
    content: string;
    format: "cff" | "json" | "json-ld" | "jsonc" | "markdown" | "rdf-xml" | "toml" | "turtle" | "yaml" | "zon";
    standard: "application-configuration-research-enablement" | "citation-file-format" | "datacite" | "dublin-core" | "invenio" | "research-activity-data";
    vocabularyFuzzy: "off" | "relaxed" | "strict";
}

export interface IdentifierDiscoveryResult {
    /** Unlabeled values valid as both ISNI and ORCID; omitted by older ACORN builds. */
    ambiguous?: AmbiguousIdentifier[];
    count: number;
    identifiers: DiscoveredIdentifier[];
    truncated: boolean;
}

export interface IdentifierInspectionResult {
    candidates: IdentifierKind[];
    kind: IdentifierKind | null;
    normalized: string | null;
    status: IdentifierInspectionStatus;
}

export interface ParseAcreMetadata {
    configuration?: string;
    diagnostics: Diagnostic[];
    schemaVersion: string | null;
    valid: boolean;
}

export interface ReadabilityCheck {
    category: string;
    message: string;
    metric: string;
    score: number;
    severity: string;
    success: boolean;
    threshold: number;
    uri?: string | null;
}

export interface ReadabilityResult {
    checks: ReadabilityCheck[];
    summary: string[][];
}

export interface ValidationResult {
    diagnosticCount: number;
    diagnostics: Diagnostic[];
    truncated: boolean;
    valid: boolean;
    vocabularyFuzzy?: "off" | "relaxed" | "strict";
}

export interface ExecutionOptions {
    signal?: AbortSignal;
}

export interface InvocationEvent {
    output?: ToolResult<
        BigOComparisonOutput
        | ContentDiffResult
        | CrosswalkResult
        | FairAssessmentResult
        | FormatMetadataResult
        | IdentifierDiscoveryResult
        | IdentifierInspectionResult
        | ParseAcreMetadata
        | ReadabilityResult
        | ValidationResult
    >;
    phase: "finished" | "started";
    tool: ToolName;
}

export interface SchemaExportResult {
    content: string;
    format: SchemaFormat;
    schema: SchemaSource;
}

export interface AcornBindings {
    assessFairMetadata(json: string, standard: string, resource?: string): unknown;
    checkReadability(text: string, metric: string): unknown;
    compareBigO(input: BigOComparisonInput): unknown;
    crosswalkMetadata(
        content: string,
        format: string,
        source: string,
        target: string,
        contactJson?: string,
        localIdentifier?: string,
    ): unknown;
    diffContent(before: string, after: string, mode: string): unknown;
    discoverPersistentIdentifiers(text: string): unknown;
    exportSchema(schema: string, format?: string): unknown;
    formatMetadata(content: string, standard: string, format: string, fuzzy?: "off" | "relaxed" | "strict"): unknown;
    inspectPersistentIdentifier(value: string, kind?: string): unknown;
    parseAcreMetadata(content: string, format: AcreFormat): unknown;
    validateMetadataStandard(content: string, standard: string, format: string): unknown;
    validateResearchActivity(json: string, fuzzy?: "off" | "relaxed" | "strict"): unknown;
    validateWorkspaceSettings(json: string): unknown;
}

export interface ModelContextTool {
    annotations: {
        consequentialHint: boolean;
        readOnlyHint: boolean;
        untrustedContentHint: boolean;
    };
    description: string;
    execute(input: object, options: ExecutionOptions): Promise<unknown>;
    inputSchema: object;
    name: string;
    title: string;
}

export interface ModelContext {
    registerTool(tool: ModelContextTool, options?: { signal?: AbortSignal }): Promise<void>;
}

export interface WebMcpInstallation {
    dispose(): void;
    ready: Promise<InstallationStatus>;
}

export interface AcornWebMcpAdapter {
    assessFairMetadata(
        input: { json: string; resource?: string; standard: MetadataStandard },
        options?: ExecutionOptions,
    ): Promise<ToolResult<FairAssessmentResult>>;
    checkReadability(
        input: { metric: ReadabilityMetric; text: string },
        options?: ExecutionOptions,
    ): Promise<ToolResult<ReadabilityResult>>;
    compareBigO(
        input: BigOComparisonInput,
        options?: ExecutionOptions,
    ): Promise<ToolResult<BigOComparisonOutput>>;
    crosswalkMetadata(input: CrosswalkInput, options?: ExecutionOptions): Promise<ToolResult<CrosswalkResult>>;
    diffContent(
        input: { after: string; before: string; mode: DiffMode },
        options?: ExecutionOptions,
    ): Promise<ToolResult<ContentDiffResult>>;
    discoverPersistentIdentifiers(
        input: { text: string },
        options?: ExecutionOptions,
    ): Promise<ToolResult<IdentifierDiscoveryResult>>;
    /** Describes a metadata standard, or browser-storage, as JSON Schema. `format` defaults to json. */
    exportSchema(
        input: { format?: SchemaFormat; schema: SchemaSource },
        options?: ExecutionOptions,
    ): Promise<ToolResult<SchemaExportResult>>;
    formatMetadata(input: FormatMetadataInput, options?: ExecutionOptions): Promise<ToolResult<FormatMetadataResult>>;
    inspectPersistentIdentifier(
        input: { kind?: IdentifierKind; value: string },
        options?: ExecutionOptions,
    ): Promise<ToolResult<IdentifierInspectionResult>>;
    install(modelContext?: ModelContext): WebMcpInstallation;
    parseAcreMetadata(
        input: { content: string; format: AcreFormat },
        options?: ExecutionOptions,
    ): Promise<ToolResult<ParseAcreMetadata>>;
    /** Every tool that `install` registers, for a caller that runs them itself. */
    readonly tools: readonly ModelContextTool[];
    validateMetadataStandard(
        input: { content: string; format: MetadataFormat; standard: MetadataStandard | "acre" | "application-configuration-research-enablement" },
        options?: ExecutionOptions,
    ): Promise<ToolResult<ValidationResult>>;
    validateResearchActivity(
        input: { fuzzy?: "off" | "relaxed" | "strict"; json: string },
        options?: ExecutionOptions,
    ): Promise<ToolResult<ValidationResult>>;
    /** Checks a settings file without importing it. Unknown values are warnings and leave the file valid. */
    validateWorkspaceSettings(input: { json: string }, options?: ExecutionOptions): Promise<ToolResult<ValidationResult>>;
}

/** Create a side-effect-free adapter around initialized ACORN WASM bindings. */
export function createAcornWebMcpAdapter(
    bindings: AcornBindings,
    options?: { onInvocation?: (event: InvocationEvent) => void },
): AcornWebMcpAdapter;
