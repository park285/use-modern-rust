# Usage

## Ask an agent

Describe the task; you do not need to name the skill.

- "Refactor `src/parser.rs` for readability without raising the MSRV."
- "Review the unsafe code in `crates/ffi`."
- "We raised the MSRV to 1.101. What can we simplify now?"
- "Make CI fail on warnings without throwing away the build cache."

The agent runs the CLI for the file it edits, reads the printed guidance, and applies what fits. Your repository's own instructions always win, and the skill tells the agent not to raise the MSRV, switch the Edition, or add dependencies unless you ask.

## Run the CLI yourself

```sh
alias rust-guide='sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh'

rust-guide list --file-path src/lib.rs --topic async,errors
rust-guide list --rust-version 1.81 --edition 2021 --topic cargo
rust-guide explain let_chains drop_guard
rust-guide info
```

- `list` prints the resolved package, the features it may use, the ones it may not use yet with the version they need, and the conventions for the topics. `--file-path` finds the nearest package, including values inherited from a workspace.
- `explain` prints a feature's requirement, limits, official release announcement, and an example where the syntax is new.
- `info` prints the audited Rust range.

Features marked `(conditional)` need the stated condition. Features marked `(optional)` are a matter of taste.

Run `rust-guide --help` for all options and topics.

## How versions are decided

The CLI reads `edition` and `rust-version` from `Cargo.toml`. If `rust-version` is missing, it withholds every feature that depends on it instead of guessing. A pinned `rust-toolchain.toml` only unlocks settings that the running Cargo alone reads.

It uses its own small TOML reader and reports an error for what it cannot read reliably, such as an inline `package = { ... }` table. In that case pass `--rust-version` and `--edition`.

## Troubleshooting

| Symptom | Fix |
|---|---|
| The agent does not use the skill | Call it by name once. In Codex, `omit_skill_descriptions = false` under `[features]` in `~/.codex/config.toml` also sends skill descriptions to the model, at the cost of a longer prompt. |
| The first run in a sandbox takes a moment every time | The sandbox cannot write to the cache, so the CLI is rebuilt in a temporary directory. Run it once outside the sandbox. |
| `requires rustc 1.101.0` | `rustup toolchain install 1.101.0 --profile minimal` |
| The output looks outdated after local edits | The build is cached by version. Raise the version as described in [maintenance](../references/maintenance.md). |
