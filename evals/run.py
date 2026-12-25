"""Run the evaluation cases against real agents and grade the results with Cargo.

    uv run --no-project python evals/run.py --agent codex --case old-msrv
    uv run --no-project python evals/run.py --agent claude --model haiku --baseline

Every run is a real model call on your own account. The agent works in a
temporary copy of the case and uses the installed skill, not this checkout.
"""

import argparse
import concurrent.futures
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

CASES = Path(__file__).parent / "cases"
TOOLCHAIN = "1.101.0"


def command(agent, model, baseline, prompt):
    if agent == "claude":
        base = ["claude", "-p", "--output-format", "stream-json", "--verbose"]
        base += ["--no-session-persistence", "--permission-mode", "acceptEdits"]
        base += ["--allowedTools", "Bash", "Edit", "Write", "Skill"]
        base += ["--disable-slash-commands"] if baseline else []
    elif agent == "codex":
        base = ["codex", "exec", "--json", "--ephemeral", "--skip-git-repo-check"]
        base += ["--sandbox", "workspace-write"]
        if baseline:
            skill = Path.home() / ".agents/skills/use-modern-rust/SKILL.md"
            base += ["-c", f'skills.config=[{{path="{skill}",enabled=false}}]']
    else:
        base = ["omp", "-p", "--mode", "json", "--no-session", "--approval-mode", "yolo"]
        base += ["--no-skills"] if baseline else []
    if model:
        base += ["--model", model]
    return base + (["--", prompt] if agent == "claude" else [prompt])


def cargo(project, *arguments):
    environment = {**os.environ, "CARGO_TARGET_DIR": str(project.parent / "target")}
    return subprocess.run(
        ["rustup", "run", TOOLCHAIN, "cargo", *arguments],
        cwd=project,
        env=environment,
        capture_output=True,
        text=True,
    )


def grade(project, checks):
    """Return the names of the failed checks."""
    failed = []
    for name, arguments in checks["cargo"].items():
        if cargo(project, *arguments).returncode != 0:
            failed.append(name)
    for name, rule in checks["text"].items():
        found = re.search(rule["pattern"], (project / rule["file"]).read_text())
        if bool(found) != rule["present"]:
            failed.append(name)
    return failed


def run(agent, model, baseline, case, timeout):
    with tempfile.TemporaryDirectory(prefix="use-modern-rust-eval-") as directory:
        project = Path(directory) / "project"
        shutil.copytree(case / "project", project)
        hidden = case / "hidden"
        prompt = (case / "prompt.md").read_text().strip()
        try:
            result = subprocess.run(
                command(agent, model, baseline, prompt),
                cwd=project,
                stdin=subprocess.DEVNULL,
                capture_output=True,
                text=True,
                timeout=timeout,
            )
        except subprocess.TimeoutExpired:
            return {"failed": ["timed out"], "used_cli": False}
        if hidden.exists():
            shutil.copytree(hidden, project, dirs_exist_ok=True)
        failed = grade(project, json.loads((case / "checks.json").read_text()))
        if result.returncode != 0:
            failed.append(f"agent exited with {result.returncode}: {result.stderr[-300:]}")
        source = (project / "src/lib.rs").read_text()
        return {
            "failed": failed,
            "used_cli": "run-tool.sh" in result.stdout,
            "source": source,
            "manifest": (project / "Cargo.toml").read_text(),
        }


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--agent", choices=["claude", "codex", "omp"], required=True)
    parser.add_argument("--model")
    parser.add_argument("--case", action="append", help="case name; repeatable")
    parser.add_argument("--runs", type=int, default=1)
    parser.add_argument("--baseline", action="store_true", help="also run without the skill")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--timeout", type=int, default=600)
    parser.add_argument("--output", type=Path, help="write the full results as JSON")
    options = parser.parse_args()

    names = options.case or sorted(path.name for path in CASES.iterdir())
    arms = [False, True] if options.baseline else [False]
    jobs = [(name, arm) for name in names for arm in arms for _ in range(options.runs)]
    with concurrent.futures.ThreadPoolExecutor(options.jobs) as pool:
        results = list(
            pool.map(
                lambda job: run(
                    options.agent, options.model, job[1], CASES / job[0], options.timeout
                ),
                jobs,
            )
        )

    records = []
    for (name, baseline), result in zip(jobs, results):
        arm = "without" if baseline else "with"
        verdict = "PASS" if not result["failed"] else "FAIL " + "; ".join(result["failed"])
        cli = "cli" if result["used_cli"] else "no-cli"
        print(f"{options.agent} {name} {arm} {cli} {verdict}")
        records.append({"case": name, "arm": arm, **result})
    if options.output:
        options.output.write_text(json.dumps(records, indent=2))
    skill_failed = any(r["failed"] for r in records if r["arm"] == "with")
    raise SystemExit(1 if skill_failed else 0)


if __name__ == "__main__":
    main()
