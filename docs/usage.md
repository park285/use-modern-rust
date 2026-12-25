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

### JSON for other tools

`list` and `explain` accept `--format json` and print one document. Agents should keep the default text, which is shorter.

```sh
rust-guide list --file-path src/lib.rs --topic async --format json | jq -r '.rules[].id'
```

- `list`: `target` (`package`, `msrv`, `edition`, `toolchain`; `null` when unknown), `notes`, `rules` that the package may use, `withheld` rules that it may not, and `conventions`.
- `explain`: `rules`, each with `guidance`, `example`, and `source` as well.
- Each rule has `id`, `minimum_rust`, `minimum_edition` (`null` for any), `version_source` (`msrv`, or `msrv or toolchain` for settings that only the running Cargo reads), `recommendation` (`standard`, `conditional`, or `optional`), `topics`, and `summary`.

A failure prints a message to stderr and exits with status 1 in both formats.

## How versions are decided

The CLI reads `edition` and `rust-version` from `Cargo.toml`. If `rust-version` is missing, it withholds every feature that depends on it instead of guessing. A pinned `rust-toolchain.toml` only unlocks settings that the running Cargo alone reads.

A manifest that Cargo would reject for its version or Edition is an error here too. To ask about versions without a package, pass `--rust-version` and `--edition`.

## Troubleshooting

| Symptom | Fix |
|---|---|
| The agent does not use the skill | In Codex, set `omit_skill_descriptions = false` under `[features]` in `~/.codex/config.toml`, so that the model sees skill descriptions. In Claude Code, check that `skillOverrides` in `settings.json` does not list the skill. Otherwise call it by name. |
| The first run in a sandbox takes a moment every time | The sandbox cannot write to the cache, so the CLI is rebuilt in a temporary directory. Run it once outside the sandbox. |
| `requires rustc 1.85` | `rustup toolchain install 1.85 --profile minimal` |
| `the build failed; the first one downloads its dependencies` | The network was blocked. Run the CLI once outside the sandbox. |
| The output looks outdated after local edits | The build is cached by version. Raise the version as described in [maintenance](../references/maintenance.md). |
