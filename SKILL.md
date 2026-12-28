---
name: use-modern-rust
description: Lists the Rust language, library, and Cargo features that a package's Edition and MSRV allow, with coding conventions for the topic. Use before changing or reviewing any .rs file, Cargo.toml, or Cargo configuration, even for a small fix, because syntax that compiles locally can still break the declared MSRV. Also use for Rust toolchain upgrades.
license: MIT OR Apache-2.0
---

# Modern Rust

Repository instructions and observable contracts outrank this skill.

Before editing or reviewing:
- Follow repo instructions, CONTRIBUTING.md, and style guides; where silent, match nearby patterns.
- Apply this skill only where the project leaves a choice open; never rewrite or flag local style solely for preference.
- Local conventions never excuse correctness, soundness, or MSRV violations.

## Principles

- **Concrete first.** Make the smallest direct change with concrete types; add traits, generics, macros, builders, or wrappers only for a real caller.
- **Invariants in types.** Encode rules with ownership, enums, and `Result`; validate what types cannot on every creation and mutation path. Never `clone()` just to silence the borrow checker.
- **Safe by construction.** Prefer safe Rust. Separate why `unsafe` is needed from why it is sound, using only documented safety contracts and abstraction invariants. Where comments are banned, use types, assertions, tests, or lint `reason` (1.81+) and record rationale where permitted.
- **Failure stays visible.** Keep failed, unknown, and ambiguous outcomes distinct; retries, fallbacks, and defaults on error need an explicit contract.
- **No side churn.** Keep dependencies, runtime, error/logging/locking/panic/test strategies, MSRV, Edition, toolchain, lints, `no_std`, allocator, and target CPU unless asked. Preserve downstream compile compatibility, not just public signatures.
- **Prove it.** Run the narrowest checks first, broadening for public API, `unsafe`, concurrency, dependency, or workspace risk. Host tests do not prove cross-target or FFI boundaries; report unrun checks.

## Rules for the change

Pass only the 1–4 topics your edit touches:

`sh "<skill-dir>/scripts/run-tool.sh" list --file-path path/to/file.rs --topic async,errors`

Topics: `api`, `types`, `errors`, `docs`, `async`, `concurrency`, `unsafe`, `ffi`, `performance`, `macros`, `panics`, `logging`, `cargo`, `lints`, `style`, `tests`, `arithmetic`, `collections`, `control-flow`, `platform`.

- Add `--no-conventions` on extra workspace packages reusing the same topics, `--since <V>` for MSRV upgrades, and `--explain` on narrow queries for full guidance + examples in one call.
- Without a manifest, pass `--rust-version <V> --edition <E>` only if stated by the project or user; if the CLI cannot run, read matching sections of [conventions](references/conventions.md).
- `conditional` rules need their stated condition; `optional` ones never justify churn. Run `explain <ID>...` before using an unfamiliar rule.
- Unlisted APIs (e.g., `Option::is_none_or` 1.82, `Result::inspect_err` 1.76) can still break MSRV. Run `cargo +<MSRV> check` if installed, else `cargo clippy` (`clippy::incompatible_msrv` misses language features, macros, trait impls, tests, and manifest keys—check official docs). Never install a toolchain unasked; report unrun MSRV checks.

See [toolchain upgrades](references/toolchain-upgrades.md) and [maintenance](references/maintenance.md).
