// @acorn-exec-v0.2.0
// Oakley's own conversation, followed by a request to check the last answer. `oakley` holds Oakley's instructions.
fn evaluate(context) {
    let data = context.data;
    `${data.oakley}

${data.documents}

Earlier turns:
Person: ${data.question}

You:
${data.answer}

The person's question:
Check your answer. Compare each statement in it with the documents above.

For this reply only, use this form instead of the one in your instructions. Reply with one JSON object and nothing around it:
{"remarks": [{"quote": the wrong part of your answer, copied exactly, "verdict": "contradicted" | "unsupported", "reason": one short sentence, "evidence": the part of a document that shows it, copied exactly, or an empty string}]}
Return at most 16 remarks. When every statement is right, reply with {"remarks": []}.`
}
