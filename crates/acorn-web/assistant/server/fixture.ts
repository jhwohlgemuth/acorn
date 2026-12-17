// Deterministic fixture provider described in ../contract.md#fixture-provider.
import type { Answer, ChatRequest } from "./contract.ts";

export const SLOW_MS = 5_000;
const EXAMPLE = '"title": 1';

const wait = (ms: number, signal: AbortSignal): Promise<void> =>
  new Promise((resolve, reject) => {
    const timer = setTimeout(resolve, ms);
    signal.addEventListener(
      "abort",
      () => {
        clearTimeout(timer);
        reject(signal.reason);
      },
      { once: true },
    );
  });

const general = (): Answer => ({
  text: "Fixture general reply.",
  grounding: "general",
  references: [],
  cards: [],
});
const unsupported = (): Answer => ({
  text: "Fixture cannot answer this request.",
  grounding: "unsupported",
  references: [],
  cards: [],
});

const finding = (request: ChatRequest): Answer =>
  (request.source?.validation?.diagnostics.length ?? 0) > 0
    ? {
        text: "Fixture finding reply about diagnostic 0.",
        grounding: "diagnostic",
        references: [{ diagnostic: 0 }],
        cards: [{ kind: "finding", diagnostic: 0 }],
      }
    : unsupported();

const TITLE = /"title":\s*"([^"\\\n]{1,200})"/u;

/** The contract example edit, or a deterministic title revision that ACORN can revalidate. */
const proposal = (request: ChatRequest): Answer => {
  const source = request.source;
  const title = source ? TITLE.exec(source.content) : null;
  const edit = source?.content.includes(EXAMPLE)
    ? { expected: EXAMPLE, replacement: '"title": "1"' }
    : title
      ? { expected: title[0], replacement: `"title": "${title[1]} (reviewed)"` }
      : null;
  const grounded = (source?.validation?.diagnostics.length ?? 0) > 0;
  return source && edit
    ? {
        text: "Fixture proposal reply.",
        grounding: grounded ? "diagnostic" : "general",
        references: grounded ? [{ diagnostic: 0 }] : [],
        cards: [
          {
            kind: "proposal",
            id: "fixture-title-string",
            summary: "Make the title a string.",
            fingerprint: source.fingerprint,
            ...(grounded ? { diagnostic: 0 } : {}),
            edits: [edit],
          },
        ],
      }
    : unsupported();
};

export class ProviderError extends Error {}

/** Answers from the message prefix alone, without network access. */
export const fixtureAnswer = async (request: ChatRequest, signal: AbortSignal): Promise<Answer> => {
  const message = request.message.trimStart();
  const prefix = (name: string): boolean => message.startsWith(`fixture:${name}`);
  if (prefix("slow")) await wait(SLOW_MS, signal);
  if (prefix("timeout")) await wait(2 ** 31 - 1, signal);
  if (prefix("provider-error")) throw new ProviderError("fixture provider error");
  return prefix("general") || prefix("slow")
    ? general()
    : prefix("finding")
      ? finding(request)
      : prefix("proposal")
        ? proposal(request)
        : unsupported();
};
