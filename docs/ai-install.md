# Installation guide for AI agents

You are installing the `use-modern-rust` skill for the user. The result is one checkout in `~/.agents/skills/use-modern-rust`, which Codex and OMP read directly, and a symlink in `~/.claude/skills` for Claude Code.

## Boundaries

- Never overwrite or delete something that already exists at a target path. Report it and ask.
- Ask before you install a Rust toolchain or change an agent's configuration. Do not change the default toolchain or shell profiles.
- Never ask the user to paste a token. If GitHub rejects the clone, ask them to run `gh auth login` and `gh auth setup-git` themselves.
- The clone, the link, and the build write outside the workspace, and the clone and the first build need the network. If your sandbox blocks a step, request approval for it or give the user the exact command.

## 1. Inspect

```sh
uname -s
command -v git cargo rustup claude codex omp
rustup toolchain list
ls -ld ~/.agents/skills/use-modern-rust ~/.claude/skills/use-modern-rust
```

A missing agent command or path is a normal result here. Decide from what you see:

| Finding | Action |
|---|---|
| Native Windows shell | Stop. The CLI wrapper needs a POSIX shell; suggest WSL. |
| No Rust 1.85 or newer | Ask, then run `rustup toolchain install 1.85 --profile minimal`. Without `rustup`, ask the user how they want to install Rust. |
| The checkout exists and `git -C <path> remote get-url origin` names this repository | Skip the clone and run `git -C <path> pull --ff-only`. If that fails, stop and show the error. |
| Anything else exists at a target path | Stop and ask. |

## 2. Install

```sh
mkdir -p ~/.agents/skills
git clone https://github.com/park285/use-modern-rust.git ~/.agents/skills/use-modern-rust
```

Only if the user has Claude Code, and the link does not exist yet:

```sh
mkdir -p ~/.claude/skills
ln -s ~/.agents/skills/use-modern-rust ~/.claude/skills/use-modern-rust
```

For one project instead of the whole account, use `<repo>/.agents/skills` and `<repo>/.claude/skills`, and ask whether the checkout should be committed.

## 3. Build and verify

```sh
sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh --version
sh ~/.agents/skills/use-modern-rust/scripts/run-tool.sh list --rust-version 1.81 --edition 2021 --topic errors
```

The first command builds the CLI once and prints the version stored in `scripts/VERSION`. The second must start with `MSRV 1.81, Edition 2021`.

Then check that each installed agent finds the skill:

| Agent | Check |
|---|---|
| Codex CLI | `codex debug prompt-input "x"` contains `use-modern-rust` |
| OMP | `omp skill list --json` contains `use-modern-rust` |
| Claude Code | `~/.claude/skills/use-modern-rust/SKILL.md` is readable. The user can confirm with `/skills`, and `/reload-skills` refreshes an open session. |

## 4. Automatic selection in Codex

Claude Code and OMP choose the skill from its description. Codex sends the model only skill names by default, so it often misses the skill. If the user has Codex, offer this setting, and add it only if they agree. It applies to every skill and makes each prompt somewhat longer:

```toml
# ~/.codex/config.toml
[features]
omit_skill_descriptions = false
```

Keep an existing `[features]` table and add only the key. Check with `codex debug prompt-input "x"`: the line for `use-modern-rust` now carries its description.

## 5. Report

Tell the user the installed version, which agents find the skill, how to call it (`/use-modern-rust` in Claude Code, `$use-modern-rust` in Codex, `/skill:use-modern-rust` in OMP), and any step you skipped or could not verify.

## If a step fails

| Symptom | Cause and fix |
|---|---|
| `Repository not found` or a credential prompt | The GitHub account has no access to the private repository. See Boundaries. |
| `requires rustc 1.85` | The build used an older default toolchain. Install 1.85 as in step 1; the wrapper then selects it by itself. |
| `the build failed; the first one downloads its dependencies` | The network was blocked. Run the `--version` command once outside the sandbox. |
| `neither ... nor a temporary directory is writable` | The sandbox is read-only. Run the `--version` command once outside it. |
| Codex lists the skill without its description | Expected since Codex CLI 0.176.0. See step 4. |
