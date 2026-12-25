---
name: use-modern-rust
description: Lists the Rust language, library, and Cargo features that a package's Edition and MSRV allow, with coding conventions for the topic. Use before changing or reviewing any .rs file, Cargo.toml, or Cargo configuration, even for a small fix, because syntax that compiles locally can still break the declared MSRV. Also use for Rust toolchain upgrades.
license: MIT OR Apache-2.0
---

# Modern Rust

Repository instructions and observable contracts outrank this skill.

## Principles

- **Concrete first.** Write the smallest direct change with concrete types. Add a trait, generic, macro, builder, or wrapper when a real caller needs it.
- **Invariants in types.** Model with ownership, enums, and `Result`, not class hierarchies, null checks, or exceptions; check at run time only what a type cannot rule out. Do not `clone()` only to silence the borrow checker. Where comments are banned, an assertion, a test, or a lint `reason` (Rust 1.81) replaces a doc or `SAFETY:` comment.
- **Failure stays visible.** Keep failed, unknown, and ambiguous outcomes distinct. A retry, fallback, or default on error needs an explicit contract.
- **No strategy change on the side.** Dependencies, the runtime, the error, logging, locking, panic, and test strategies, the MSRV, Edition, toolchain, lint policy, allocator, target CPU, and public contracts change only on request.
- **Prove it.** Run the narrowest repository checks that cover the change, and broaden for public-contract, unsafe, concurrency, dependency, or workspace risk. Host tests do not prove a cross-target or FFI boundary. Report what could not run or stayed unresolved.

## Rules for the change

Print the conventions and the features that the package's versions allow, only for topics the change touches:

`sh "<skill-dir>/scripts/run-tool.sh" list --file-path path/to/file.rs --topic async,errors`

Topics: api, types, errors, docs, async, concurrency, unsafe, ffi, performance, macros, panics, logging, cargo, lints, style, tests, arithmetic, collections, control-flow, platform. Sets that are easy to leave incomplete:

- Public API: `api,types,errors,docs`
- Tasks, threads, or shared state: `async,concurrency,errors`
- Foreign or unsafe code: `ffi,unsafe,panics,tests`
- Hot path: `performance,collections,tests`
- Refactor or modernization: `style,control-flow,collections`, plus the topics of the code it touches
- Manifest, profile, or CI: `cargo,lints`

- Without a file, pass `--rust-version 1.81 --edition 2021` as the repository or the user states them. If the tool cannot run, read those sections of [conventions](references/conventions.md).
- A `conditional` feature needs its stated condition; an `optional` one never justifies churn. Run `explain ID..` before using a feature you have not used before: it gives the limits, the official source, and an example where the syntax is new.
- The feature list is curated. Check any other recent feature against the MSRV compiler or the official docs.

For an upgrade, a compiler or rustup advisory, or CI build caches, read [toolchain upgrades](references/toolchain-upgrades.md). To update this skill, read [maintenance](references/maintenance.md).
