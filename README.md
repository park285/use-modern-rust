# use-modern-rust

A Rust coding skill for AI agents that helps them write modern, idiomatic Rust while preserving the project's minimum supported Rust version (MSRV), Edition, and existing behavior.

The bundled CLI reads Cargo manifests and workspace inheritance, selects compatible language, standard library, and Cargo features, and provides topic-specific engineering guidance with official release references. The guideline set is audited through Rust 1.101.

Works with Claude Code, Codex CLI, and Oh My Pi (OMP).

## Features

- MSRV- and Edition-aware Rust guidance
- Cargo workspace inheritance support
- Topic-specific coding conventions
- Version-gated language, standard library, and Cargo features
- Official Rust release references
- Compiler-verified source feature boundaries
- Executable examples
- Text and JSON output
- Evaluation tooling that runs real agents with and without the skill, with [published results](docs/evaluation.md)

## Scope and limitations

- This skill gives engineering guidance to AI coding agents; it does not parse full Rust programs or automatically rewrite source trees on its own.
- It does not replace `rustc`, Clippy, `rustfmt`, Miri, or your test suite.
- The registered guidelines cover a curated set of high-signal features rather than every Rust API, and cannot guarantee that an AI agent will make no compatibility or logic mistakes. For the APIs they omit, the skill tells the agent to check its edit with the MSRV toolchain or `clippy::incompatible_msrv`; keep one of them in your CI as well.
- Repository instructions and observable contracts always take precedence over this skill.
- Independent open-source project; not affiliated with, sponsored by, or endorsed by The Rust Foundation, Microsoft, Google, Chromium, or JetBrains.

## Evaluation

Claude Code with `claude-haiku-5-5` worked on 25 tasks, three times each with the skill and three times without it. These are the graded runs that passed:

| Tasks | With the skill | Without it |
|---|---|---|
| All 25 | 61 of 73 (84%) | 57 of 74 (77%) |
| 5 tasks with a package on Rust 1.101 | 10 of 15 (67%) | 4 of 14 (29%) |
| 20 tasks on Rust 1.81 or 1.85 | 51 of 58 (88%) | 53 of 60 (88%) |

The gain came from tasks that call for library features of Rust 1.100 and 1.101; on older MSRVs the skill made no measurable difference. The sample is small, and the agent loaded the skill in only 40 of the 75 runs that offered it. See [Evaluation](docs/evaluation.md) for the setup, limits, and results by task.

## Requirements

- Linux, macOS, or WSL with `git` and a POSIX shell (`sh`)
- Rust 1.85 or newer to build the bundled CLI. The projects you analyze or edit may target any Rust version or MSRV.
- Network access on the first CLI build only, which downloads `toml` and `serde_json` from crates.io

If your default toolchain is older than 1.85, install 1.85 beside it. Your default toolchain does not change, and the wrapper selects 1.85 automatically:

```sh
rustup toolchain install 1.85 --profile minimal
```

## Install

**With an AI agent.** Paste this into Claude Code, Codex CLI, or OMP:

> Install the use-modern-rust skill by following docs/ai-install.md in https://github.com/park285/use-modern-rust

**User-wide by hand.** Clone once into `~/.agents/skills/use-modern-rust` (read directly by Codex CLI and OMP), link it for Claude Code, and build the cached CLI binary once outside any agent sandbox:

```sh
mkdir -p ~/.agents/skills ~/.claude/skills
git clone https://github.com/park285/use-modern-rust.git ~/.agents/skills/use-modern-rust
ln -s ~/.agents/skills/use-modern-rust ~/.claude/skills/use-modern-rust
sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh --version
```

To pin a specific tagged release instead of tracking `main`, pass `--branch <tag>` to `git clone` (for example `--branch v0.6.7`) or extract a release archive from [GitHub Releases](https://github.com/park285/use-modern-rust/releases).

To omit the evaluation cases (`evals/`) from your installed checkout—recommended for a leaner checkout and required before running `evals/run.py` so agents cannot stumble onto benchmark answers—enable sparse checkout:

```sh
git -C ~/.agents/skills/use-modern-rust sparse-checkout set --no-cone '/*' '!/evals/'
```

Release archives built with `git archive` also exclude `evals/`, compiler probes, and maintainer-only test scripts while keeping every file needed to build and run the CLI.

**Per-project install.** Clone into `<repo>/.agents/skills/use-modern-rust` and, for Claude Code, link `<repo>/.claude/skills/use-modern-rust` to it. Both `scripts/cli` and `scripts/examples` declare their own `[workspace]` table so placing the checkout inside a Cargo workspace does not alter workspace resolution. The CLI build also ignores the project's `rust-toolchain.toml` and `.cargo/config.toml`.

## Use

Ask for Rust work as usual. Claude Code and OMP pick up the skill from its description automatically. Codex CLI sends only skill names by default; to let it match descriptions too, optionally add this to `~/.codex/config.toml`:

```toml
[features]
omit_skill_descriptions = false
```

To invoke the skill explicitly:

| Agent | Command |
|---|---|
| Claude Code | `/use-modern-rust` |
| Codex CLI | `$use-modern-rust` |
| OMP | `/skill:use-modern-rust` |

See [Usage](docs/usage.md) for direct CLI options, JSON output, version resolution rules, and troubleshooting.

## Update, cache, and remove

Update an existing Git checkout and rebuild the binary when `scripts/VERSION` changes:

```sh
git -C ~/.agents/skills/use-modern-rust pull --ff-only
sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh --version
```

Compiled binaries are cached by version under `${XDG_CACHE_HOME:-$HOME/.cache}/modern-rust-guidelines`. If the cache directory is read-only (for example inside a strict sandbox), `run-tool.sh` builds in a temporary directory for that invocation. Clear the cache at any time by removing that directory:

```sh
rm -rf "${XDG_CACHE_HOME:-$HOME/.cache}/modern-rust-guidelines"
```

To uninstall completely, remove the Claude Code symlink, the checkout, and the cache:

```sh
rm -f ~/.claude/skills/use-modern-rust
rm -rf ~/.agents/skills/use-modern-rust "${XDG_CACHE_HOME:-$HOME/.cache}/modern-rust-guidelines"
```

## Develop

See [CONTRIBUTING.md](CONTRIBUTING.md), [CHANGELOG.md](CHANGELOG.md), and [Maintenance](references/maintenance.md) for rule criteria, release audits, and repository checks (`scripts/check-msrv.sh`, `scripts/check-rule-versions.sh`, and `evals/test_run.py` in the full Git repository).

## License

Licensed under either the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this repository shall be dual licensed as above, without any additional terms or conditions.

## Acknowledgements

The conventions in this skill draw on ideas from:

- [Microsoft Pragmatic Rust Guidelines](https://github.com/microsoft/rust-guidelines) ([MIT](https://github.com/microsoft/rust-guidelines/blob/main/LICENSE.md))
- [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html) ([CC BY 3.0](https://creativecommons.org/licenses/by/3.0/))
- [Chromium Unsafe Rust Guidelines](https://chromium.googlesource.com/chromium/src/+/HEAD/docs/rust/unsafe.md) ([BSD-3-Clause](https://chromium.googlesource.com/chromium/src/+/HEAD/LICENSE))

The [source map](references/sources.md) explains how these ideas were adapted for the skill.
