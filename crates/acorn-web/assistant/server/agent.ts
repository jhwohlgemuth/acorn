// Maps a model's proposed edits into contract proposal cards. The model never names a path, command or tool.
import type { Card, ChatRequest } from "./contract.ts";
import { proposalFits } from "./fixes.ts";

const field = (value: unknown, name: string): unknown =>
  typeof value === "object" && value !== null
    ? (value as Record<string, unknown>)[name]
    : undefined;
const text = (value: unknown, min: number, max: number): string | null =>
  typeof value === "string" && [...value].length >= min && [...value].length <= max ? value : null;

/** Proposal cards from `{proposals: [{summary, diagnostic?, edits: [{expected, replacement}]}]}`, keeping only those that apply. */
export const modelProposals = (object: unknown, request: ChatRequest): Card[] => {
  const source = request.source;
  const sent = source?.validation?.diagnostics.length ?? 0;
  const items = Array.isArray(field(object, "proposals"))
    ? (field(object, "proposals") as unknown[]).slice(0, 4)
    : [];
  const cards = items.flatMap((item, index): Card[] => {
    const summary = text(field(item, "summary"), 1, 512);
    const diagnostic = field(item, "diagnostic");
    const raw = field(item, "edits");
    const edits =
      Array.isArray(raw) && raw.length >= 1 && raw.length <= 8
        ? raw.map((edit) => ({
            expected: text(field(edit, "expected"), 1, 4096),
            replacement: text(field(edit, "replacement"), 0, 4096),
          }))
        : [];
    const valid =
      edits.length > 0 &&
      edits.every((edit) => edit.expected !== null && edit.replacement !== null);
    const linked =
      Number.isSafeInteger(diagnostic) &&
      (diagnostic as number) >= 0 &&
      (diagnostic as number) < sent
        ? { diagnostic: diagnostic as number }
        : {};
    return source && summary && valid
      ? [
          {
            kind: "proposal",
            id: `proposal-${index + 1}`,
            summary,
            fingerprint: source.fingerprint,
            ...linked,
            edits: edits as { expected: string; replacement: string }[],
          },
        ]
      : [];
  });
  return cards.filter((card) => proposalFits(card, request));
};
