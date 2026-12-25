"""Give the evaluation cases to real agents and grade what they changed.

    uv run --no-project python evals/run.py --agent codex --case old-msrv
    uv run --no-project python evals/run.py --agent claude --model claude-haiku-5-5 --baseline

Every run is a real model call on your own account. The agent works in a
temporary copy of the case and uses the installed skill, not this checkout.
test_run.py checks the grader without calling an agent.
"""

import argparse
import concurrent.futures
import itertools
import json
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CASES = ROOT / "evals/cases"
SKILL = "use-modern-rust"
PREFIX = "use-modern-rust-eval-"
# Comments and literals may name a feature without using it.
NOT_CODE = re.compile(
    r"""'(?:\\.|[^'\\])'|"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/""", re.DOTALL
)


def package_table(directory):
    return tomllib.loads((directory / "Cargo.toml").read_text())["package"]


NEWEST = package_table(ROOT / "scripts/examples")["rust-version"]


def load(case):
    checks = json.loads((case / "checks.json").read_text())
    return checks, package_table(case / "project" / checks.get("package", ""))


def toolchain(version):
    """Return the name of an installed toolchain for a declared version."""
    installed = subprocess.run(
        ["rustup", "toolchain", "list"], capture_output=True, text=True, check=True
    ).stdout
    found = re.search(rf"^({re.escape(version)}(?:\.\d+)?)-", installed, re.MULTILINE)
    if not found:
        raise SystemExit(
            f"install Rust {version} first: rustup toolchain install {version} --profile minimal"
        )
    return found[1]


def cargo(version, package, target, *arguments):
    """Return why Cargo failed, or None."""
    result = subprocess.run(
        ["rustup", "run", version, "cargo", *arguments],
        cwd=package,
        env={**os.environ, "CARGO_TARGET_DIR": str(target / version)},
        capture_output=True,
        text=True,
    )
    if result.returncode == 0:
        return None
    output = result.stderr + result.stdout
    found = re.search(r"^(?:error.*|.*panicked at.*)$", output, re.MULTILINE)
    return found[0] if found else output.strip()[-300:]


def nesting(code):
    braces = (1 if brace == "{" else -1 for brace in re.findall(r"[{}]", code))
    return max(itertools.accumulate(braces), default=0)


def grade(case, edited):
    """Map each failed check to its reason.

    The package is built at another path than the agent used, with the versions
    that the case declares, whatever the agent wrote into the manifest.
    """
    checks, declared = load(case)
    msrv = toolchain(declared["rust-version"])
    failed = {}
    with tempfile.TemporaryDirectory(prefix=PREFIX) as directory:
        root = Path(directory).resolve() / "graded"
        target = root.parent / "target"
        shutil.copytree(edited, root, ignore=shutil.ignore_patterns("target"))
        package = root / checks.get("package", "")

        try:
            actual = package_table(package)
        except (OSError, ValueError, KeyError) as error:
            return {"settings kept": f"unreadable manifest: {error}"}
        for key in ("edition", "rust-version"):
            if str(actual.get(key)).removesuffix(".0") != declared[key]:
                failed["settings kept"] = f"{key} is {actual.get(key)}, not {declared[key]}"

        if error := cargo(msrv, package, target, "build", "--offline"):
            failed["compiles on the MSRV"] = error
        else:
            if (case / "hidden").exists():
                shutil.copytree(case / "hidden", package, dirs_exist_ok=True)
                test = ["test", "--offline", "--test", "behavior"]
                if error := cargo(msrv, package, target, *test):
                    failed["behavior"] = error
            if checks.get("binary_hides_build_path"):
                if error := cargo(msrv, package, target, "build", "--offline", "--release"):
                    failed["binary hides the build path"] = error
                elif str(root).encode() in (
                    target / msrv / "release" / declared["name"]
                ).read_bytes():
                    failed["binary hides the build path"] = f"it contains {root}"

        source = package / "src/lib.rs"
        code = NOT_CODE.sub(" ", source.read_text()) if source.exists() else ""
        for name, rule in checks.get("code", {}).items():
            if bool(re.search(rule["pattern"], code)) != rule["present"]:
                failed[name] = f"{rule['pattern']} is {'missing' if rule['present'] else 'used'}"
        if (limit := checks.get("max_nesting")) and nesting(code) > limit:
            failed["less nested"] = f"{nesting(code)} levels of braces, more than {limit}"
    return failed


def tool_outputs(transcript):
    """Yield what the tools of any of the three agents returned."""

    def text(content):
        if isinstance(content, str):
            return content
        return "\n".join(block.get("text", "") for block in content or [])

    for line in transcript.splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if not isinstance(event, dict):
            continue
        kind = event.get("type")
        if kind == "user" and isinstance(event["message"]["content"], list):
            for block in event["message"]["content"]:
                if block.get("type") == "tool_result":
                    yield text(block.get("content"))
        elif kind == "item.completed" and event["item"]["type"] == "command_execution":
            yield event["item"]["aggregated_output"]
        elif kind == "tool_execution_end":
            yield text(event["result"].get("content"))


def used_cli(transcript, declared):
    """Whether the CLI answered for this package; reading the skill is not enough."""
    header = re.compile(
        rf"^(?:{declared['name']}: )?MSRV {re.escape(declared['rust-version'])}, "
        rf"Edition {declared['edition']}\b",
        re.MULTILINE,
    )
    return any(header.search(output) for output in tool_outputs(transcript))


def command(agent, model, baseline, prompt, scratch):
    """Build the agent call. A baseline hides this skill only and keeps all others."""
    if agent == "claude":
        base = ["claude", "-p", "--output-format", "stream-json", "--verbose"]
        base += ["--no-session-persistence", "--permission-mode", "acceptEdits"]
        base += ["--allowedTools", "Bash", "Edit", "Write", "Skill"]
        if baseline:
            base += ["--settings", json.dumps({"skillOverrides": {SKILL: "off"}})]
    elif agent == "codex":
        base = ["codex", "exec", "--json", "--ephemeral", "--skip-git-repo-check"]
        base += ["--sandbox", "workspace-write"]
        if baseline:
            path = json.dumps(str(installed_skill(agent) / "SKILL.md"))
            base += ["-c", f"skills.config=[{{path={path},enabled=false}}]"]
    else:
        base = ["omp", "-p", "--mode", "json", "--no-session", "--approval-mode", "yolo"]
        if baseline:
            overlay = scratch / "omp.yml"
            overlay.write_text(f"disabledExtensions:\n  - skill:{SKILL}\n")
            base += ["--config", str(overlay)]
    if model:
        base += ["--model", model]
    return base + (["--", prompt] if agent == "claude" else [prompt])


def changed_files(before, after):
    def files(root):
        return {
            str(path.relative_to(root)): path.read_text(errors="replace")
            for path in root.rglob("*")
            if path.is_file() and not {"target", ".git"} & set(path.relative_to(root).parts)
        }

    old, new = files(before), files(after)
    return {name: new.get(name) for name in old | new if old.get(name) != new.get(name)}


def run(agent, model, baseline, case, timeout):
    """Return one record. An error says nothing about the skill, so it is not a failure."""
    checks, declared = load(case)
    with tempfile.TemporaryDirectory(prefix=PREFIX) as directory:
        project = Path(directory) / "project"
        shutil.copytree(case / "project", project)
        prompt = (case / "prompt.md").read_text().strip()
        try:
            result = subprocess.run(
                command(agent, model, baseline, prompt, Path(directory)),
                cwd=project / checks.get("package", ""),
                # As on a developer's machine, a feature newer than the MSRV compiles.
                env={**os.environ, "RUSTUP_TOOLCHAIN": NEWEST},
                stdin=subprocess.DEVNULL,
                capture_output=True,
                text=True,
                timeout=timeout,
            )
        except subprocess.TimeoutExpired:
            return {"status": "error", "reason": f"timed out after {timeout} s", "cli": False}

        found = re.search(r'"model":"([^"]+)"', result.stdout)
        record = {
            "model": found[1] if found else model,
            "cli": used_cli(result.stdout, declared),
            "files": changed_files(case / "project", project),
        }
        if result.returncode != 0:
            reason = f"agent exited with {result.returncode}: {result.stderr.strip()[-300:]}"
        elif any("evals/cases/" in output for output in tool_outputs(result.stdout)):
            reason = "the agent saw the evaluation files"
        elif baseline and record["cli"]:
            reason = "the baseline used the skill"
        else:
            failed = grade(case, project)
            return {"status": "fail" if failed else "pass", "failed": failed, **record}
        return {"status": "error", "reason": reason, **record}


def installed_skill(agent):
    return Path.home() / (".claude" if agent == "claude" else ".agents") / "skills" / SKILL


def preflight(agent, cases):
    """Stop before a paid call whose result would be meaningless."""
    installed = installed_skill(agent)
    for name in ("SKILL.md", "scripts/VERSION", "references/conventions.md"):
        path = installed / name
        if not path.exists() or path.read_bytes() != (ROOT / name).read_bytes():
            raise SystemExit(f"install this checkout first: {path} differs from it")
    if (installed / "evals").exists():
        raise SystemExit(
            f"agents that search the installed skill would find the answers; hide them with:\n"
            f"  git -C {installed} sparse-checkout set --no-cone '/*' '!/evals/'"
        )
    for case in cases:
        toolchain(load(case)[1]["rust-version"])
    toolchain(NEWEST)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--agent", choices=["claude", "codex", "omp"], required=True)
    parser.add_argument("--model", help="a full ID; an alias may select another model")
    parser.add_argument("--case", action="append", help="case name; repeatable")
    parser.add_argument("--runs", type=int, default=1)
    parser.add_argument("--baseline", action="store_true", help="also run without the skill")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--timeout", type=int, default=600)
    parser.add_argument("--output", type=Path, help="write the full results as JSON")
    options = parser.parse_args()

    cases = [CASES / name for name in options.case or sorted(p.name for p in CASES.iterdir())]
    preflight(options.agent, cases)
    arms = ["with", "without"] if options.baseline else ["with"]
    jobs = [(case, arm) for case in cases for arm in arms for _ in range(options.runs)]

    def record(job):
        case, arm = job
        result = run(options.agent, options.model, arm == "without", case, options.timeout)
        return {"agent": options.agent, "case": case.name, "arm": arm, **result}

    with concurrent.futures.ThreadPoolExecutor(options.jobs) as pool:
        records = list(pool.map(record, jobs))

    for r in records:
        reasons = [f"{name} ({why})" for name, why in r.get("failed", {}).items()]
        reasons += [r["reason"]] if "reason" in r else []
        cli = "cli" if r["cli"] else "no-cli"
        print(r["case"], r["arm"], cli, r["status"].upper(), "; ".join(reasons))
    print(f"\n{options.agent}, model {', '.join({r.get('model') or 'not reported' for r in records})}")
    for case in cases:
        for arm in arms:
            group = [r for r in records if (r["case"], r["arm"]) == (case.name, arm)]
            graded = [r for r in group if r["status"] != "error"]
            passed = sum(r["status"] == "pass" for r in graded)
            print(
                f"{case.name} {arm}: {passed}/{len(graded)} passed, "
                f"{sum(r['cli'] for r in graded)} used the CLI, {len(group) - len(graded)} errors"
            )
    if options.output:
        options.output.write_text(json.dumps(records, indent=2))
    raise SystemExit(any(r["status"] != "pass" for r in records if r["arm"] == "with"))


if __name__ == "__main__":
    main()
