# Maintaining this skill

## Where a rule lives

- `scripts/cli/src/rules.rs` holds every rule that depends on a Rust version, and `explain` is the only place for its details. `target.rs` and `toml.rs` resolve the package; they rarely change with a release.
- `conventions.md` holds every rule that does not depend on a version. The CLI embeds it and prints a section when one of the topics in its heading is requested. `toolchain-upgrades.md` holds compiler patches and upgrade notes.
- The conventions are one set in our own terms: a principle in `SKILL.md` first, then a topic rule only for what the principle does not decide. Fold a new idea into the rule it belongs to instead of appending it. Some ideas came from the Microsoft Pragmatic Rust Guidelines (MIT) and the Google Rust Style Guide (CC-BY 3.0); do not track those documents or restore their structure.
- Keep every rule usable in any Rust project. Repository names, paths, layouts, and gate commands belong in that repository's instructions.

## Adding a version-gated rule

Add one only when an official Rust release announces the feature as stable, the advice is broadly reusable and improves clarity, safety, diagnostics, compatibility, or a measured cost, and the text states when not to use it. Leave out unstable features, dependency advice, narrow API additions, and syntax churn.

- Mark a feature that only the running Cargo reads, such as `.cargo/config.toml` or a Cargo diagnostic, with `.toolchain()`. A manifest key stays on the MSRV, because every supported Cargo reads the manifest.
- Compile new syntax on Editions 2015, 2018, 2021, and 2024. If one rejects it, add `.edition(..)` and an entry in the `edition_gates_match_compiler_probes` test.
- Give a rule an example when its syntax or import is too new to be common knowledge. An example is a file in `src/examples/` that a test runs.
- A feature that reached a second place in a later release is a second rule with its own version. `explain` links the announcement of the rule's release; the build fails until `announcement_date` knows its date.

## Evaluating with real agents

`evals/run.py` gives the same task to Claude Code, Codex, or OMP and grades the edited package with Cargo; `--baseline` repeats it without the skill. Each run is a model call on your account. Run it after a change to `SKILL.md`, its description, or the CLI output, and add a case when an agent misused a rule. The agents load the installed skill, so install the change first.

## New Rust release

1. Read the announcement, the release notes, and the Cargo changelog, and check the Rust blog for patch, rustup, and security posts since the audit date that `info` prints.
2. Compile a probe with the new and the previous toolchain for each behavior the text will claim.
3. Add rules, newest first, and upgrade notes. Update `AUDITED_THROUGH` and `AUDIT_DATE`.
4. Set the same new version in `scripts/VERSION`, `Cargo.toml`, and `Cargo.lock`. The wrapper caches the binary by version, so an edit to `conventions.md` needs this too.
5. Update the audited release in `README.md`, and the required toolchain there and in `docs/` when `rust-version` changes.
6. Run `scripts/check-msrv.sh`, then `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` in `scripts/cli`. Set `CARGO_TARGET_DIR` outside the skill. rustfmt skips the rule table when a line is very long, so keep one argument per line by hand.

## Reviewed and left out

- 1.101: `Vec::try_remove`, `String::into_chars`, `CStr::display`, the `fmt` builder `*_with` methods, `NonZero` conversions, funnel shifts, `try_cast_aligned`, pointer `cast_slice`, `#[inline(always)]` with `#[target_feature]`, `build.profile`, `install.profile`, and `-Cembed-metadata`. The Clippy changelog had no 1.101 section on 2026-12-25.
- 1.100: the `Allocator` API, `conjure_zst`, `UnsafeCell` accessors, `extern "custom"`, `Box::take`, `Vec::from_fn`, `bool::toggle`, and the `map` methods on `Box`, `Rc`, and `Arc`.
