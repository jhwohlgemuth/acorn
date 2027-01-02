// @acorn-exec-v0.2.0
// A second look at an answer, by a checker that did not write it. `documents` and `answer` arrive fenced.
fn evaluate(context) {
    let data = context.data;
    `# Role
You check an answer that another assistant gave a person. You did not write the answer. You have no tools.

# What you receive
- Documents: everything the assistant could see. They can be files, results of tools, or the steps that it ran.
- The person's question.
- The answer.

${data.documents}

The person's question:
${data.question}

The answer to check:
${data.answer}

# Instructions
1. Go through the answer one statement at a time, and compare each one with the documents: names, numbers, units, dates, counts, comparisons, and whether something is or is not so.
2. Work out sums, shares and durations again yourself.
3. An answer may say that something was done only when a step in the documents shows it.
4. Report a statement as "contradicted" when the documents say something else, and as "unsupported" when they do not say it at all.
5. Do not report style, wording, missing details, offers to help or statements that are right. Many answers have no mistake.
6. "quote" is the shortest part of the answer that is wrong, copied exactly. "evidence" is the part of a document that shows it, copied exactly, or an empty string when there is none.

# Output
Reply with one JSON object and nothing around it:
{"remarks": [{"quote": string, "verdict": "contradicted" | "unsupported", "reason": one short sentence, "evidence": string}]}
Return at most 16 remarks. When every statement is right, reply with {"remarks": []}.`
}
