"""Check the grader itself, without calling an agent.

    uv run --no-project python evals/test_run.py
"""

import concurrent.futures
import json
import os
import select
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

import run

CASE = run.CASES / "trait-captures"
DECLARED = run.load(CASE)[1]
OTHER_CASE = run.CASES / "release-paths"


def cli(*arguments, check=True):
    command = ["sh", run.ROOT / "scripts/run-tool.sh", "list", "--topic", "api", *arguments]
    result = subprocess.run(command, capture_output=True, text=True, check=check)
    return result.stdout if result.returncode == 0 else result.stderr + result.stdout


BY_FILE = ("--file-path", CASE / "project/src/lib.rs")
BY_VERSION = ("--rust-version", "1.85", "--edition", "2021")
JSON = ("--format", "json")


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


def tool_calls(command_text):
    """The event in which each agent invokes a shell command."""
    tool_use = {"type": "tool_use", "name": "Bash", "input": {"command": command_text}}
    item = {"type": "command_execution", "command": command_text, "aggregated_output": ""}
    return {
        "claude": {"type": "assistant", "message": {"content": [tool_use]}},
        "codex": {"type": "item.completed", "item": item},
        "omp": {"type": "tool_execution_start", "toolName": "bash", "args": {"command": command_text}},
    }


def grade_answer(case, name):
    with tempfile.TemporaryDirectory() as d:
        project = Path(d) / "project"
        shutil.copytree(case / "project", project)
        if name != "unchanged":
            shutil.copytree(case / "answers" / name, project, dirs_exist_ok=True)
        return run.grade(case, project)


class Grade(unittest.TestCase):
    def test_timeout_closes_the_test_process_pipe(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d) / "project"
            target = Path(d) / "target"
            shutil.copytree(CASE / "project", root)
            version = run.toolchain(DECLARED[""]["rust-version"])
            (root / "tests").mkdir(exist_ok=True)
            (root / "tests/blocked.rs").write_text(
                """use std::io::Write;

#[test]
fn blocked() {
    let mut pipe = std::fs::OpenOptions::new().write(true).open("running").unwrap();
    pipe.write_all(b"1").unwrap();
    std::thread::sleep(std::time::Duration::from_secs(30));
}
"""
            )
            args = ("test", "--offline", "--test", "blocked")
            self.assertIsNone(run.cargo(version, root, target, *args, "--no-run"))
            pipe = root / "running"
            os.mkfifo(pipe)
            with os.fdopen(os.open(pipe, os.O_RDONLY | os.O_NONBLOCK), "rb", buffering=0) as reader:
                with self.assertRaises(subprocess.TimeoutExpired):
                    run._run_cargo(version, root, target, args, timeout=2)
                self.assertEqual(reader.read(1), b"1")
                self.assertTrue(select.select([reader], [], [], 2)[0], "test process still running")
                self.assertEqual(reader.read(1), b"")

    def test_every_answer_gets_the_expected_verdict(self):
        jobs = []
        for case in sorted(run.CASES.iterdir()):
            answers = run.load(case)[0]["answers"]
            directories = {path.name for path in (case / "answers").iterdir()}
            self.assertEqual(directories | {"unchanged"}, set(answers), case.name)
            self.assertIn([], answers.values(), f"{case.name} needs a passing answer")
            self.assertTrue(answers["unchanged"], f"{case.name} passes without any work")
            jobs.extend((case, name, expected) for name, expected in answers.items())

        with concurrent.futures.ThreadPoolExecutor(max_workers=min(4, os.cpu_count() or 1)) as pool:
            results = [pool.submit(grade_answer, case, name) for case, name, _ in jobs]
            for (case, name, expected), result in zip(jobs, results, strict=True):
                with self.subTest(case=case.name, answer=name):
                    failed = result.result()
                    self.assertEqual(sorted(failed), sorted(expected), failed)

    def test_review_ignores_build_outputs_but_keeps_the_submitted_changes(self):
        case = run.CASES / "style-review-clean"
        with tempfile.TemporaryDirectory() as d:
            project = Path(d) / "project"
            shutil.copytree(case / "project", project)
            (project / "review.txt").write_text("NONE\n")
            for path in ["target/debug/log", ".git/index", "nested/target/cache"]:
                (project / path).parent.mkdir(parents=True)
                (project / path).write_text("build output")
            (project / "src/incoming.rs").unlink()
            (project / "src/existing.rs").write_text("")
            edits = run.changed_files(case / "project", project)
            self.assertEqual(
                run.grade(case, project, edits=edits),
                {"review only": "src/existing.rs, src/incoming.rs"},
            )
            self.assertEqual(
                edits,
                {"review.txt": "NONE\n", "src/existing.rs": "", "src/incoming.rs": None},
            )


class UsedCli(unittest.TestCase):
    def test_text_and_json_cli_responses_count_for_every_agent(self):
        pretty_json = json.dumps(json.loads(cli(*BY_FILE, *JSON)), indent=2)
        outputs = [
            f"[package]\n{cli(*BY_FILE)}done\n",
            cli(*BY_VERSION),
            f"[package]\n{cli(*BY_FILE, *JSON)}done\n",
            cli(*BY_VERSION, *JSON),
            f"before\n{pretty_json}\nafter\n",
        ]
        for output in outputs:
            for agent, event in transcripts(output).items():
                with self.subTest(agent=agent, output=output[:30]):
                    self.assertTrue(run.used_cli(json.dumps(event), DECLARED))

    def test_other_package_wrong_versions_plain_json_mentions_and_failures_do_not_count(self):
        other_package_file = ("--file-path", OTHER_CASE / "project/stats/src/lib.rs")
        wrong_msrv = ("--rust-version", "1.81", "--edition", "2021")
        wrong_edition = ("--rust-version", "1.85", "--edition", "2024")
        failed_cli = cli("--rust-version", "1.70", "--edition", "2024", check=False)
        plain_json_docs = [
            json.dumps({"name": "names", "version": "0.1.0"}),
            json.dumps({"target": {"package": "names", "msrv": "1.85", "edition": 2021}}),
            json.dumps(
                {
                    "target": {"package": "stats", "msrv": "1.85", "edition": 2021},
                    "rules": [],
                    "withheld": [],
                    "conventions": [],
                }
            ),
            json.dumps(
                {
                    "target": {"package": "names", "msrv": "1.85", "edition": "2021"},
                    "rules": [],
                    "withheld": [],
                    "conventions": [],
                }
            ),
        ]
        rejected_outputs = [
            (run.ROOT / "SKILL.md").read_text(),
            (run.ROOT / "docs/ai-install.md").read_text(),
            "stats: MSRV 1.85, Edition 2021",
            cli(*other_package_file),
            cli(*other_package_file, *JSON),
            cli(*wrong_msrv),
            cli(*wrong_msrv, *JSON),
            cli(*wrong_edition),
            cli(*wrong_edition, *JSON),
            failed_cli,
            *plain_json_docs,
        ]
        for output in rejected_outputs:
            for agent, event in transcripts(output).items():
                with self.subTest(agent=agent, output=output[:45]):
                    self.assertFalse(run.used_cli(json.dumps(event), DECLARED))

        for response in (cli(*BY_FILE), cli(*BY_FILE, *JSON)):
            said = {
                "type": "assistant",
                "message": {"content": [{"type": "text", "text": response}]},
            }
            self.assertFalse(run.used_cli(json.dumps(said), DECLARED))


class IsolationAndSummary(unittest.TestCase):
    def test_baseline_skill_file_reads_are_flagged_for_every_agent(self):
        for agent, event in tool_calls("cat ~/.agents/skills/use-modern-rust/SKILL.md").items():
            with self.subTest(agent=agent):
                self.assertTrue(run.touched_skill(json.dumps(event), DECLARED))
        safe = "cargo test --manifest-path /tmp/use-modern-rust-eval-abc123/project/Cargo.toml"
        for agent, event in tool_calls(safe).items():
            with self.subTest(agent=agent):
                self.assertFalse(run.touched_skill(json.dumps(event), DECLARED))

    def test_toolchain_isolation_catches_bypasses_but_allows_newest_sysroot(self):
        allowed = (
            f"rg DropGuard ~/.rustup/toolchains/{run.NEWEST}.0-x86_64-unknown-linux-gnu/"
            "lib/rustlib/src/rust/library"
        )
        for agent, event in tool_calls(allowed).items():
            with self.subTest(agent=agent):
                self.assertFalse(run.bypassed_toolchain(json.dumps(event)))

        bypasses = [
            "RUSTUP_HOME=/home/user/.rustup cargo +1.85 check",
            "~/.rustup/toolchains/1.85-x86_64-unknown-linux-gnu/bin/cargo check",
        ]
        for cmd in bypasses:
            for agent, event in tool_calls(cmd).items():
                with self.subTest(agent=agent, cmd=cmd):
                    self.assertTrue(run.bypassed_toolchain(json.dumps(event)))

        for agent, event in transcripts("rustc 1.85.0 (4d91de4e4 2025-02-17)").items():
            with self.subTest(agent=agent):
                self.assertTrue(run.bypassed_toolchain(json.dumps(event)))

    def test_summary_excludes_errors_from_pass_denominator_and_lists_reasons(self):
        records = [
            {"status": "pass", "cli": True, "seconds": 10, "input_tokens": 100, "output_tokens": 20},
            {"status": "fail", "cli": False, "seconds": 20, "input_tokens": 300, "output_tokens": 40},
            {
                "status": "error",
                "error": "the baseline used the skill",
                "cli": True,
                "seconds": 5,
                "input_tokens": None,
                "output_tokens": None,
            },
        ]
        text = run.summary(records)
        self.assertIn("1/2 passed, 1 used the CLI", text)
        self.assertIn("excluded errors: 1 [1 the baseline used the skill]", text)


if __name__ == "__main__":
    unittest.main()
