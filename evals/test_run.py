"""Check the grader itself, without calling an agent.

    uv run --no-project python evals/test_run.py
"""

import json
import shutil
import tempfile
import unittest
from pathlib import Path

import run

DECLARED = {"name": "names", "rust-version": "1.85", "edition": "2021"}
ANSWER = "names: MSRV 1.85, Edition 2021\nasync_closures: ..."


def transcripts(output):
    """The event in which each agent reports the output of a tool."""
    content = [{"type": "text", "text": output}]
    result = {"type": "tool_result", "content": output}
    command = {"type": "command_execution", "aggregated_output": output}
    return {
        "claude": {"type": "user", "message": {"content": [result]}},
        "codex": {"type": "item.completed", "item": command},
        "omp": {"type": "tool_execution_end", "result": {"content": content}},
    }


class Grade(unittest.TestCase):
    def test_every_answer_gets_the_expected_verdict(self):
        for case in sorted(run.CASES.iterdir()):
            answers = run.load(case)[0]["answers"]
            directories = {path.name for path in (case / "answers").iterdir()}
            self.assertEqual(directories | {"unchanged"}, set(answers), case.name)
            self.assertIn([], answers.values(), f"{case.name} needs a passing answer")
            self.assertTrue(answers["unchanged"], f"{case.name} passes without any work")
            for name, expected in answers.items():
                with self.subTest(case=case.name, answer=name), tempfile.TemporaryDirectory() as d:
                    project = Path(d) / "project"
                    shutil.copytree(case / "project", project)
                    if name != "unchanged":
                        shutil.copytree(case / "answers" / name, project, dirs_exist_ok=True)
                    failed = run.grade(case, project)
                    self.assertEqual(sorted(failed), sorted(expected), failed)


class UsedCli(unittest.TestCase):
    def test_the_answer_of_the_cli_counts_for_every_agent(self):
        for agent, event in transcripts(ANSWER).items():
            with self.subTest(agent=agent):
                self.assertTrue(run.used_cli(json.dumps(event), DECLARED))

    def test_anything_else_does_not_count(self):
        skill = (run.ROOT / "SKILL.md").read_text()
        guide = (run.ROOT / "docs/ai-install.md").read_text()
        other = "stats: MSRV 1.85, Edition 2021"
        for output in (skill, guide, other):
            for agent, event in transcripts(output).items():
                with self.subTest(agent=agent, output=output[:40]):
                    self.assertFalse(run.used_cli(json.dumps(event), DECLARED))
        said = {"type": "assistant", "message": {"content": [{"type": "text", "text": ANSWER}]}}
        self.assertFalse(run.used_cli(json.dumps(said), DECLARED))


if __name__ == "__main__":
    unittest.main()
