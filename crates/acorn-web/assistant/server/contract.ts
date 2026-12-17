// Version 1 wire contract checks. See ../contract.md and ../bridge.schema.json.
export const BODY_LIMIT = 163_840;
export const MESSAGE_BYTES = 8_192;
export const TURNS_BYTES = 24_576;
export const SOURCE_BYTES = 122_880;
export const MAX_TURNS = 18;
export const MAX_DIAGNOSTICS = 50;
export const MAX_REFERENCES = 16;
export const MAX_CARDS = 8;
export const REPLY_TEXT = 16_384;

export type Provider = "fixture" | "openai-compatible";
export type Grounding = "diagnostic" | "general" | "unsupported";
export type Diagnostic = {
  category: string;
  kind: string;
  severity: string;
  code: string | null;
  path: string | null;
  message: string;
};
export type Validation = {
  valid: boolean;
  diagnostic_count: number;
  truncated: boolean;
  diagnostics: Diagnostic[];
};
export type Source = {
  label: string;
  format: string;
  content: string;
  fingerprint: string;
  validation?: Validation;
};
export type Turn = { role: "user" | "assistant"; text: string };
export type ChatRequest = { message: string; turns: Turn[]; source?: Source };
export type Edit = { expected: string; replacement: string };
export type Card =
  | { kind: "finding"; diagnostic: number }
  | {
      kind: "proposal";
      id: string;
      summary: string;
      fingerprint: string;
      diagnostic?: number;
      edits: Edit[];
    };
export type Answer = {
  text: string;
  grounding: Grounding;
  references: { diagnostic: number }[];
  cards: Card[];
};
export type ChatReply = Answer & { provenance: { provider: Provider; model: string } };

const CATEGORIES = new Set([
  "schema",
  "link",
  "prose",
  "quality",
  "compute",
  "fair",
  "readability",
  "crosswalk",
]);
const FORMATS = new Set(["json", "jsonc", "yaml", "markdown", "zon", "other"]);
const FINGERPRINT = /^sha256:[0-9a-f]{64}$/;
const KINDS = new Set(["parse", "validation"]);
const SEVERITIES = new Set(["error", "warning", "info", "suggestion"]);

const bytes = (value: unknown): number => Buffer.byteLength(JSON.stringify(value), "utf8");
const chars = (value: string): number => [...value].length;
const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);
const onlyKeys = (value: Record<string, unknown>, allowed: string[], required: string[]): boolean =>
  Object.keys(value).every((key) => allowed.includes(key)) &&
  required.every((key) => Object.hasOwn(value, key));
const text = (value: unknown, min: number, max: number): value is string =>
  typeof value === "string" && chars(value) >= min && chars(value) <= max;
const nullableText = (value: unknown, max: number): boolean =>
  value === null || text(value, 0, max);
const count = (value: unknown): value is number =>
  Number.isSafeInteger(value) && (value as number) >= 0;

const diagnostic = (value: unknown): boolean =>
  isObject(value) &&
  onlyKeys(
    value,
    ["category", "kind", "severity", "code", "path", "message"],
    ["category", "kind", "severity", "code", "path", "message"],
  ) &&
  CATEGORIES.has(value.category as string) &&
  KINDS.has(value.kind as string) &&
  SEVERITIES.has(value.severity as string) &&
  nullableText(value.code, 128) &&
  nullableText(value.path, 512) &&
  text(value.message, 1, 1024);

const validation = (value: unknown): boolean =>
  isObject(value) &&
  onlyKeys(
    value,
    ["valid", "diagnostic_count", "truncated", "diagnostics"],
    ["valid", "diagnostic_count", "truncated", "diagnostics"],
  ) &&
  typeof value.valid === "boolean" &&
  count(value.diagnostic_count) &&
  typeof value.truncated === "boolean" &&
  Array.isArray(value.diagnostics) &&
  value.diagnostics.length <= MAX_DIAGNOSTICS &&
  value.diagnostics.length <= value.diagnostic_count &&
  value.diagnostics.every(diagnostic);

const source = (value: unknown): boolean =>
  isObject(value) &&
  onlyKeys(
    value,
    ["label", "format", "content", "fingerprint", "validation"],
    ["label", "format", "content", "fingerprint"],
  ) &&
  text(value.label, 1, 256) &&
  FORMATS.has(value.format as string) &&
  typeof value.content === "string" &&
  typeof value.fingerprint === "string" &&
  FINGERPRINT.test(value.fingerprint) &&
  (value.validation === undefined || validation(value.validation)) &&
  bytes(value) <= SOURCE_BYTES;

const turn = (value: unknown): boolean =>
  isObject(value) &&
  onlyKeys(value, ["role", "text"], ["role", "text"]) &&
  ((value.role === "user" && text(value.text, 1, 8192)) ||
    (value.role === "assistant" && text(value.text, 1, REPLY_TEXT)));

/** Returns the request when it meets every version 1 limit, otherwise null. */
export const parseChatRequest = (value: unknown): ChatRequest | null => {
  const valid =
    isObject(value) &&
    onlyKeys(value, ["message", "turns", "source"], ["message", "turns"]) &&
    text(value.message, 1, 8192) &&
    /\S/u.test(value.message) &&
    Buffer.byteLength(value.message, "utf8") <= MESSAGE_BYTES &&
    Array.isArray(value.turns) &&
    value.turns.length <= MAX_TURNS &&
    value.turns.every(turn) &&
    bytes(value.turns) <= TURNS_BYTES &&
    (value.source === undefined || source(value.source));
  return valid ? (value as ChatRequest) : null;
};

/** Number of diagnostics the browser sent, which bounds every reference index. */
export const diagnosticCount = (request: ChatRequest): number =>
  request.source?.validation?.diagnostics.length ?? 0;

/** Checks a provider answer against the request so the browser never gets an index it cannot resolve. */
export const answerFits = (answer: Answer, request: ChatRequest): boolean => {
  const limit = diagnosticCount(request);
  const index = (value: number | undefined): boolean =>
    value === undefined || (Number.isSafeInteger(value) && value >= 0 && value < limit);
  const ids = answer.cards.flatMap((card) => (card.kind === "proposal" ? [card.id] : []));
  return (
    text(answer.text, 1, REPLY_TEXT) &&
    answer.references.length <= MAX_REFERENCES &&
    answer.cards.length <= MAX_CARDS &&
    answer.references.every((reference) => index(reference.diagnostic)) &&
    answer.cards.every((card) => index(card.diagnostic)) &&
    (answer.grounding !== "diagnostic" || answer.references.length > 0) &&
    new Set(ids).size === ids.length
  );
};
