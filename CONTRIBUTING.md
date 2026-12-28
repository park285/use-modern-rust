# Contributing to `use-modern-rust`

Thank you for helping improve `use-modern-rust`. The goal of this repository is to give AI coding agents accurate, concise, MSRV- and Edition-aware Rust guidance that works across any Rust project without imposing repository-specific policies or unrequested churn.

See [references/maintenance.md](references/maintenance.md) for the architecture overview and the step-by-step checklist for auditing a new Rust release.

## Adding or updating version-gated rules

Version-gated rules live in `scripts/cli/src/rules.rs`.

- **Inclusion bar.** Add a rule only after an official Rust release stabilizes the feature and only when the guidance is broadly applicable across Rust codebases (improving clarity, safety, diagnostics, compatibility, or a measured cost). Omit unstable features, crate-specific advice, minor stdlib additions that need no usage caveat, and purely cosmetic churn.
- **Explicit constraints.** Choose `Standard`, `Conditional`, or `Optional` carefully, and state in `guidance` when *not* to apply the feature (for example, public API bounds, `&self` concurrency contracts, or `no_std` limits).
- **Official source.** Record the official `blog.rust-lang.org` release announcement date in `announcement_date` so `explain` prints a verified link.
- **Gate selection.** Keep source syntax and `Cargo.toml` manifest keys on `Gate::Msrv` (the default). Use `.toolchain()` (`Gate::Toolchain`) only for `.cargo/config.toml` keys or Cargo diagnostics that depend on the running Cargo binary, and add `.msrv_floor(..)` when Cargo ignores the feature below some `rust-version`. If such a rule mentions a manifest key, its guidance must state the MSRV that the key needs.
- **Compiler probes.** Every source-code rule (`!id.starts_with("cargo_")`) requires `scripts/cli/probes/<id>.rs` with header `// since 1.<minor>, edition <year>`. Verify that it compiles on the stated release and fails on the previous release (and on the previous Edition when `.edition(..)` is set):
  ```sh
  sh scripts/check-rule-versions.sh --verbose <rule_id>
  ```
- **Cargo checks.** Every `cargo_` rule requires a line and a check function in `scripts/check-rule-versions.sh` for each version its guidance depends on. A unit test rejects a rule without one.
- **Executable examples.** Add an example under `scripts/examples/src/<id>.rs` with a unit test in `scripts/examples/src/lib.rs` when the syntax or import path is new enough that agents frequently miswrite it.

## Changing general conventions

Version-independent conventions live in `references/conventions.md` and top-level principles in `SKILL.md`.

- Keep every rule portable across libraries, applications, FFI crates, workspaces, and `#![no_std]` projects. Preserve the priority rule that repository instructions and observable contracts outrank this skill.
- Distinguish hard soundness and contract invariants (no undefined behavior, respect MSRV/Edition, preserve public APIs, keep errors and ambiguous outcomes visible, document `unsafe` preconditions, redact secrets) from context-dependent design preferences (`Prefer ...`, `Avoid ... unless ...`).
- Fold improvements into the existing topic section rather than appending redundant bullets. Every line inside a section body in `references/conventions.md` must be a single `- ` bullet line (validated by `rules::tests::every_topic_has_content_and_every_heading_names_topics`).
- Because `references/conventions.md` and `scripts/examples/src/*.rs` are embedded into the CLI binary via `include_str!`, bump `scripts/VERSION`, `scripts/cli/Cargo.toml`, and `scripts/cli/Cargo.lock` together whenever they change, and add a matching section to `CHANGELOG.md`. CI rejects a version without one.

## Adding evaluation cases

Evaluation cases live under `evals/cases/<case-name>/`.

- Keep each case small, self-contained, and free of external network dependencies so `cargo build --offline` and `cargo test --offline` succeed on the declared MSRV.
- Never include personal paths, private repository names, proprietary APIs, or organization-specific policies.
- Prefer grading observable behavior (`hidden/tests/behavior.rs`), MSRV compilation, and binary properties over brittle text patterns.
- Provide `answers/` covering at least one passing solution (`[]`), `"unchanged"`, and each target failure mode listed in `checks.json`.

## Running checks locally

Set `CARGO_TARGET_DIR` outside the repository so local build directories do not pollute the checkout, and run:

```sh
# CLI (on build MSRV 1.85) and executable examples (on newest audited Rust)
sh scripts/check-msrv.sh

# Every rule on its release and on the one before (about 30 toolchains, 17 GB); prints the install command
RUSTUP_HOME=/path/to/spare/rustup sh scripts/check-rule-versions.sh

# Formatting and Clippy
(cd scripts/cli && cargo fmt --check && CARGO_TARGET_DIR=/tmp/umr-cli cargo clippy --locked --all-targets -- -D warnings)
(cd scripts/examples && cargo fmt --check && CARGO_TARGET_DIR=/tmp/umr-examples cargo clippy --locked --all-targets -- -D warnings)

# Evaluation grader self-tests (no model API calls)
python3 evals/test_run.py -v
```

Do not run `evals/run.py` in automated checks unless explicitly benchmarking real agents, as it invokes paid model sessions on the caller's account.

## License

By submitting a contribution, you agree that your contribution is dual licensed under `MIT OR Apache-2.0`, matching [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE), unless you explicitly state otherwise.
