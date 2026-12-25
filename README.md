# use-modern-rust

An agent skill that gives a coding agent the Rust conventions and features that fit the package it is editing. A small bundled CLI reads the package's Edition and MSRV, then prints only the guidance for the topics at hand, so the agent neither suggests syntax the project cannot compile nor misses features it already could use.

It works with Claude Code, Codex CLI, and Oh My Pi (OMP) from one checkout. The feature list is audited through Rust 1.101.

## Requirements

- Linux, macOS, or WSL with `git` and a POSIX shell
- Rust 1.101.0 or newer to build the CLI. It has no dependencies, and your projects may use any older toolchain.

If your default toolchain is older, add 1.101.0 next to it. Your default does not change:

```sh
rustup toolchain install 1.101.0 --profile minimal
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

Ask for Rust work as usual; the agent picks up the skill by itself. To call it by name:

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

[Maintenance](references/maintenance.md) explains where each rule lives, how to add one, and what to do for a new Rust release. `sh scripts/check-msrv.sh` runs the tests on the declared toolchain, including a comparison with real `cargo metadata` results. `evals/run.py` measures how Claude Code, Codex, and OMP do on small Rust tasks with and without the skill.
