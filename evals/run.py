"""Give the evaluation cases to real agents and grade what they changed.

    uv run --no-project python evals/run.py --agent codex --case old-msrv
    uv run --no-project python evals/run.py --agent claude --model claude-haiku-5-5 --baseline

Every run is a real model call on your own account. The agent works in a
temporary copy of the case and uses the installed skill, not this checkout.
test_run.py checks the grader without calling an agent.
"""

import argparse
import collections
import concurrent.futures
import functools
import itertools
import json
import os
import re
import shutil
import signal
import statistics
import subprocess
import tempfile
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CASES = ROOT / "evals/cases"
SKILL = "use-modern-rust"
BINARY = "modern-rust-guidelines"
PREFIX = "use-modern-rust-eval-"
NOT_CODE = re.compile(
    r"""'(?:\\.|[^'\\])'|"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/""", re.DOTALL
)
DEPENDENCY_SECTIONS = ("dependencies", "dev-dependencies", "build-dependencies", "features")


def read_toml(path):
    return tomllib.loads(path.read_text())


def package_table(root, package=""):
    """Resolve `[package]`, including `edition` and `rust-version` inherited from `[workspace.package]`."""
    manifest = read_toml(root / package / "Cargo.toml")
    table = dict(manifest["package"])
    workspace = None
    for key in ("edition", "rust-version"):
        value = table.get(key)
        if isinstance(value, dict) and value == {"workspace": True}:
            if workspace is None:
                workspace = read_toml(root / "Cargo.toml")["workspace"]["package"]
            table[key] = workspace[key]
        elif not isinstance(value, str):
            raise ValueError(f"unsupported package.{key}: {value!r}")
        table[key] = table[key].removesuffix(".0")
    return table


def manifest_dependencies(root, package=""):
    manifest = read_toml(root / package / "Cargo.toml")
    sections = {key: manifest.get(key, {}) for key in DEPENDENCY_SECTIONS}
    if not package and "workspace" in manifest:
        sections["workspace.dependencies"] = manifest["workspace"].get("dependencies", {})
    return sections


NEWEST = package_table(ROOT / "scripts/examples")["rust-version"]


def load(case):
    """Return the checks and the original resolved `[package]` table of each package."""
    checks = json.loads((case / "checks.json").read_text())
    packages = checks.get("packages", [""])
    project = case / "project"
    return checks, {name: package_table(project, name) for name in packages}


@functools.cache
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


def _run_cargo(version, package, target, arguments, timeout=60):
    with subprocess.Popen(
        ["rustup", "run", version, "cargo", *arguments],
        cwd=package,
        env={**os.environ, "CARGO_TARGET_DIR": str(target / version)},
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        start_new_session=True,
    ) as process:
        try:
            stdout, stderr = process.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            raise
        return subprocess.CompletedProcess(process.args, process.returncode, stdout, stderr)


def cargo(version, package, target, *arguments, expect_test_failure=False):
    """Return why Cargo failed, or None."""
    result = _run_cargo(version, package, target, arguments)
    if result.returncode == 0:
        return "tests passed despite the regression" if expect_test_failure else None
    if expect_test_failure and re.search(
        r"^test result: FAILED\. \d+ passed; [1-9]\d* failed;", result.stdout, re.MULTILINE
    ):
        return None
    output = result.stderr + result.stdout
    found = re.search(r"^(?:error.*|.*panicked at.*)$", output, re.MULTILINE)
    return found[0] if found else output.strip()[-300:]


def _failed_probes(version, root, target, probes):
    args = ["check", "--offline", "--keep-going", "--message-format=json"]
    for name in probes:
        args.extend(["--test", name])
    result = _run_cargo(version, root, target, args)
    errors = {name: set() for name in probes}
    compiled = set()
    for event in events(result.stdout):
        name = event.get("target", {}).get("name")
        if name not in probes:
            continue
        if event["reason"] == "compiler-artifact":
            compiled.add(name)
        elif event["reason"] == "compiler-message":
            message = event["message"]
            if message["level"] == "error":
                code = message.get("code")
                errors[name].add(code["code"] if code else message["message"])
    failed = {}
    for name, codes in errors.items():
        if name in compiled:
            failed[name] = "unexpectedly compiled"
        elif not codes:
            failed[name] = result.stderr.strip()[-300:] or "no compiler diagnostic"
        elif not codes.issubset(probes[name]):
            failed[name] = ", ".join(sorted(codes))
    return failed


def grade_tests(case, root, target, version, test, edits):
    path = f"tests/{test}.rs"
    if edits.keys() - {path, "Cargo.lock"}:
        return {"tests only": f"only {path} may change"}
    args = ("test", "--offline", "--test", test)
    if error := cargo(version, root, target, *args):
        return {"tests pass": error}
    failed = {}
    for regression in sorted((case / "regressions").glob("*.rs")):
        shutil.copyfile(regression, root / "src/lib.rs")
        if error := cargo(version, root, target / regression.stem, *args, expect_test_failure=True):
            failed[f"detects {regression.stem}"] = error
    return failed


def nesting(code):
    braces = (1 if brace == "{" else -1 for brace in re.findall(r"[{}]", code))
    return max(itertools.accumulate(braces), default=0)


def _grade_review(edits, expected):
    failed = {}
    if unrelated := edits.keys() - {"review.txt", "Cargo.lock"}:
        failed["review only"] = ", ".join(sorted(unrelated))
    report = edits.get("review.txt") or ""
    findings = {line.strip() for line in report.splitlines() if line.strip()}
    if missing := set(expected) - findings:
        failed["missing findings"] = ", ".join(sorted(missing))
    if extra := findings.difference(expected):
        failed["unexpected findings"] = ", ".join(sorted(extra))
    return failed


def grade(case, edited, *, edits=None):
    """Map each failed check to its reason.

    Each package is built at another path than the agent used, with the versions
    that the case declares, whatever the agent wrote into the manifests.
    """
    checks, declared = load(case)
    original = case / "project"
    if edits is None and ("review" in checks or "test_target" in checks):
        edits = changed_files(original, edited)
    if "review" in checks:
        return _grade_review(edits, checks["review"])
    failed = {}
    unrelated = []
    for path in checks.get("keep_files", []):
        candidate = edited / path
        if not candidate.is_file() or candidate.read_bytes() != (original / path).read_bytes():
            unrelated.append(path)
    if unrelated:
        failed["unrelated edits"] = ", ".join(unrelated)
    with tempfile.TemporaryDirectory(prefix=PREFIX) as directory:
        root = Path(directory).resolve() / "graded"
        target = root.parent / "target"
        shutil.copytree(edited, root, ignore=shutil.ignore_patterns("target"))
        msrv = {name: toolchain(table["rust-version"]) for name, table in declared.items()}

        def check(name, *arguments):
            for package, version in msrv.items():
                if error := cargo(version, root / package, target, *arguments):
                    failed[name] = f"{declared[package]['name']} on {version}: {error}"

        for package, table in declared.items():
            try:
                actual = package_table(root, package)
                actual_deps = manifest_dependencies(root, package)
            except (OSError, ValueError, KeyError) as error:
                return {"settings kept": f"unreadable manifest: {error}"}
            for key in ("edition", "rust-version"):
                if actual.get(key) != table[key]:
                    failed["settings kept"] = f"{key} is {actual.get(key)}, not {table[key]}"
            if checks.get("keep_dependencies") and actual_deps != manifest_dependencies(
                original, package
            ):
                failed["no dependency churn"] = f"{table['name']} changed dependencies or features"
        if (
            checks.get("keep_dependencies")
            and "" not in declared
            and (original / "Cargo.toml").exists()
        ):
            try:
                if manifest_dependencies(root) != manifest_dependencies(original):
                    failed["no dependency churn"] = "workspace dependencies changed"
            except (OSError, ValueError) as error:
                return {"settings kept": f"unreadable workspace manifest: {error}"}

        if test := checks.get("test_target"):
            failed.update(grade_tests(case, root, target, msrv[""], test, edits))
            return failed

        if checks.get("forbid_unsafe"):
            check("safe build on the MSRV", "rustc", "--offline", "--lib", "--", "-Funsafe-code")
        else:
            check("compiles on the MSRV", "build", "--offline")
        if "compiles on the MSRV" not in failed:
            compile_only = "safe build on the MSRV" in failed
            probes = checks.get("compile_fail")
            if (case / "hidden").exists() and (not compile_only or probes):
                shutil.copytree(case / "hidden", root, dirs_exist_ok=True)
                command = "check" if compile_only else "test"
                check("behavior", command, "--offline", "--test", "behavior")
                if probes:
                    failed.update(_failed_probes(msrv[""], root, target, probes))
                if (case / "hidden/consumer/Cargo.toml").is_file():
                    check("consumer", "build", "--offline", "--manifest-path", "consumer/Cargo.toml")
            if checks.get("binary_hides_build_path"):
                name = "binary hides the build path"
                check(name, "build", "--offline", "--release")
                for package, version in msrv.items():
                    binary = target / version / "release" / declared[package]["name"]
                    if name not in failed and str(root).encode() in binary.read_bytes():
                        failed[name] = f"it contains {root}"

        @functools.cache
        def code(file):
            path = root / file
            return NOT_CODE.sub(" ", path.read_text()) if path.exists() else ""

        for name, rule in checks.get("code", {}).items():
            found = re.search(rule["pattern"], code(rule.get("file", "src/lib.rs")))
            if bool(found) != rule["present"]:
                failed[name] = f"{rule['pattern']} is {'missing' if rule['present'] else 'used'}"
        if (limit := checks.get("max_nesting")) and (depth := nesting(code("src/lib.rs"))) > limit:
            failed["less nested"] = f"{depth} levels of braces, more than {limit}"
    return failed


def events(transcript):
    for line in transcript.splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if isinstance(event, dict):
            yield event


def json_documents(text):
    """Yield JSON objects embedded anywhere in tool output, including multi-line JSON."""
    decoder = json.JSONDecoder()
    index = 0
    while (start := text.find("{", index)) != -1:
        try:
            document, end = decoder.raw_decode(text, start)
        except ValueError:
            index = start + 1
            continue
        if isinstance(document, dict):
            yield document
        index = end


def tool_inputs(transcript):
    """Yield serialized tool arguments and shell commands across Claude Code, Codex, and OMP."""
    for event in events(transcript):
        kind = event.get("type")
        if kind == "assistant" and isinstance(event.get("message", {}).get("content"), list):
            for block in event["message"]["content"]:
                if isinstance(block, dict) and block.get("type") == "tool_use":
                    yield json.dumps(block.get("input", {}))
        elif kind in ("item.started", "item.completed") and isinstance(event.get("item"), dict):
            item = event["item"]
            if item.get("type") == "command_execution":
                yield item.get("command", "")
            elif item.get("type") not in (None, "agent_message", "reasoning"):
                yield json.dumps({k: v for k, v in item.items() if k != "aggregated_output"})
        elif kind == "tool_execution_start":
            yield json.dumps(event.get("args", {}))


def tool_outputs(transcript):
    """Yield what the tools of any of the three agents returned."""

    def text(content):
        if isinstance(content, str):
            return content
        return "\n".join(block.get("text", "") for block in content or [] if isinstance(block, dict))

    for event in events(transcript):
        kind = event.get("type")
        if kind == "user" and isinstance(event.get("message", {}).get("content"), list):
            for block in event["message"]["content"]:
                if isinstance(block, dict) and block.get("type") == "tool_result":
                    yield text(block.get("content"))
        elif kind == "item.completed" and event.get("item", {}).get("type") == "command_execution":
            yield event["item"].get("aggregated_output", "")
        elif kind == "tool_execution_end":
            yield text(event.get("result", {}).get("content"))


def is_cli_json(document, name, msrv, edition):
    target = document.get("target")
    if not isinstance(target, dict):
        return False
    for key in ("rules", "withheld", "conventions"):
        if not isinstance(document.get(key), list):
            return False
    if not all(
        isinstance(rule, dict) and isinstance(rule.get("id"), str)
        for rule in document["rules"] + document["withheld"]
    ):
        return False
    if not all(isinstance(section, str) for section in document["conventions"]):
        return False
    reported_msrv = target.get("msrv")
    reported_edition = target.get("edition")
    return (
        target.get("package") in (name, None)
        and isinstance(reported_msrv, str)
        and reported_msrv.removesuffix(".0") == msrv
        and type(reported_edition) is int
        and reported_edition == int(edition)
    )


def used_cli(transcript, declared):
    """Whether the CLI answered for a package; reading the skill is not enough."""

    def answers(output, table):
        name, msrv, edition = table["name"], table["rust-version"], table["edition"]
        header = rf"^(?:{re.escape(name)}: )?MSRV {re.escape(msrv)}, Edition {re.escape(edition)}\b"
        if re.search(header, output, re.MULTILINE):
            return True
        return any(is_cli_json(doc, name, msrv, edition) for doc in json_documents(output))

    outputs = list(tool_outputs(transcript))
    return any(answers(output, table) for output in outputs for table in declared.values())


SKILL_TOUCH = re.compile(
    r"use-modern-rust(?!-eval)\b|\bmodern-rust-guidelines\b|\brun-tool\.sh\b"
)


def touched_skill(transcript, declared):
    """Whether a baseline run consulted the skill's files or CLI anyway."""
    if used_cli(transcript, declared):
        return True
    return any(SKILL_TOUCH.search(call) for call in tool_inputs(transcript))


def bypassed_toolchain(transcript, allowed=NEWEST):
    """Whether the agent escaped the isolated single-toolchain RUSTUP_HOME."""
    prefix = re.escape(allowed.removesuffix(".0"))
    rustup_override = re.compile(r"\bRUSTUP_HOME\s*=")
    other_sysroot = re.compile(rf"\.rustup/toolchains/(?!{prefix}(?:[.-]|$))")
    other_rustc = re.compile(rf"\brustc (?!{prefix}\.)\d+\.\d+\.\d+\b")
    if any(rustup_override.search(call) or other_sysroot.search(call) for call in tool_inputs(transcript)):
        return True
    return any(other_rustc.search(output) for output in tool_outputs(transcript))


def usage(transcript):
    """Add up reported tokens, or return None when the transcript reports none."""
    read = written = 0
    seen = False
    for event in events(transcript):
        kind, message = event.get("type"), event.get("message") or {}
        if kind == "result" and isinstance(event.get("usage"), dict):  # Claude Code
            tokens = event["usage"]
            read += tokens.get("input_tokens", 0)
            read += tokens.get("cache_creation_input_tokens", 0) + tokens.get(
                "cache_read_input_tokens", 0
            )
            written += tokens.get("output_tokens", 0)
            seen = True
        elif kind == "turn.completed" and isinstance(event.get("usage"), dict):  # Codex
            read += event["usage"].get("input_tokens", 0)
            written += event["usage"].get("output_tokens", 0)
            seen = True
        elif kind == "message_end" and isinstance(message.get("usage"), dict):  # OMP
            tokens = message["usage"]
            read += tokens.get("input", 0) + tokens.get("cacheRead", 0) + tokens.get("cacheWrite", 0)
            written += tokens.get("output", 0)
            seen = True
    return {"input_tokens": read if seen else None, "output_tokens": written if seen else None}


def newest_only(directory):
    """Show the agent one toolchain, as on most machines, and let it install no other."""
    active = toolchain(NEWEST)
    sysroot = subprocess.run(
        ["rustup", "run", active, "rustc", "--print", "sysroot"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    home = directory / "rustup"
    tmp = directory / "tmp"
    (home / "toolchains").mkdir(parents=True)
    tmp.mkdir(parents=True)
    (home / "toolchains" / Path(sysroot).name).symlink_to(sysroot)
    return {
        "RUSTUP_HOME": str(home),
        "RUSTUP_TOOLCHAIN": Path(sysroot).name,
        "RUSTUP_DIST_SERVER": "http://127.0.0.1:9",
        "TMPDIR": str(tmp),
        "TMP": str(tmp),
        "TEMP": str(tmp),
    }


def skill_version():
    return (ROOT / "scripts/VERSION").read_text().strip()


def git_metadata():
    commit = subprocess.run(
        ["git", "-C", str(ROOT), "rev-parse", "HEAD"],
        capture_output=True,
        text=True,
    )
    dirty = subprocess.run(
        ["git", "-C", str(ROOT), "status", "--porcelain"],
        capture_output=True,
        text=True,
    )
    return {
        "git_commit": commit.stdout.strip() if commit.returncode == 0 else None,
        "git_dirty": bool(dirty.stdout.strip()) if dirty.returncode == 0 else None,
    }


def agent_version(agent):
    try:
        result = subprocess.run([agent, "--version"], capture_output=True, text=True, timeout=10)
    except (OSError, subprocess.TimeoutExpired):
        return None
    output = (result.stdout or result.stderr).strip()
    return output.splitlines()[0] if result.returncode == 0 and output else None


def target_metadata(declared):
    targets = {
        table["name"]: {"msrv": table["rust-version"], "edition": table["edition"]}
        for table in declared.values()
    }
    if len(declared) == 1:
        only = next(iter(declared.values()))
        msrv, edition = only["rust-version"], only["edition"]
    else:
        msrv = {table["name"]: table["rust-version"] for table in declared.values()}
        edition = {table["name"]: table["edition"] for table in declared.values()}
    return {"targets": targets, "target_msrv": msrv, "target_edition": edition}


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
    ignored = {"target", ".git"}

    def files(root):
        for directory, folders, names in os.walk(root):
            folders[:] = [name for name in folders if name not in ignored]
            base = Path(directory)
            for name in names:
                path = base / name
                if name not in ignored and path.is_file():
                    yield str(path.relative_to(root)), path.read_text(errors="replace")

    old = dict(files(before))
    changes = {name: text for name, text in files(after) if old.pop(name, None) != text}
    changes.update(dict.fromkeys(old))
    return dict(sorted(changes.items()))


def run(agent, model, baseline, case, timeout, metadata=None):
    """Return one record. An error says nothing about the skill, so it is not a failure."""
    _, declared = load(case)
    base_meta = {
        **(metadata or {}),
        "case": case.name,
        "arm": "without" if baseline else "with",
        "skill_enabled": not baseline,
        **target_metadata(declared),
    }
    with tempfile.TemporaryDirectory(prefix=PREFIX) as directory:
        project = Path(directory) / "project"
        shutil.copytree(case / "project", project)
        prompt = (case / "prompt.md").read_text().strip()
        started = time.monotonic()
        try:
            result = subprocess.run(
                command(agent, model, baseline, prompt, Path(directory)),
                cwd=project / (next(iter(declared)) if len(declared) == 1 else ""),
                env={**os.environ, **newest_only(Path(directory))},
                stdin=subprocess.DEVNULL,
                capture_output=True,
                text=True,
                timeout=timeout,
            )
        except subprocess.TimeoutExpired:
            reason = f"timed out after {timeout} s"
            return {
                **base_meta,
                "model": model,
                "status": "error",
                "reason": reason,
                "error": reason,
                "failed": {},
                "cli": False,
                "seconds": round(time.monotonic() - started),
                "input_tokens": None,
                "output_tokens": None,
                "changed_files": [],
                "files": {},
                "transcript": "",
            }

        found = re.search(r'"model":"([^"]+)"', result.stdout)
        edits = changed_files(case / "project", project)
        record = {
            **base_meta,
            "model": found[1] if found else model,
            "cli": used_cli(result.stdout, declared),
            "seconds": round(time.monotonic() - started),
            **usage(result.stdout),
            "changed_files": list(edits),
            "files": edits,
            "transcript": result.stdout,
        }
        if result.returncode != 0:
            reason = f"agent exited with {result.returncode}: {result.stderr.strip()[-300:]}"
        elif any("evals/cases/" in output for output in tool_outputs(result.stdout)):
            reason = "the agent saw the evaluation files"
        elif baseline and touched_skill(result.stdout, declared):
            reason = "the baseline used the skill"
        elif bypassed_toolchain(result.stdout):
            reason = "the agent bypassed the isolated toolchain"
        else:
            try:
                failed = grade(case, project, edits=edits)
            except subprocess.TimeoutExpired as error:
                reason = f"Cargo grading timed out after {error.timeout} s"
            else:
                status = "fail" if failed else "pass"
                return {"status": status, "failed": failed, "error": None, **record}
        return {"status": "error", "reason": reason, "error": reason, "failed": {}, **record}


def installed_skill(agent):
    return Path.home() / (".claude" if agent == "claude" else ".agents") / "skills" / SKILL


SYNCED_FILES = (
    "SKILL.md",
    "scripts/VERSION",
    "scripts/run-tool.sh",
    "references/conventions.md",
    "scripts/cli/Cargo.toml",
    "scripts/cli/src/main.rs",
    "scripts/cli/src/rules.rs",
    "scripts/cli/src/target.rs",
)


def preflight(agent, cases):
    """Stop before a paid call whose result would be meaningless."""
    installed = installed_skill(agent)
    for name in SYNCED_FILES:
        path = installed / name
        if not path.exists() or path.read_bytes() != (ROOT / name).read_bytes():
            raise SystemExit(f"install this checkout first: {path} differs from it")
    if (installed / "evals").exists():
        raise SystemExit(
            f"agents that search the installed skill would find the answers; hide them with:\n"
            f"  git -C {installed} sparse-checkout set --no-cone '/*' '!/evals/'"
        )
    for version in {NEWEST, *(t["rust-version"] for c in cases for t in load(c)[1].values())}:
        toolchain(version)
    subprocess.run(["sh", installed / "scripts/run-tool.sh", "--version"], check=True)


def summary(records):
    graded = [r for r in records if r["status"] != "error"]
    errors = [r for r in records if r["status"] == "error"]
    line = f"{sum(r['status'] == 'pass' for r in graded)}/{len(graded)} passed"
    line += f", {sum(r['cli'] for r in graded)} used the CLI"
    if graded:
        seconds = statistics.mean(r["seconds"] for r in graded)
        tokens_in = [r["input_tokens"] for r in graded if r["input_tokens"] is not None]
        tokens_out = [r["output_tokens"] for r in graded if r["output_tokens"] is not None]
        if tokens_in and tokens_out:
            line += f"; mean {statistics.mean(tokens_in):,.0f} tokens in, {statistics.mean(tokens_out):,.0f} out, {seconds:.0f} s"
        else:
            line += f"; mean {seconds:.0f} s"
    if errors:
        counts = collections.Counter(r.get("error") or r.get("reason") or "unknown" for r in errors)
        details = ", ".join(f"{count} {why}" for why, count in sorted(counts.items()))
        line += f" (excluded errors: {len(errors)} [{details}])"
    return line


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--agent", choices=["claude", "codex", "omp"], required=True)
    parser.add_argument("--model", help="a full ID; an alias may select another model")
    parser.add_argument("--case", action="append", help="case name; repeatable")
    parser.add_argument("--runs", type=int, default=1)
    parser.add_argument("--baseline", action="store_true", help="also run without the skill")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--timeout", type=int, default=600)
    parser.add_argument("--output", type=Path, help="directory for results and transcripts")
    options = parser.parse_args()

    cases = [CASES / name for name in options.case or sorted(p.name for p in CASES.iterdir())]
    preflight(options.agent, cases)
    metadata = {
        "skill_version": skill_version(),
        **git_metadata(),
        "agent": options.agent,
        "agent_version": agent_version(options.agent),
    }
    arms = ["with", "without"] if options.baseline else ["with"]
    jobs = [(case, arm) for case in cases for arm in arms for _ in range(options.runs)]

    def record(job):
        case, arm = job
        return run(
            options.agent,
            options.model,
            arm == "without",
            case,
            options.timeout,
            metadata=metadata,
        )

    with concurrent.futures.ThreadPoolExecutor(options.jobs) as pool:
        records = list(pool.map(record, jobs))

    for r in records:
        reasons = [f"{name} ({why})" for name, why in r.get("failed", {}).items()]
        if r.get("error"):
            reasons.append(r["error"])
        cli = "cli" if r["cli"] else "no-cli"
        print(r["case"], r["arm"], cli, r["status"].upper(), "; ".join(reasons))
    models = ", ".join(sorted({r.get("model") or "not reported" for r in records}))
    print(
        f"\n{options.agent} ({metadata['agent_version'] or 'version unknown'}), "
        f"model {models}, skill {metadata['skill_version']} @ {metadata['git_commit'] or 'unknown'}"
    )
    for case in cases:
        for arm in arms:
            group = [r for r in records if (r["case"], r["arm"]) == (case.name, arm)]
            print(f"{case.name} {arm}: {summary(group)}")
    for arm in arms:
        print(f"all {arm}: {summary([r for r in records if r['arm'] == arm])}")
    if options.output:
        options.output.mkdir(parents=True, exist_ok=True)
        for number, r in enumerate(records):
            path = options.output / f"{number:02}-{options.agent}-{r['case']}-{r['arm']}.jsonl"
            path.write_text(r.pop("transcript", ""))
        (options.output / f"{options.agent}.json").write_text(json.dumps(records, indent=2))
    raise SystemExit(any(r["status"] != "pass" for r in records if r["arm"] == "with"))


if __name__ == "__main__":
    main()
