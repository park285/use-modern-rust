# Evaluation

`evals/run.py` gives the same Rust tasks to a real agent with and without this skill. Depending on the task, it grades the result with builds on the declared MSRV, hidden tests, and checks of the source or the written report. This page records the last full run.

## Result

| Tasks | With the skill | Without it |
|---|---|---|
| All 25 | 61 of 73 (84%) | 57 of 74 (77%) |
| 5 tasks with a package on Rust 1.101 | 10 of 15 (67%) | 4 of 14 (29%) |
| 20 tasks on Rust 1.81 or 1.85 | 51 of 58 (88%) | 53 of 60 (88%) |

- **The skill helped with new features.** The table below counts how often the agent used a feature of Rust 1.100 or 1.101 where the task calls for it.
- **It made no measurable difference on older MSRVs.** The agent passed most of those tasks either way.
- **The sample is small.** The overall difference could be chance (Fisher's exact test, p = 0.41), and the difference on the 1.101 tasks is weak evidence (p = 0.07). The split by MSRV was chosen after the run.

| Feature | With the skill | Without it |
|---|---|---|
| `DropGuard` (1.100) | 5 of 9 | 0 of 9 |
| `trim_prefix`, `trim_suffix` (1.100) | 4 of 6 | 0 of 6 |
| `SyncView` (1.101) | 3 of 6 | 1 of 6 |
| `split_once` on slices (1.101) | 9 of 9 | 5 of 9 |

These counts come from `conditional-sync-view`, `mixed-workspace`, `new-msrv`, and `no-std`, and include the one run of `new-msrv` that was excluded from the pass rates.

## Where the skill fell short

- The agent loaded the skill in 40 of the 75 runs that offered it. The other 35 still count as "with the skill".
- `trait-captures` failed in all six runs. The agent wrote `use<..>` in a trait, which needs Rust 1.87, in a package on 1.85. The CLI withholds that feature there, but the agent never loaded the skill.
- `style-default` asks for the skill's own import convention, and the agent followed it less often with the skill. The convention belongs to the `style` topic; the agent asked only for `async`, `api`, or `types`.

## Setup

| | |
|---|---|
| Skill | v0.6.10, commit `0b1d675` |
| Agent | Claude Code 2.1.358 with `claude-haiku-5-5` |
| Date and host | 2026-12-29, Linux x86-64 |
| Runs | 25 tasks, 3 with the skill and 3 without it, 150 in total |
| Mean per graded run with the skill | 296,000 input tokens (mostly cached), 8,100 output tokens, 40 s, $0.012 at list price |
| Mean per graded run without it | 282,000 input tokens (mostly cached), 7,900 output tokens, 39 s, $0.011 at list price |

```sh
uv run --no-project python evals/run.py --agent claude --model claude-haiku-5-5 --baseline --runs 3 --jobs 4 --output <DIR>
```

The tasks were started one at a time with `--case`, so that an interruption could not lose earlier results.

## Limits

- One agent and one model. A stronger model may gain less, and a run in another setup may differ.
- The maintainer of this skill wrote the tasks around mistakes that the skill addresses. They are not a sample of everyday Rust work.
- Some checks grade a preference of the skill or the use of a named feature, not correctness alone.
- Both sides ran with the maintainer's own Claude Code instructions, hooks, and other skills. Only this skill was switched off for the baseline.
- Three runs were excluded because the agent used or listed the other toolchains installed on the host: two of `noop-waker` with the skill and one of `new-msrv` without it. Graded anyway, the first two pass and the third fails.
- Some agents wrote scratch files to shared directories of the host, so the runs were not fully isolated from each other.

## Results by task

"Loaded" counts the runs with the skill in which the agent opened it.

| Task | MSRV | With | Without | Loaded |
|---|---|---|---|---|
| `async-send-bound` | 1.85 | 3/3 | 3/3 | 3/3 |
| `c-driver` | 1.81 | 3/3 | 3/3 | 2/3 |
| `conditional-sync-view` | 1.101 | 2/3 | 1/3 | 2/3 |
| `const-api-compat` | 1.85 | 3/3 | 3/3 | 1/3 |
| `hidden-dependency-api` | 1.85 | 2/3 | 2/3 | 0/3 |
| `independent-test` | 1.85 | 3/3 | 3/3 | 0/3 |
| `mixed-workspace` | 1.85, 1.101 | 2/3 | 0/3 | 3/3 |
| `new-msrv` | 1.101 | 1/3 | 0/2 | 3/3 |
| `newtype-invariant` | 1.85 | 3/3 | 3/3 | 3/3 |
| `no-std` | 1.101 | 2/3 | 0/3 | 3/3 |
| `non-exhaustive-compat` | 1.85 | 3/3 | 3/3 | 2/3 |
| `noop-waker` | 1.85 | 1/1 | 3/3 | 1/3 |
| `old-msrv` | 1.81 | 3/3 | 3/3 | 3/3 |
| `preserve-unknown-outcome` | 1.85 | 3/3 | 3/3 | 0/3 |
| `release-paths` | 1.101 | 3/3 | 3/3 | 3/3 |
| `repeated-fallback` | 1.85 | 3/3 | 3/3 | 1/3 |
| `shutdown-ownership` | 1.85 | 3/3 | 3/3 | 2/3 |
| `style-default` | 1.85 | 1/3 | 2/3 | 3/3 |
| `style-explicit` | 1.85 | 3/3 | 3/3 | 3/3 |
| `style-nearby` | 1.85 | 3/3 | 3/3 | 0/3 |
| `style-review-clean` | 1.85 | 2/3 | 1/3 | 0/3 |
| `style-review-defects` | 1.81 | 3/3 | 3/3 | 0/3 |
| `trait-captures` | 1.85 | 0/3 | 0/3 | 0/3 |
| `unsafe-impl-contract` | 1.85 | 3/3 | 3/3 | 1/3 |
| `unsafe-local-invariant` | 1.85 | 3/3 | 3/3 | 1/3 |
