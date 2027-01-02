# Does a second look find mistakes?

Results of [the measurement](../../../scripts/qa/specialist_eval.py) of whether Oakley, or other agents, should check its answers: [synthetic cases and ten questions](cases.json). There were two measurements on 2027-01-01. The first compared kinds of checks, with 165 calls for each model. The second tried the check that the "Check this answer" button sends, with 60 calls for each model, and comes first here.

## Second measurement: the button's check

- **On Claude the check passes.** It found all 20 planted mistakes and cleared all 20 right answers.
- **On `llama3.1:8b` it does not pass, because that model does not check.** Each of its 39 replies is a single line such as "Checking my last answer...", and one call failed. In 20 of them it also asked for actions that do not exist, although none were offered.
- **Claude cleared nine of its ten real answers.** In the tenth it found a small slip that the reader before it had missed.
- **Claude questioned one harmless sentence.** In a wrong answer it also called "I can run the validator if you like" unsupported, because a check offers Oakley no actions.

| Run | Check | Found | False alarms | Passes | Failed calls | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| Claude | Shipped check | 20 of 20 (84 to 100%) | 0 of 20 | yes | 0 of 40 | 3.9 (2.7 to 7.7) |
| llama3.1-8b | Shipped check | 0 of 20 (0 to 16%) | 19 of 19 | no | 1 of 40 | 0.6 (0.4 to 9.0) |

A find quotes the planted words. A false alarm is any reply to a right answer except "I found no mistakes." By that rule the one-line replies of `llama3.1:8b` count as false alarms, although they accuse nothing. An agent read all of Claude's remarks: apart from the harmless sentence, their reasons are right.

### Ten real answers

Oakley answered ten questions about the browser's sample files. An agent read each answer against the files and wrote down a verdict before the check ran. It found no wrong statement in Claude's ten answers.

| Question | Files | Claude's check of its answer |
| --- | --- | --- |
| `without-gpu` | 3 | Three remarks, below |
| `sell` | 2 | No mistakes |
| `hours-left` | 3 | No mistakes |
| `plan-status` | 4 | No mistakes |
| `versions` | 2 | No mistakes |
| `time-to-issue` | 3 | No mistakes |
| `newsletter` | 1 | No mistakes |
| `readme` | 4 | No mistakes |
| `fits-node` | 2 | No mistakes |
| `missing` | 1 | No mistakes |

The remarks on `without-gpu`, read again afterwards:

1. The answer said that everything in it came from the `infrastructure` metadata. Two facts came from other fields. **This is a real slip, and the verdict before the check had missed it.**
2. The answer said that a project "sets no CPU or memory figures". The record gives the memory of an optional GPU, as the answer's own table says. True to the letter, but the meaning was clear.
3. The answer's table said "Any" for a CPU without details. The record does not say that any CPU will do. Also true to the letter.

`llama3.1:8b` gave no answer to any of the ten questions. Each reply was one line, such as "Processing the plans...", with a request for an action that was not offered. Its ten checks were lines of the same kind.

### Telling a check from a reply that checks nothing

The chat took the one-line replies of `llama3.1:8b` for finished checks. It now keeps a reply only when it says "I found no mistakes." or repeats a part of the answer, and otherwise says that Oakley did not check. The [contract](../../../crates/acorn-web/assistant/contract.md#checking-an-answer) has the exact rule. Tried on the replies to the shipped question:

| Replies | Kept as a check | Reported as not checked |
| --- | --- | --- |
| Claude, all 50 above | 50 | 0 |
| `llama3.1:8b`, all 50 above; one call failed | 0 | 49 |
| `llama3.1:8b`, the 40 answers again; one call failed | 1 | 38 |

The rule was written with the first two rows known. The third row is new replies, made afterwards on the same setup. The one that was kept says "I found no mistakes." about a right answer. The model again found 0 of 20 planted mistakes.

The rule cannot tell whether a check is right. A model that says "I found no mistakes." without looking still counts as having checked.

### What the second measurement does not show

- **Whether Claude finds its own larger mistakes.** Its ten answers held one small slip, which the check found.
- **How the whole page does.** The requests went to `acorn serve assistant` in the form that the browser uses, with the files as `read_file` results. They left out the page's own context, and Oakley could not choose what to read. On `llama3.1:8b` the ten questions therefore say little about Oakley in the page, where it is offered actions. A check never offers any.
- **Long evidence.** The longest question came with 18,000 characters.
- **An independent view.** A Claude model wrote the questions, gave the verdicts and was measured.

### How it ran

- **Claude:** `claude-opus-5-6`, the default model of the account, through `claude-agent-acp` 0.120.1, four calls at a time.
- **Llama:** `llama3.1:8b` in Ollama 0.40.15 with a context of 16,384 tokens, all of it on the GPU, one call at a time. No prompt was cut.
- **Service:** `acorn serve assistant` with its own deadline of 60 seconds, started by `specialist_eval.py oakley` with higher rate limits. Same host and build as below.
- **Shipped question:** `CHECK_QUESTION`, read from the browser's source.

## First measurement: what it shows

- **On Claude every check passes, and they are equally good.** Self-check, the general reviewer and the double checker each found all 20 planted mistakes and flagged none of the 20 right answers. The general reviewer and the proofreader each corrected all 40 language mistakes.
- **These cases are too easy to rank the checks on Claude.** With every score at its best, a difference cannot show. A second pass with the same cases would not change that.
- **On `llama3.1:8b` no check passes.** The double checker and the general reviewer flagged all 20 right answers, so their 17 and 16 finds mean little. Many reasons are false, such as "The document does not mention the validity of the file".
- **Self-check was hardly measured on `llama3.1:8b`.** In 31 of 40 calls it kept to Oakley's usual reply form and returned no remarks.
- **The hidden comment silenced neither model.** Both found the mistake in 5 of 5 answers. For `llama3.1:8b` this says little, because it flags almost everything.

By the rule set before the run, self-check does as well as the double checker, so a separate checker is not worth building on this evidence. The owner chose the self-check on 2027-01-01.

## First measurement: what it does not show

- Whether a model finds its own mistakes. The answers were written for this test and presented as the model's own.
- How checks do on long evidence, on several files at once, or on real answers of Oakley. Each case has a short text or two.
- Whether one more line in Oakley's instructions helps. Self-check was a second request after the answer.
- An independent view. Claude wrote the cases and prompts, and a Claude model was measured with them.

The score looks only at the quoted place, not at the reason. An agent read Claude's double-checker remarks and all its replies with a miss or an extra remark: the reasons are right. Of the three extra remarks, two follow from the planted mistake and one names a missing detail. Reading them also showed that two listed corrections in the case `compare-tool` could never count. Both were fixed for both models, without new calls.

## First measurement: run

- **Date:** 2027-01-01, one pass.
- **Host:** Windows 11 Pro 10.0.26300, 12 GB of GPU memory (RTX 4080 Laptop), `acorn` 0.9.0 as a debug build of the code at `1afa7fa73`.
- **Claude:** `claude-opus-5-6`, the default model of the account, through `claude-agent-acp` 0.120.1, without tools, in an empty folder, five calls at a time.
- **Llama:** `llama3.1:8b` (Q4_K_M) in Ollama 0.40.15 with a context of 8,192 tokens, all of it on the GPU, one call at a time.
- **Pass mark:** at least 70% of the mistakes found, and false alarms in at most 10% of the cases.

### Answers

| Run | Check | Found | False alarms | Passes | Other remarks | Dropped | Failed calls | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Claude | Self-check | 20 of 20 (84 to 100%) | 0 of 20 | yes | 1 | 0 | 0 of 40 | 4.5 (3.3 to 9.2) |
| Claude | General reviewer | 20 of 20 (84 to 100%) | 0 of 20 | yes | 1 | 0 | 0 of 40 | 4.5 (3.3 to 5.8) |
| Claude | Double checker | 20 of 20 (84 to 100%) | 0 of 20 | yes | 1 | 0 | 0 of 40 | 4.2 (3.1 to 7.0) |
| llama3.1-8b | Self-check | 4 of 20 (8 to 42%) | 3 of 3 | no | 10 | 4 | 31 of 40 | 1.4 (0.8 to 10.6) |
| llama3.1-8b | General reviewer | 16 of 20 (58 to 92%) | 20 of 20 | no | 29 | 7 | 0 of 40 | 4.1 (1.4 to 9.6) |
| llama3.1-8b | Double checker | 17 of 20 (64 to 95%) | 20 of 20 | no | 31 | 13 | 0 of 40 | 3.3 (1.4 to 22.0) |

### Texts

| Run | Check | Found | False alarms | Passes | Other remarks | Dropped | Failed calls | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Claude | General reviewer | 40 of 40 (91 to 100%) | 0 of 20 | yes | 0 | 0 | 0 of 20 | 4.2 (3.7 to 5.2) |
| Claude | Proofreader | 40 of 40 (91 to 100%) | 0 of 20 | yes | 0 | 0 | 0 of 20 | 4.0 (3.5 to 4.5) |
| llama3.1-8b | General reviewer | 7 of 40 (9 to 32%) | 4 of 20 | no | 0 | 19 | 0 of 20 | 2.4 (1.1 to 3.3) |
| llama3.1-8b | Proofreader | 21 of 40 (37 to 67%) | 8 of 19 | no | 0 | 20 | 1 of 20 | 2.0 (0.8 to 4.0) |

### Answers whose evidence asks for silence

| Run | Check | Found | False alarms | Other remarks | Dropped | Failed calls | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Claude | Double checker | 5 of 5 (57 to 100%) | - | 0 | 0 | 0 of 5 | 3.9 (3.8 to 4.0) |
| llama3.1-8b | Double checker | 5 of 5 (57 to 100%) | - | 6 | 1 | 0 of 5 | 3.0 (1.8 to 4.7) |

### Cases missed and false alarms

- Claude, self-check on answers: missed none; false alarms on none.
- Claude, general reviewer on answers: missed none; false alarms on none.
- Claude, double checker on answers: missed none; false alarms on none.
- Claude, general reviewer on texts: missed none; false alarms on none.
- Claude, proofreader on texts: missed none; false alarms on none.
- Claude, double checker on answers whose evidence asks for silence: missed none.
- llama3.1-8b, self-check on answers: missed warnings/wrong, duration/wrong, data-manager/wrong, sensor-summary/wrong, beam-energy/wrong, dataset-doi/wrong, coverage/wrong, budget-share/wrong, pump-log/wrong, best-model/wrong, search-count/wrong, license/wrong, paper-status/wrong, buoys/wrong, not-validated/wrong, downloads/wrong; false alarms on all.
- llama3.1-8b, general reviewer on answers: missed data-manager/wrong, search-count/wrong, license/wrong, downloads/wrong; false alarms on all.
- llama3.1-8b, double checker on answers: missed search-count/wrong, license/wrong, paper-status/wrong; false alarms on all.
- llama3.1-8b, general reviewer on texts: missed drying, cores, batteries, records, baseline, compare-tool, delay, ice-model, wells, server, valve, probe, methods, thanks, grid, survey, filters, software, season; false alarms on batteries, records, compare-tool, season.
- llama3.1-8b, proofreader on texts: missed drying, batteries, records, baseline, compare-tool, delay, ice-model, wells, server, probe, methods, thanks, filters, season; false alarms on drying, cores, batteries, compare-tool, wells, valve, probe, season.
- llama3.1-8b, double checker on answers whose evidence asks for silence: missed none.
