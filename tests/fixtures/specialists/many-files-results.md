# Does Oakley miss things in many files?

Results of [the measurement](../../../scripts/qa/many_files_eval.mjs), run on 2027-01-01. It decided whether to build parallel readers, which would go through many files at once for Oakley.

Oakley answered [six questions](many-files.json) about 40 made-up station logs, 409 KiB in all. For each question, four logs hold one sentence that answers it. Two of the four use a word of the question and two say it in other words.

## What it shows

- **Oakley used 22 of 24 passages (92%), so the readers are not built.** The rule set before the run was to drop them at 80% or more.
- **Both misses came from searching by word.** Asked who was hurt, Oakley searched for words such as "hurt", "fell" and "accident". It never saw the twisted ankle or the fallen branch, and answered after two rounds of looking.
- **It said so.** Every answer that rested on searches warned that an entry in other words could be missing.
- **The page matters.** On Home, Oakley gets as many loaded files as fit with the question, 25 of 40 here, and it read the other 15. On Review it gets only the selected file and mostly searches.
- **No answer named a wrong station.** For each question, one more log held a sentence on the same subject that is no case of it. Eleven of the twelve answers mentioned it, always as not a case.

A second pass asked the same questions with the pages swapped, to separate the effect of the page from that of the question. It used 24 of 24. It was added after the first result was known and does not count for the rule.

| Passages used | First pass | Swapped pages | Both |
| --- | --- | --- | --- |
| All | 22 of 24 | 24 of 24 | 46 of 48 |
| With a word of the question | 12 of 12 | 12 of 12 | 24 of 24 |
| In other words | 10 of 12 | 12 of 12 | 22 of 24 |
| Asked on Home | 12 of 12 | 12 of 12 | 24 of 24 |
| Asked on Review | 10 of 12 | 12 of 12 | 22 of 24 |

## What it does not show

- **More than fits.** Home's context and the 240 KiB of results just held all 409 KiB. With clearly more, Oakley must leave files out on Home too.
- **A firm margin on Review.** With 10 of 12 on that page, one or two more misses would have been below 80% there.
- **Real files.** The logs are built from 48 repeated sentences, so a planted one stands out when Oakley reads it. Each answer is a single sentence in one file, and no question needs facts from several files together.
- **Other models.** Only Claude was measured.
- **An independent view.** A Claude model wrote the files and questions, read the answers and was measured.

If people ask about clearly more files than this, or Oakley misses things in practice, measure again before building readers. A cheaper first step is to have Oakley read files instead of searching when they fit.

## Each question

An answer uses a passage when it names the station and says what happened there. An agent also read all twelve answers in full and agreed with the score.

| Pass | Question | Page | Used | Requests | Searches | Reads | Files seen whole | Largest request | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| First | `water` | Home | 4 of 4 | 3 | 0 | 15 | 40 | 450 KiB | 21 |
| First | `injury` | Review | 2 of 4 | 3 | 14 | 2 | 3 | 57 KiB | 19 |
| First | `gaps` | Home | 4 of 4 | 3 | 0 | 15 | 40 | 450 KiB | 26 |
| First | `land` | Review | 4 of 4 | 5 | 28 | 4 | 6 | 136 KiB | 40 |
| First | `animals` | Home | 4 of 4 | 3 | 0 | 15 | 40 | 450 KiB | 18 |
| First | `offsets` | Review | 4 of 4 | 6 | 38 | 2 | 3 | 100 KiB | 47 |
| Swapped | `water` | Review | 4 of 4 | 5 | 28 | 4 | 6 | 70 KiB | 32 |
| Swapped | `injury` | Home | 4 of 4 | 3 | 0 | 15 | 40 | 450 KiB | 19 |
| Swapped | `gaps` | Review | 4 of 4 | 6 | 26 | 14 | 16 | 161 KiB | 47 |
| Swapped | `land` | Home | 4 of 4 | 3 | 0 | 15 | 40 | 450 KiB | 22 |
| Swapped | `animals` | Review | 4 of 4 | 5 | 32 | 0 | 1 | 76 KiB | 38 |
| Swapped | `offsets` | Home | 4 of 4 | 3 | 0 | 15 | 40 | 450 KiB | 22 |

- **Missed:** in `injury` on Review, Elder Cross and Redshank Bay, both in other words.
- **Limits reached:** `offsets` and `gaps` on Review used all 40 actions that one question may have.
- **Corrected by hand:** during the first pass the script did not count the selected file, Alder Fen, which the page sends separately. The table counts it, and the script does now. `report` on the first pass therefore shows one file fewer.

## Run

- **Host:** Windows 11 Pro 10.0.26300, `acorn` 0.9.0 as a debug build, and the release build of the browser workspace with the "Check this answer" button, in Chromium.
- **Claude:** `claude-opus-5-6`, the default model of the account, through `claude-agent-acp` 0.120.1 and `acorn serve assistant` with its default limits. Up to three questions at a time, 23 requests in the first pass and 25 in the second. None failed.
- **Before the run:** the fixture service answered all six questions as a dry run, and made-up perfect answers scored 24 of 24.

```bash
node scripts/qa/many_files_eval.mjs run --name Claude --provider '{"type":"acp","agent":"claude"}'
node scripts/qa/many_files_eval.mjs run --name Claude-swapped --swap --provider '{"type":"acp","agent":"claude"}'
```
