// Nonexecuting fix proposals: every proposal card is checked against the exact source text that was sent.
import type { Answer, Card, ChatRequest, Edit } from "./contract.ts";

const occurrences = (text: string, part: string): number => text.split(part).length - 1;

/** Applies edits in order; each `expected` must occur exactly once in the text at that point. Returns null otherwise. */
export const applyEdits = (content: string, edits: Edit[]): string | null =>
  edits.reduce<string | null>(
    (text, edit) =>
      text !== null && occurrences(text, edit.expected) === 1
        ? text.replace(edit.expected, () => edit.replacement)
        : null,
    content,
  );

/** Whether a proposal applies cleanly to the sent source and changes it. */
export const proposalFits = (card: Card, request: ChatRequest): boolean => {
  const source = request.source;
  const applied =
    card.kind === "proposal" && source ? applyEdits(source.content, card.edits) : null;
  return (
    card.kind !== "proposal" ||
    (source !== undefined &&
      source.format !== "other" &&
      card.fingerprint === source.fingerprint &&
      applied !== null &&
      applied !== source.content)
  );
};

/** Drops proposal cards that do not apply to the sent source. Nothing is ever applied on the service. */
export const checkProposals = (answer: Answer, request: ChatRequest): Answer => ({
  ...answer,
  cards: answer.cards.filter((card) => proposalFits(card, request)),
});
