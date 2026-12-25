---
name: use-modern-rust
description: Implement or review Rust code or Cargo manifests with guidelines matched to the target Edition and MSRV.
---

# Modern Rust

Repository instructions and observable contracts outrank this skill.

## Principles

- **Concrete first.** Write the smallest direct change with concrete types. Add a trait, generic, macro, builder, or wrapper when a real caller needs it.
- **Invariants in types.** Model with ownership, enums, and `Result`, not class hierarchies, null checks, or exceptions; check at run time only what a type cannot rule out. Do not `clone()` only to silence the borrow checker. Where comments are banned, an assertion, a test, or a lint `reason` replaces a doc or `SAFETY:` comment.
- **Failure stays visible.** Keep failed, unknown, and ambiguous outcomes distinct. A retry, fallback, or default on error needs an explicit contract.
- **No strategy change on the side.** Dependencies, the runtime, the error, logging, locking, panic, and test strategies, the MSRV, Edition, toolchain, lint policy, allocator, target CPU, and public contracts change only on request.
- **Prove it.** Run the narrowest repository checks that cover the change, and broaden for public-contract, unsafe, concurrency, dependency, or workspace risk. Host tests do not prove a cross-target or FFI boundary. Report what could not run or stayed unresolved.

## Rules for the change

Print the conventions and the features that the package's versions allow, only for topics the change touches:

`sh "<skill-dir>/scripts/run-tool.sh" list --file-path path/to/file.rs --topic async,errors`

Topics: api, types, errors, docs, async, concurrency, unsafe, ffi, performance, macros, panics, logging, cargo, lints, style, tests, arithmetic, collections, control-flow, platform.

- Without a file, pass `--rust-version 1.81 --edition 2021` as the repository or the user states them. If the tool cannot run, read those sections of [conventions](references/conventions.md).
- A `conditional` feature needs its stated condition; an `optional` one never justifies churn. Run `explain ID..` when its limits are not obvious.
- The feature list is curated. Check any other recent feature against the MSRV compiler or the official docs.

For an upgrade, a compiler or rustup advisory, or CI build caches, read [toolchain upgrades](references/toolchain-upgrades.md). To update this skill, read [maintenance](references/maintenance.md).
