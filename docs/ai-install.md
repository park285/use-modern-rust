# Installation guide for AI agents

You are installing the `use-modern-rust` skill for the user. A user-wide install places one checkout in `~/.agents/skills/use-modern-rust` (read directly by Codex CLI and OMP) and a symlink in `~/.claude/skills/use-modern-rust` for Claude Code. A project-scoped install uses `<repo>/.agents/skills/use-modern-rust` and `<repo>/.claude/skills/use-modern-rust` instead.

## Boundaries

- Never overwrite or delete anything that already exists at a target path. Report what is there and ask the user.
- Ask before installing a Rust toolchain or editing any global agent configuration. Never change the user's default Rust toolchain or shell profiles.
- Never ask the user to paste tokens or credentials. The repository uses public HTTPS cloning and requires no GitHub authentication.
- Cloning outside the workspace and downloading crates on the first CLI build require filesystem and network access. If your sandbox blocks a step, request approval or give the user the exact command to run.

## 1. Inspect

```sh
uname -s
command -v git cargo rustup claude codex omp
rustup toolchain list
ls -ld ~/.agents/skills/use-modern-rust ~/.claude/skills/use-modern-rust
```

Missing agent binaries or target paths are expected here. Decide from what you observe:

| Finding | Action |
|---|---|
| Native Windows shell without POSIX `sh` | Stop. `scripts/run-tool.sh` requires a POSIX shell; suggest WSL. |
| No Rust 1.85 or newer installed | Ask the user, then run `rustup toolchain install 1.85 --profile minimal` (keeps the default toolchain unchanged). Without `rustup`, ask how they prefer to install Rust 1.85+. |
| Checkout exists and `git -C <path> remote get-url origin` points to `https://github.com/park285/use-modern-rust` (`.git`) | Skip the clone and update with `git -C <path> pull --ff-only`. Stop and report if fast-forward fails. |
| Anything else exists at a target path | Stop and ask the user. |

## 2. Install

For a user-wide install:

```sh
mkdir -p ~/.agents/skills
git clone https://github.com/park285/use-modern-rust.git ~/.agents/skills/use-modern-rust
git -C ~/.agents/skills/use-modern-rust sparse-checkout set --no-cone '/*' '!/evals/'
```

The `sparse-checkout` step omits `evals/` so benchmark answers do not pollute agent file searches while keeping every runtime and documentation file.

If Claude Code is installed (or the user wants Claude Code support) and `~/.claude/skills/use-modern-rust` does not exist yet:

```sh
mkdir -p ~/.claude/skills
ln -s ~/.agents/skills/use-modern-rust ~/.claude/skills/use-modern-rust
```

For a single project instead of the whole account, replace `~` with `<repo>` and ask whether `<repo>/.agents/skills/use-modern-rust` should be tracked in Git or ignored.

## 3. Build and verify

```sh
sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh --version
sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh list --rust-version 1.81 --edition 2021 --topic errors
```

The first command compiles the CLI into `${XDG_CACHE_HOME:-$HOME/.cache}/modern-rust-guidelines/<version>` and prints the version from `scripts/VERSION` (projects you edit later can use any MSRV, even older than 1.85). The second must start with `MSRV 1.81, Edition 2021`.

Then verify discovery for each installed agent:

| Agent | Check |
|---|---|
| Codex CLI | `codex debug prompt-input "x"` contains `use-modern-rust` |
| OMP | `omp skill list --json` contains `use-modern-rust` |
| Claude Code | `~/.claude/skills/use-modern-rust/SKILL.md` is readable; `/skills` lists it (use `/reload-skills` in an open session) |

## 4. Optional automatic selection in Codex CLI

Claude Code and OMP match skills from their descriptions automatically. Codex CLI sends only skill names by default, so it may skip implicit invocation. If the user uses Codex CLI, explain the trade-off (slightly longer prompts across all skills) and add this to `~/.codex/config.toml` **only with their consent**:

```toml
[features]
omit_skill_descriptions = false
```

Preserve any existing `[features]` table and keys. Re-run `codex debug prompt-input "x"` to confirm the description appears.

## 5. Report

Tell the user:
- Installed version and checkout path
- Cache path (`${XDG_CACHE_HOME:-$HOME/.cache}/modern-rust-guidelines`) and how to update (`git pull --ff-only` + `run-tool.sh --version`) or remove the skill
- Which agents detected the skill and how to invoke it explicitly (`/use-modern-rust` in Claude Code, `$use-modern-rust` in Codex CLI, `/skill:use-modern-rust` in OMP)
- Any step skipped or awaiting manual execution outside the sandbox

## Troubleshooting

| Symptom | Cause and fix |
|---|---|
| `git clone` fails to connect or resolve | Network, proxy, or firewall blocked HTTPS access to `github.com`. Retry outside the sandbox or check Git proxy settings. |
| ``feature `edition2024` is required`` or `requires rustc 1.85` | Only toolchains older than 1.85 are installed. Install `1.85` as in step 1; `run-tool.sh` selects it automatically without changing the default toolchain. |
| `the build failed; the first one downloads its dependencies` | Crates.io access was blocked on the first build. Run `sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh --version` once with network access. |
| `neither ... nor a temporary directory is writable` | Read-only sandbox with no writable cache or `TMPDIR`. Run `--version` once outside the sandbox so future runs use the cached binary. |
| Codex lists the skill without its description | Expected default in Codex CLI. Offer step 4 as an opt-in setting. |
