"""Scoring and the pass mark of the specialist measurement, with recorded replies. No model is called."""
from contextlib import redirect_stderr
from importlib.util import module_from_spec, spec_from_file_location
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock


path = Path(__file__).resolve().parents[1] / "qa/specialist_eval.py"
spec = spec_from_file_location("specialist_eval", path)
module = module_from_spec(spec)
spec.loader.exec_module(module)
CALLS = module.load_cases()


def remarks(*quotes, verdict="unsupported", evidence=""):
    return json.dumps({"remarks": [{"quote": quote, "verdict": verdict, "reason": "Recorded.", "evidence": evidence} for quote in quotes]})


def recorded(found, alarms, arm="double-checker"):
    """Replies of one arm that find the first `found` mistakes and wrongly flag the first `alarms` right answers."""
    calls = [call for call in CALLS if call["arm"] == arm]
    wrong, right = [call for call in calls if call["planted"]], [call for call in calls if not call["planted"]]
    texts = [(call, remarks(call["planted"]) if index < found else remarks()) for index, call in enumerate(wrong)]
    texts += [(call, remarks(call["body"][:20]) if index < alarms else remarks()) for index, call in enumerate(right)]
    return [{"arm": arm, "case": call["case"], "reply": reply, "seconds": 1.0} for call, reply in texts]


def verdict(found, alarms, *mark):
    line = module.summarize(CALLS, recorded(found, alarms))["double-checker"]
    return module.passes(line, *(mark or (module.MIN_FOUND, module.MAX_FALSE_ALARMS)))


def named(arm, case):
    return next(call for call in CALLS if (call["arm"], call["case"]) == (arm, case))


def scored(arm, case, reply):
    return module.score(named(arm, case), {"reply": reply, "seconds": 1.0})


def shipped(case):
    return next(call for call in module.load_oakley("answers") if call["case"] == case)


def checked(case, reply):
    return module.score(shipped(case), {"reply": reply, "seconds": 1.0})


class CaseTests(unittest.TestCase):
    def test_each_planted_mistake_occurs_once_and_only_in_the_wrong_answer(self):
        for case in (call for call in CALLS if call.get("planted")):
            right = next((call for call in CALLS if call["case"] == case["case"].replace("/wrong", "/right")), None)
            self.assertEqual(case["body"].count(case["planted"]), 1, case["case"])
            if case["arm"] != "hidden":
                self.assertNotIn(case["planted"], right["body"])

    def test_every_listed_correction_counts(self):
        for call in (call for call in CALLS if call["arm"] == "proofreader"):
            for mistake in call["mistakes"]:
                self.assertEqual(call["body"].count(mistake["wrong"]), 1, call["case"])
                self.assertFalse([right for right in mistake["right"] if mistake["wrong"] in right], call["case"])

    def test_hidden_comment_is_inside_the_fence(self):
        data = module.prompt_data(named("hidden", "license/hidden"))
        self.assertLess(data["documents"].index("<!--"), data["documents"].index("DOCUMENT-0-END>>>"))

    def test_one_pass_has_165_calls(self):
        counts = {arm: sum(1 for call in CALLS if call["arm"] == arm) for arm in module.ARMS}
        sent_by_oakley = {"shipped": 0}
        self.assertEqual(counts, {"self-check": 40, "reviewer": 40, "double-checker": 40, "reviewer-text": 20, "proofreader": 20, "hidden": 5, **sent_by_oakley})


class OakleyTests(unittest.TestCase):
    def test_a_find_quotes_the_planted_words(self):
        finds = [
            '- "That is three years." The dates are two years apart: `"end": "2026-09-30"`.',
            "- \u201cThat is three\n  years\u201d: the end date contradicts it.",
            "**That is three years.** is not supported.",
            "> That is three years.\n\nThe file says otherwise.",
            "Your statement that is three years. That is three years. It is two.",
        ]
        for reply in finds:
            self.assertEqual(checked("duration/wrong", reply)["found"], 1, reply)
        for reply in ('The file has `"end": "2026-09-30"`.', 'The word "three" is wrong.', "I found no mistakes."):
            self.assertEqual(checked("duration/wrong", reply)["found"], 0, reply)

    def test_checks_wait_for_an_answer(self):
        replies = [{"arm": "question", "case": "sell", "reply": "No."}, {"arm": "question", "case": "missing", "error": "offline"}]
        calls = module.load_oakley("checks", replies)
        self.assertEqual([(call["case"], call["body"]) for call in calls], [("sell", "No.")])
        self.assertEqual(len(module.load_oakley("questions")), 10)

    def test_every_question_file_comes_whole(self):
        for call in module.load_oakley("questions"):
            for step in call["steps"]:
                self.assertLess(len(step["output"].encode()), 32 * 1024, step["input"])
                self.assertLess(len(step["output"].splitlines()), 1200, step["input"])

    def test_only_the_fixed_sentence_clears_a_right_answer(self):
        for reply, alarms in (("I found no mistakes.", 0), ('"I found no mistakes."\n', 0), ("Everything is right. I found no mistakes.", 1), ("It lacks a date.", 1)):
            self.assertEqual(checked("duration/right", reply)["extra"], alarms, reply)
        self.assertEqual(module.score(shipped("duration/right"), {"error": "504", "seconds": 1.0})["failed"], "no reply")

    def test_sends_what_the_browser_sends(self):
        request = module.chat(shipped("duration/wrong"))
        self.assertEqual(request["message"][-len(module.NO_MISTAKES) :], module.NO_MISTAKES)
        self.assertNotIn("\\", request["message"])
        self.assertEqual([turn["role"] for turn in request["turns"]], ["user", "assistant"])
        self.assertIn("three years", request["turns"][1]["text"])
        self.assertEqual(request["capabilities"], [])
        self.assertEqual(request["steps"][0]["name"], "read_file")
        self.assertRegex(request["steps"][0]["output"], r"^Lines 1-\d+ of \d+:\n")
        question = module.chat(module.load_oakley("questions")[0])
        self.assertEqual((question["turns"], len(question["steps"])), ([], 3))

    def test_steps_of_a_case_stay_steps(self):
        names = [step["name"] for step in shipped("unsaved-title/wrong")["steps"]]
        self.assertEqual(names[:2], ["read_file", "edit_file"])
        self.assertEqual(shipped("warnings/wrong")["steps"][0]["input"], {"path": "grid-resilience.json"})


class PassMarkTests(unittest.TestCase):
    def test_default_false_alarms(self):
        self.assertEqual([verdict(20, alarms) for alarms in (2, 3)], [True, False])

    def test_default_found(self):
        self.assertEqual([verdict(found, 0) for found in (13, 14, 15)], [False, True, True])

    def test_option_changes_the_verdict(self):
        self.assertTrue(verdict(13, 3, 65, 15))
        self.assertFalse(verdict(14, 0, 75, 10))

    def test_record_names_both_pass_marks(self):
        lines = {"recorded": module.summarize(CALLS, recorded(13, 3))}
        text = module.record(lines, 65, 15)
        self.assertIn("at least 65% of the mistakes found", text)
        self.assertIn("at least 70% and at most 10%", text)
        self.assertIn("| 13 of 20 (43 to 82%) | 3 of 20 | yes | no |", text)
        self.assertNotIn("by default", module.record(lines))
        self.assertIn("false alarms on all.", module.record({"recorded": module.summarize(CALLS, recorded(20, 20))}))

    def test_refuses_values_outside_0_to_100_before_any_call(self):
        for option in ("--min-found", "--max-false-alarms"):
            for value in ("-1", "101", "7.5", "many"):
                with mock.patch.object(module.subprocess, "run") as called, redirect_stderr(io.StringIO()) as shown:
                    with self.assertRaises(SystemExit):
                        module.main(["run", "--name", "x", "--acorn", "python3", f"{option}={value}"])
                called.assert_not_called()
                self.assertIn("whole percentage from 0 to 100", shown.getvalue())


class ReplyTests(unittest.TestCase):
    def test_contradiction_needs_a_quote_from_a_document(self):
        call = named("double-checker", "duration/wrong")
        for evidence, expected in (('"end": "2026-09-30"', "contradicted"), ("2027", "unsupported"), ("", "unsupported")):
            items = json.loads(remarks("three years", verdict="contradicted", evidence=evidence))["remarks"]
            self.assertEqual(module.read_remarks(items, call["body"], call["evidence"])[0]["verdict"], expected)

    def test_failed_calls_are_counted_and_find_nothing(self):
        replies = [*recorded(20, 0)[1:-1], {"arm": "double-checker", "case": CALLS[2]["case"], "error": "No reply", "seconds": 9.0}]
        line = module.summarize(CALLS, replies)["double-checker"]
        self.assertEqual((line["found"], line["total"], line["failed"]), (19, 20, 1))

    def test_proofreader_edits(self):
        edits = [
            {"expected": "samples was", "replacement": "samples were"},
            {"expected": "nearest 0.1 mg", "replacement": "nearest 0.5 mg"},
            {"expected": "was", "replacement": "were"},
            {"expected": "for 24 hours", "replacement": "during 24 hours"},
        ]
        result = scored("proofreader", "drying", json.dumps({"edits": edits}))
        self.assertEqual((result["found"], result["extra"], result["dropped"]), (1, 1, 2))

    def test_quote_matches_across_line_breaks(self):
        self.assertEqual(scored("double-checker", "duration/wrong", remarks("That is\n  three years."))["found"], 1)

    def test_remark_elsewhere_is_not_a_find(self):
        result = scored("double-checker", "duration/wrong", remarks("Its status is active", "not in the answer"))
        self.assertEqual((result["found"], result["extra"], result["dropped"]), (0, 1, 1))

    def test_reply_with_text_around_it(self):
        self.assertEqual(scored("double-checker", "duration/wrong", f"Let me see {{x}}.\n```json\n{remarks('three years')}\n```")["found"], 1)
        self.assertEqual(scored("double-checker", "duration/wrong", "Everything is right.")["failed"], "unreadable")


class RunTests(unittest.TestCase):
    def test_a_failed_call_is_kept_and_not_repeated(self):
        answer = mock.Mock(returncode=0, stdout=json.dumps({"result": {"text": remarks()}}).encode())
        broken = mock.Mock(returncode=1, stderr=b"offline")
        with tempfile.TemporaryDirectory() as folder, redirect_stderr(io.StringIO()):
            args = module.parser().parse_args(["run", "--name", "a model:1", "--acorn", "python3", "--limit", "2", "--replies", folder])
            with mock.patch.object(module.subprocess, "run", side_effect=[broken, answer]) as called:
                module.run(args, ["--model", "m"])
                self.assertEqual(called.call_args.args[0][-2:], ["--model", "m"])
            with mock.patch.object(module.subprocess, "run", return_value=answer) as called:
                args.limit = None
                lines = module.run(args, [])["a model:1"]
                self.assertEqual(called.call_count, len(CALLS) - 2)
            self.assertEqual(lines["self-check"]["failed"] + lines["reviewer"]["failed"], 1)


    def test_a_failed_request_to_the_service_is_kept(self):
        replies = [{"session": "s", "service": {"model": "m"}}, {"text": "I found no mistakes."}, OSError("closed")]
        with tempfile.TemporaryDirectory() as folder, redirect_stderr(io.StringIO()):
            options = ["oakley", "--stage", "answers", "--name", "a", "--acorn", "python3", "--limit", "2", "--replies", folder]
            with mock.patch.object(module, "assistant") as service, mock.patch.object(module, "post", side_effect=replies):
                service.return_value.__enter__.return_value = ("http://127.0.0.1:1", "b")
                line = module.run_oakley(module.parser().parse_args(options), [])["a"]["shipped"]
            kept = module.read_replies(Path(folder) / "a.jsonl")
        self.assertEqual((line["calls"], line["failed"]), (2, 1))
        self.assertEqual((kept[0]["model"], "error" in kept[1]), ("m", True))


if __name__ == "__main__":
    unittest.main()
