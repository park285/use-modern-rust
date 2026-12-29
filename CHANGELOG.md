# Changelog

Notable changes to `use-modern-rust` are documented in this file.

## v0.6.12 — 2026-12-29

### Version-gated rules and executable examples
- Added 13 missing high-signal version-gated rules with compiler probes and executable examples: `pointer_try_cast_aligned` (1.101), `cstr_display` (1.101), `debug_closure_helpers` (1.101), `allocator_api` (1.100), `atomic_update` (1.95), `fmt_from_fn` (1.93), `slice_as_array` (1.93), `rwlock_downgrade` (1.92), `new_zeroed_alloc` (1.92), `fs_exists` (1.81), `split_at_checked` (1.80), `path_absolute` (1.79), and `file_create_new` (1.77).
- Reached 100% example coverage across all 66 curated rules by also adding examples for `cfg_attributes_in_asm`, `std_lazy_cell_lock`, `c_string_literals`, `std_offset_of`, and `std_once_cell_lock`.
- Eliminated Edition 2018+/2024 and newer-Rust anchoring in examples: restored Edition 2015–compatible `std::` paths on `edition: 2015` rules, updated `lint_expect` from `#[expect(dead_code)]` (whose expectation warning Rust 1.100 silenced) to an actively firing `unused_variables` expectation with a unit test, annotated version boundaries in `integer_format_into` and `precise_impl_trait_captures`, and extended `scripts/check-rule-versions.sh` to compile each rule's example on its declared release and Edition.
- Fixed correctness and enriched examples across `file_lock` (unwind-safe unlock guard + shared locks), `io_pipe` (concurrent `thread::scope` draining + merged `Stdio`), `macro_expr_2021` (Edition 2024 arm ordering), `async_closures` (capture-lending closures), `async_fn_in_trait` (public `+ Send` contrast), `sync_view` (`&self` + `as_pin_mut` + `into_inner`), `drop_guard` (value-returning `dismiss` + named-binding caveat), `get_disjoint_mut`, `maybe_uninit_slice`, `extern_c_unwind`, `owned_lossy_utf8`, `raw_pointer_layout`, `strict_provenance`, `raw_borrow_operators`, `unsafe_attributes`, `unsafe_extern_blocks`, `slice_split_once`, `slice_as_chunks`, `slice_array_windows`, `trim_prefix_suffix`, `let_chains`, `if_let_guards`, `cfg_select`, `precise_captures_in_traits`, `associated_type_bounds`, `const_generic_inference`, `trait_upcasting`, `core_range_types`, `assert_matches`, `algebraic_float_ops`, `optimize_attribute`, `strict_integer_ops`, `inline_const`, `never_type`, and all 6 Cargo TOML examples.

## v0.6.11 — 2026-12-29

### Guidelines and rulepack
- Added 11 version-gated rules with compiler probes covering previously unrepresented topics and `clippy::incompatible_msrv` blind spots: `maybe_uninit_slice` (1.93), `file_lock` (1.89), `slice_as_chunks` (1.88), `io_pipe` (1.87), `strict_provenance` (1.84), `macro_expr_2021` (1.83), `exclusive_range_patterns` (1.80), `inline_const` (1.79), `associated_type_bounds` (1.79), `diagnostic_on_unimplemented` (1.78), and `extern_c_unwind` (1.71).
- Filled version-independent convention gaps across all 20 topics (adding `arithmetic`, `collections`, and `platform` sections and expanding 9 other topics) and tightened `SKILL.md` and `references/conventions.md` for higher token density.
- Expanded verified examples from 9 to 48 (42 compiled Rust examples in `scripts/examples/src/` plus 6 TOML-validated Cargo configuration examples in `scripts/examples/cargo/`), with unit tests verifying 1:1 embedding and complete topic coverage.

### CLI and performance
- Added `--since VERSION` (with a diagnostic note when newer than the target ceiling) and `--explain` to `list`, added `has_example` to JSON rule summaries and example counts to `info`, and deduplicated `--topic` inputs and repeated `explain` IDs.
- Switched topic matching to a compile-time `u32` bitmask (`TopicSet`), replaced `requirement`/`announcement` and `Do not use here:` formatting with zero-allocation `Display`/streaming writes, streamed JSON with `serde_json::to_writer` into `BufWriter`, and short-circuited `workspace.exclude` checks in `target.rs` before filesystem canonicalization.
- Tuned `scripts/cli` release builds (`opt-level = "z"`, `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "abort"`), eliminated all subshells and external forks on cache hits in `scripts/run-tool.sh`, reused a shared `build/target` cache directory across versions, and cleared enclosing `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, and `CARGO_BUILD_RUSTFLAGS`.

## v0.6.10 — 2026-12-29

### Guidelines
- Withheld `cargo_unused_dependencies` below MSRV 1.79, where Cargo does not report unused dependencies, and stated the MSRV that `[lints.cargo]` needs. The earlier text could lead to a manifest that Cargo 1.74 to 1.78 cannot parse.
- Added `cargo_msrv_resolver` (Cargo 1.84) and `core_error` (Rust 1.81).
- Told agents to check APIs that the list omits with the MSRV toolchain or `clippy::incompatible_msrv`, and named what Clippy misses.
- Recorded the features left out of releases 1.70 to 1.99 and the reasons.

### CLI and compatibility
- Built the CLI outside the surrounding project, so that its `rust-toolchain.toml`, `.cargo/config.toml`, and `build.target` no longer break a per-project install.
- Selected the oldest installed toolchain that can build the CLI instead of 1.85 only.
- Added `minimum_msrv` to each rule in the JSON output.

### Verification
- Ran every rule on its release and on the one before on each push. The manual job had never run and contained a check for `cargo_lints_table` that always failed.
- Checked every Cargo rule instead of two, and made a missing check a test failure.
- Compared the newest section of this file with `scripts/VERSION` in CI.
- Published the first full evaluation with and without the skill in `docs/evaluation.md`.

## v0.6.9 — 2026-12-26

There is no v0.6.8.

- Distinguish why `unsafe` is necessary from why it is sound, including separate `Send` and `Sync` obligations. Check invariants beyond constructors and preserve downstream API contracts beyond signatures.
- Clarify API design, macro expansion, dynamic library ownership, and independent test expectations. See the [source map](references/sources.md).
- Recommend `Waker::noop()` on Rust 1.85+ only when polling does not depend on wake notifications.
- Follow repository guidance and consistent nearby style before applying fallback preferences. Keep correctness, soundness and MSRV issues in scope for reviews.
- Add offline evaluations for safety, compatibility, regression tests, local conventions and review findings. Bound Cargo grading time and distinguish timeouts from failed answers.

## v0.6.7 — 2026-12-26

### Guidelines, CLI, and packaging
- Refined the `async, concurrency` timeout convention so it distinguishes timing out a wait on a separately spawned task from dropping an inline `Future` that cancels the operation on drop.
- Added explicit `Note:` reporting of the Cargo-only version basis when `cargo` or `lints` topics are queried, along with an optional `--cargo-version VERSION` flag for projects whose CI pins a known Cargo release above the MSRV while keeping the conservative default.
- Included `CONTRIBUTING.md` and `CHANGELOG.md` in `git archive` distributions so relative links in `README.md` work offline, and added automated archive Markdown link verification in CI.

## v0.6.6 — 2026-12-26

### Guidelines and optimization
- Generalized `references/conventions.md` for broad open-source use: structured async task ownership now allows intentional detached lifetimes, cooperative yielding is guided by measurement rather than a fixed microsecond range, pre-`main` initialization recognizes platform/runtime/FFI requirements, `catch_unwind` explicitly covers FFI and worker isolation boundaries, and Cargo feature rules clarify additive `std` features while preserving `#![no_std]` crates.
- Removed the hardcoded Korean reporting prompt from `agents/openai.yaml` so response language follows the user's conversation and environment.
- Tightened `SKILL.md` and `references/conventions.md` prose and added `--no-conventions` to `list` so multi-package workspace checks do not repeat version-independent sections.

### CLI and verification
- Improved symlink resolution in `target.rs` across symlinked workspaces, symlinked member directories, symlinked source files, and not-yet-created files, with `cargo metadata` comparison tests.
- Added `MODERN_RUST_GUIDELINES_REBUILD=1` to `scripts/run-tool.sh` for forced local rebuilds and flexible `rustup` patch-version toolchain matching across `run-tool.sh`, `check-msrv.sh`, and `check-rule-versions.sh`.
- Extended `scripts/check-rule-versions.sh` to verify Edition boundaries on edition-gated rules, Cargo manifest boundaries (`cargo_trim_paths`, `cargo_lints_table`), and selective per-rule invocations.

### Installation, distribution, and maintenance
- Updated `README.md`, `docs/ai-install.md`, and `docs/usage.md` for public HTTPS cloning, user-wide vs per-project installation, cache management, scope/limitations, and Chromium Unsafe Rust Guidelines attribution.
- Added `.gitattributes` `export-ignore` rules so `git archive` produces a lightweight user archive without `evals/`, compiler probes, or maintainer scripts while keeping all `include_str!` sources.
- Added `CONTRIBUTING.md`, `CHANGELOG.md`, and GitHub Actions CI (`.github/workflows/ci.yml`).

### Evaluation system
- Updated `evals/run.py` `used_cli()` to validate `--format json` CLI responses (`target`, `rules`, `withheld`, `conventions`), including multi-line formatted JSON, with regression tests across Claude Code, Codex CLI, and OMP.
- Added `[workspace.package]` inheritance resolution, `keep_dependencies` checks, isolated per-run `TMPDIR`, baseline skill-leak and toolchain-isolation bypass classification (`ERROR`), and reproducibility metadata (`skill_version`, `git_commit`, `agent_version`, targets, changed files, tokens) to `evals/run.py`.
- Expanded the benchmark suite to 12 cases with `c-driver`, `repeated-fallback`, `mixed-workspace` (workspace inheritance), `conditional-sync-view`, `async-send-bound`, `preserve-unknown-outcome`, `shutdown-ownership`, and `no-std`.

## v0.6.5 — 2026-12-26

### Fixes
- Renamed `Inbox::next` to `Inbox::receive` in the `sync_view` executable example so `scripts/examples` passes Clippy (`should_implement_trait`) cleanly.
- Upgraded `evals/run.py` to compile and test candidate answers directly on each task's declared MSRV toolchain, ignore feature names inside comments/strings, inspect release binaries for leaked build paths, and test the grader itself with `evals/test_run.py`.
- Added `Acknowledgements` to `README.md`.

## v0.6.4 — 2026-12-26

### CLI and compatibility
- Added `--format json` to `list` and `explain` while keeping concise text output as the default.
- Replaced the custom TOML parser with the `toml` crate (`1.2.3`) for full inline-table, dotted-key, and multi-line string compatibility, verified against `cargo metadata`.
- Split executable examples into `scripts/examples` (Rust `1.101`) so the bundled CLI's own build MSRV drops to Rust `1.85`, and added standalone `[workspace]` tables so project-local installs stay isolated from parent workspaces.
- Split `nested_offset_of` (`1.82`) from `std_offset_of` (`1.77`), fixed `Path::trim_prefix` guidance and `1.81` lint `reason` metadata, and added `scripts/cli/probes/` with `scripts/check-rule-versions.sh`.
- Adopted `MIT OR Apache-2.0` dual licensing.

## v0.6.3 — 2026-12-26

### Features
- Added `docs/ai-install.md`, `docs/usage.md`, and real-agent baseline evaluation (`evals/`).
- Added executable examples for newer syntax and library APIs.

## v0.6.2 — 2026-12-25

### CLI
- Migrated `scripts/cli` to Rust Edition 2024.

## v0.6.1 — 2026-12-25

### Fixes
- Handled `BrokenPipe` cleanly when downstream readers such as `head` close stdout early.

## v0.6.0 — 2026-12-25

### Initial release
- Initial `use-modern-rust` skill and bundled CLI audited from Rust `1.70` through Rust `1.101`, with topic-filtered conventions and version-gated guidelines.
