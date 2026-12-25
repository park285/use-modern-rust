# use-modern-rust

An agent skill that gives a coding agent the Rust conventions and features that fit the package it is editing. A small bundled CLI reads the package's Edition and MSRV, then prints only the guidance for the topics at hand, so the agent neither suggests syntax the project cannot compile nor misses features it already could use.

It works with Claude Code, Codex CLI, and Oh My Pi (OMP) from one checkout. The feature list is audited through Rust 1.101.

## Requirements

- Linux, macOS, or WSL with `git` and a POSIX shell
- Rust 1.85 or newer to build the CLI. Your projects may use any toolchain.
- Network access for the first build, which downloads two small libraries (`toml` and `serde_json`) from crates.io

If your default toolchain is older, add 1.85 next to it. Your default does not change:

```sh
rustup toolchain install 1.85 --profile minimal
```

## Install

**With an AI agent.** Paste this into Claude Code, Codex, or OMP:

> Install the use-modern-rust skill by following docs/ai-install.md in https://github.com/park285/use-modern-rust

**By hand.** Clone once into the directory that Codex and OMP read, and link it for Claude Code:

```sh
git clone https://github.com/park285/use-modern-rust.git ~/.agents/skills/use-modern-rust
mkdir -p ~/.claude/skills
ln -s ~/.agents/skills/use-modern-rust ~/.claude/skills/use-modern-rust
sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh --version
```

The last command builds the CLI and prints its version. Run it once outside any agent sandbox so that the build is cached.

While the repository is private, the clone needs a GitHub account with access; `gh auth login` followed by `gh auth setup-git` sets that up.

## Use

Ask for Rust work as usual. Claude Code and OMP pick up the skill by themselves. Codex by default tells the model only the names of skills, so it often misses this one. To let it choose by description, add this to `~/.codex/config.toml`:

```toml
[features]
omit_skill_descriptions = false
```

To call the skill by name:

| Agent | Command |
|---|---|
| Claude Code | `/use-modern-rust` |
| Codex CLI | `$use-modern-rust` |
| OMP | `/skill:use-modern-rust` |

[Usage](docs/usage.md) covers the CLI, example requests, and troubleshooting.

## Update or remove

```sh
git -C ~/.agents/skills/use-modern-rust pull --ff-only
sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh --version
```

To remove the skill, delete the link, the checkout, and the build cache:

```sh
rm ~/.claude/skills/use-modern-rust
rm -rf ~/.agents/skills/use-modern-rust "${XDG_CACHE_HOME:-$HOME/.cache}/modern-rust-guidelines"
```

## Develop

[Maintenance](references/maintenance.md) explains where each rule lives, how to add one, and what to do for a new Rust release. `sh scripts/check-msrv.sh` runs the tests, including a comparison with real `cargo metadata` results. `sh scripts/check-rule-versions.sh` compiles a probe for every rule on the release it names and on the one before. `evals/run.py` gives small Rust tasks to Claude Code, Codex, and OMP, with and without the skill, and builds the results on the MSRV of each task.

## License

Licensed under either the [Apache License 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option. Unless you state otherwise, a contribution you submit is licensed the same way.

## Acknowledgements

The conventions in this skill draw on ideas from:

- [Microsoft Pragmatic Rust Guidelines](https://github.com/microsoft/rust-guidelines) ([MIT](https://github.com/microsoft/rust-guidelines/blob/main/LICENSE.md))
- [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html) ([CC BY 3.0](https://creativecommons.org/licenses/by/3.0/))

These ideas were selected, rewritten, and combined with our own engineering practices for this skill.
