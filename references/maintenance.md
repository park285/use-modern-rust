# Maintaining this skill

## Where a rule lives

- `scripts/cli/src/rules.rs` holds every rule that depends on a Rust version, and `explain` is the only place for its details. `target.rs` resolves the package; it rarely changes with a release.
- `conventions.md` holds every rule that does not depend on a version. The CLI embeds it and prints a section when one of the topics in its heading is requested. `toolchain-upgrades.md` holds compiler patches and upgrade notes.
- The conventions are one set in our own terms: a principle in `SKILL.md` first, then a topic rule only for what the principle does not decide. Fold a new idea into the rule it belongs to instead of appending it.
- `scripts/examples` holds the code that `explain` prints, as a crate of its own because it needs the newest audited Rust. The CLI keeps the lowest `rust-version` that builds it, so that installing the skill needs no recent toolchain.
- The CLI depends on `toml` and `serde_json` only. Another dependency needs a reason that outweighs a longer first build, and must build on the same `rust-version`.
- Keep every rule usable in any Rust project. Repository names, paths, layouts, and gate commands belong in that repository's instructions.

## Adding a version-gated rule

Add one only when an official Rust release announces the feature as stable, the advice is broadly reusable and improves clarity, safety, diagnostics, compatibility, or a measured cost, and the text states when not to use it. Leave out unstable features, dependency advice, narrow API additions, and syntax churn.

- Mark a feature that only the running Cargo reads, such as `.cargo/config.toml` or a Cargo diagnostic, with `.toolchain()`. A manifest key stays on the MSRV, because every supported Cargo reads the manifest.
- Compile new syntax on Editions 2015, 2018, 2021, and 2024. If one rejects it, add `.edition(..)` and an entry in the `edition_gates_match_compiler_probes` test.
- Give a rule an example when its syntax or import is too new to be common knowledge. An example is a file in `scripts/examples/src/` with a test in `lib.rs`.
- Give every rule about source code a probe, `scripts/cli/probes/<id>.rs`, that uses each position and each API its text names. `scripts/check-rule-versions.sh` compiles it on the stated release and on the one before.
- A feature that reached a second place in a later release is a second rule with its own version, as with `use<..>` in traits and nested `offset_of!` paths. A convention that names a newer feature says from which release. `explain` links the announcement of the rule's release; the build fails until `announcement_date` knows its date.

## Evaluating with real agents

`evals/run.py` gives the same task to Claude Code, Codex, or OMP; `--baseline` repeats it with only this skill switched off. Each run is a model call on your account. Run it after a change to `SKILL.md`, its description, or the CLI output, and add a case when an agent misused a rule. Both `evals/` and the maintenance scripts live in the development repository and are omitted from lightweight user archives.

- The agents load the installed skill, so install the change first. Keep `evals/` out of that copy, because agents search the skill directory and would find the answers: `git -C ~/.agents/skills/use-modern-rust sparse-checkout set --no-cone '/*' '!/evals/'`.
- The agent sees an isolated `RUSTUP_HOME` with only the newest audited toolchain and a private `TMPDIR`. The grader builds a copy of the result at another path, on each package's declared MSRV (resolving `[workspace.package]` inheritance), so each of those toolchains must be installed on the host.
- A run ends as `PASS`, `FAIL` with the reason, or `ERROR` (excluded from pass/fail rates and reported separately) when it says nothing about the skill: a timeout, a non-zero agent exit, an agent that saw `evals/cases/`, a baseline run that read the skill anyway, or a run that bypassed the isolated `RUSTUP_HOME`. `cli` counts both text headers and `--format json` answers for a declared package; reading `SKILL.md` alone is `no-cli`.
- `--output DIR` writes per-run `.jsonl` transcripts and `<agent>.json` with the skill version, Git commit, agent version, actual model, target MSRVs and Editions, elapsed seconds, tokens when reported, and changed files. Compare rates across multiple runs with `--runs`.
- Grade the result, not its wording: prefer a build, a test, or the binary to a text pattern. `checks.json` lists `"packages"` for multi-crate cases, optional `"keep_dependencies": true`, and `"answers"` mapping `"unchanged"`, at least one passing answer (`[]`), and each mistake the case targets to the checks it must fail.
- Each grading Cargo command has a 60-second limit. A timeout stops its process group and counts as `ERROR`, not a failed answer or a detected regression.
- For a single library, `forbid_unsafe` rejects unsafe code before running tests. `compile_fail` maps targets in `hidden/tests/` to acceptable compiler error codes for invalid downstream uses. Keep one invalid operation per target. These type checks can still run without executing a rejected answer.
- Put a separate downstream build in `hidden/consumer/Cargo.toml` when the test harness itself supplies facilities the caller must not need, such as `std` or a global allocator.
- For a tests-only task, `test_target` names the submitted integration test in `tests/`. It must pass against the original library and report a failed test for each replacement `src/lib.rs` in `regressions/*.rs`. Build errors do not count as detected regressions.
- `keep_files` lists unrelated files an edit must leave unchanged. For a review-only task, `review` lists the expected lines in `review.txt` (order independent). Grade the findings, not whether the deliberately flawed input compiles. No source edits are allowed.
- After a change to `run.py` or a case, run `uv run --no-project python evals/test_run.py`. It grades those answers and calls no agent.

## New Rust release

1. Read the announcement, the release notes, and the Cargo changelog, and check the Rust blog for patch, rustup, and security posts since the audit date that `info` prints.
2. Write the probe first and compile it with the new and the previous toolchain, for each behavior the text will claim.
3. Add rules, newest first, and upgrade notes. Update `AUDITED_THROUGH` and `AUDIT_DATE`.
4. Set the same new version in `scripts/VERSION`, `Cargo.toml`, and `Cargo.lock`. The wrapper caches the binary by version, so an edit to `conventions.md` needs this too.
5. Set `rust-version` in `scripts/examples` to the audited release, and update that release in `README.md`. When the `rust-version` of the CLI changes, update it there and in `docs/`.
6. Run `scripts/check-msrv.sh` and `scripts/check-rule-versions.sh`, then `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` in `scripts/cli` and `scripts/examples`. Set `CARGO_TARGET_DIR` outside the skill. rustfmt skips the rule table when a line is very long, so keep one argument per line by hand.

## Reviewed and left out

- 1.101: `Vec::try_remove`, `String::into_chars`, `CStr::display`, the `fmt` builder `*_with` methods, `NonZero` conversions, funnel shifts, `try_cast_aligned`, pointer `cast_slice`, `#[inline(always)]` with `#[target_feature]`, `build.profile`, `install.profile`, and `-Cembed-metadata`. The Clippy changelog had no 1.101 section on 2026-12-25.
- 1.100: the `Allocator` API, `conjure_zst`, `UnsafeCell` accessors, `extern "custom"`, `Box::take`, `Vec::from_fn`, `bool::toggle`, and the `map` methods on `Box`, `Rc`, and `Arc`.
