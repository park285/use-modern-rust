---
name: use-modern-rust
description: Lists the Rust language, library, and Cargo features that a package's Edition and MSRV allow, with coding conventions for the topic. Use before changing or reviewing any .rs file, Cargo.toml, or Cargo configuration, even for a small fix, because syntax that compiles locally can still break the declared MSRV. Also use for Rust toolchain upgrades.
license: MIT OR Apache-2.0
---

# Modern Rust

Repository instructions and observable contracts outrank this skill.

Before editing or reviewing:
- Check applicable repository instructions, CONTRIBUTING.md, and referenced style guides.
- Inspect nearby code for established patterns where explicit guidance is absent.
- Apply this skill's conventions only where the project leaves a choice open.
- Never rewrite or flag established patterns solely to satisfy this skill's stylistic preferences.

Local conventions do not excuse correctness, soundness, or MSRV violations.

## Principles

- **Concrete first.** Write the smallest direct change with concrete types; add traits, generics, macros, builders, or wrappers only when a real caller needs them.
- **Invariants in types.** Model domain rules with ownership, enums, and `Result`; check what types cannot enforce on every path that creates or changes a value. Never `clone()` just to silence borrow errors.
- **Safe by construction.** Prefer safe Rust. Justify why `unsafe` is needed separately from why it is sound. Rely only on documented safety contracts and invariants the abstraction enforces. Where comments are banned, use types, assertions, tests, or lint `reason` (1.81) and record the rationale where the project permits.
- **Failure stays visible.** Keep failed, unknown, and ambiguous outcomes distinct; retries, fallbacks, and defaults on error need an explicit contract.
- **No side churn.** Keep dependencies, runtime, error/logging/locking/panic/test strategies, MSRV, Edition, toolchain, lints, `no_std`, allocator, and target CPU unless asked. Preserve what downstream callers can compile, not just public signatures.
- **Prove it.** Run the narrowest checks for the edit, broadening for public-API, `unsafe`, concurrency, dependency, or workspace risk. Host tests do not prove cross-target or FFI boundaries; report unrun checks.

## Rules for the change

Pass only the 1–4 topics your edit touches:

`sh "<skill-dir>/scripts/run-tool.sh" list --file-path path/to/file.rs --topic async,errors`

Topics: `api`, `types`, `errors`, `docs`, `async`, `concurrency`, `unsafe`, `ffi`, `performance`, `macros`, `panics`, `logging`, `cargo`, `lints`, `style`, `tests`, `arithmetic`, `collections`, `control-flow`, `platform`.

- Add `--no-conventions` on extra packages in the same workspace when reusing the same topics.
- Without a manifest, pass `--rust-version <V> --edition <E>` only as stated by the project or user; if the CLI cannot run, read matching sections of [conventions](references/conventions.md).
- `conditional` rules require their stated condition; `optional` ones never justify churn. Run `explain <ID>...` before using an unfamiliar rule.
- The list is curated, so an API it omits, such as `Option::is_none_or` (1.82) or `Result::inspect_err` (1.76), can still break the MSRV. After editing, run `cargo +<MSRV> check` when that toolchain is installed. Otherwise run `cargo clippy`: `clippy::incompatible_msrv` is on by default and reads `rust-version`, but it misses language features, macros, trait impls, test code, and manifest keys, so check those in the official docs. Do not install a toolchain unasked; report an MSRV check you could not run.

See [toolchain upgrades](references/toolchain-upgrades.md) for upgrades, advisories, and CI caches, and [maintenance](references/maintenance.md) to edit this skill.
