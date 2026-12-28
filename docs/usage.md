# Usage

## Ask an agent

Describe the Rust task naturally; you do not need to name the skill when implicit skill matching is active.

- "Refactor `src/parser.rs` for readability without raising the MSRV."
- "Review the unsafe code in `crates/ffi`."
- "We raised the MSRV to 1.101. What can we simplify now?"
- "Make CI fail on warnings without invalidating the Cargo build cache."

The agent runs the bundled CLI for the package it is touching, reads the filtered features and conventions, and applies only what fits. Your repository's own instructions and public contracts always take precedence, and the skill instructs agents not to raise MSRV, change Edition, or add dependencies unasked.

## Run the CLI directly

```sh
alias rust-guide='sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh'

rust-guide list --file-path src/lib.rs --topic async,errors
rust-guide list --file-path src/lib.rs --since 1.85 --topic control-flow,collections --explain --no-conventions
rust-guide list --rust-version 1.81 --edition 2021 --topic cargo
rust-guide explain let_chains drop_guard
rust-guide info
```

- `list` resolves the nearest package (including `[workspace.package]` inheritance), prints compatible features, lists withheld newer features with their minimum version/Edition, and prints conventions for the requested topics (pass `--no-conventions` when querying additional packages in the same workspace with the same topics, `--since VERSION` to filter available rules to features introduced at or after `VERSION` while keeping withheld limits visible, and `--explain` on narrow queries to print full guidance, examples, and release links in one call). `--file-path` may point to a file that has not been created yet.
- `explain` prints a rule's version requirement, constraints, official Rust release blog link, and an executable example where syntax or imports are new.
- `info` prints the CLI version, build MSRV (`1.85`), rule and executable example counts, and audited Rust release range.

Features marked `(conditional)` apply only when their stated condition holds. Features marked `(optional)` are stylistic choices and do not justify churn in working code.

Run `rust-guide --help` for all options and topic names.

### JSON output for tooling

`list` and `explain` accept `--format json` and emit a single JSON object. Coding agents should usually keep the default text output, which uses fewer tokens.

```sh
rust-guide list --file-path src/lib.rs --topic async --format json | jq -r '.rules[].id'
```

- `list`: `target` (`package`, `msrv`, `edition`, `toolchain`; `null` when unknown), `notes`, `rules` (available; full `explain` entries when `--explain` is passed), `withheld` (unavailable on this target), and `conventions`.
- `explain`: `rules`, adding `guidance`, `example`, and `source` to each entry.
- Each rule summary carries `id`, `minimum_rust`, `minimum_msrv` (the lowest `rust-version` for which Cargo applies a toolchain rule; usually `null`), `minimum_edition` (`null` if any Edition works), `version_source` (`"msrv"` or `"msrv or toolchain"`), `recommendation` (`"standard"`, `"conditional"`, or `"optional"`), `topics`, `has_example`, and `summary`.

Invalid arguments or manifests write an error message to `stderr` and exit with status `1` in both formats.

## Version resolution

The CLI reads `edition` and `rust-version` from the nearest `Cargo.toml` (following `workspace = true` inheritance and `package.workspace`). When `rust-version` is omitted, every MSRV-gated rule is withheld rather than guessed. A numeric `rust-toolchain.toml` channel unlocks only Cargo-level configuration rules (`version_source: "msrv or toolchain"`), never source syntax or `Cargo.toml` manifest keys, and a rule with a `minimum_msrv` stays withheld when the declared MSRV is lower; floating channels such as `stable`, `beta`, or `nightly` are not treated as a specific version, and the host's installed `cargo` is never assumed to match CI. When querying `cargo` or `lints`, `list` prints a `Note:` stating which version governed Cargo-only rules, and accepts `--cargo-version VERSION` when CI pins a known Cargo release above the MSRV.

Note that the CLI's own build MSRV (`1.85`) is separate from the target crate's MSRV: the CLI can analyze crates targeting Rust `1.70`, `1.81`, `1.101`, or no declared MSRV at all.

## Cache, updates, and troubleshooting

`run-tool.sh` builds the CLI from the filesystem root with the oldest installed toolchain that is 1.85 or newer, or else with the default toolchain, and clears enclosing `RUSTFLAGS` / `CARGO_ENCODED_RUSTFLAGS` / `CARGO_BUILD_RUSTFLAGS`. A `rust-toolchain.toml` or `.cargo/config.toml` in the surrounding project has no effect on it.

Compiled binaries live in `${XDG_CACHE_HOME:-$HOME/.cache}/modern-rust-guidelines/<version>/modern-rust-guidelines`. Updating documentation or `SKILL.md` does not trigger a rebuild; updating `scripts/VERSION` (or setting `MODERN_RUST_GUIDELINES_REBUILD=1` during local development) rebuilds the binary. Remove `${XDG_CACHE_HOME:-$HOME/.cache}/modern-rust-guidelines` at any time to clear cached builds.

| Symptom | Fix |
|---|---|
| The agent does not pick up the skill | In Codex CLI, opt in with `omit_skill_descriptions = false` under `[features]` in `~/.codex/config.toml`, or invoke `$use-modern-rust` explicitly. In Claude Code, check that `skillOverrides` in `settings.json` does not disable `use-modern-rust`. |
| Runs inside a sandbox rebuild every time | The sandbox blocks writes to `${XDG_CACHE_HOME:-$HOME/.cache}`, so `run-tool.sh` falls back to a temporary directory. Run `run-tool.sh --version` once outside the sandbox to populate the cache. |
| ``feature `edition2024` is required`` or `requires rustc 1.85` | No installed toolchain can build the CLI. Run `rustup toolchain install 1.85 --profile minimal` (keeps your default toolchain unchanged). |
| `the build failed; the first one downloads its dependencies` | Network access was blocked on the initial build. Run `run-tool.sh --version` once outside the sandbox. |
| Local edits to `rules.rs` or `conventions.md` do not show up | Run with `MODERN_RUST_GUIDELINES_REBUILD=1` while testing locally, then bump `scripts/VERSION`, `scripts/cli/Cargo.toml`, and `scripts/cli/Cargo.lock` as described in [maintenance](../references/maintenance.md). |
