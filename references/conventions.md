# Conventions

Version-independent guidance supplementing `SKILL.md` where repository rules and contracts leave a choice open. Headings name the `list` topics that print each section.

## api

- Apply strictly in shared libraries; application internals may use simpler concrete borrows and `Vec` returns.
- Expose each public item at one canonical path with minimal visibility; keep core logic in inherent methods and forward trait impls to them.
- Take borrowed data (`&str`, `&[T]`, `Option<&T>`) instead of containers, keeping smart pointers, `RefCell`, deep generics, and incidental dependency types out of signatures; add `AsRef`, `Into`, `IntoIterator`, or iterator returns only where callers vary.
- Widen dependency seams only as needed: concrete type, enum, narrow trait bound, then `dyn Trait`.
- Prefer module functions (`parser::parse(..)`) without a receiver, reserving associated functions mainly for constructors.
- Show cost and ownership in names (`as_`, `to_`, `into_`); avoid `get_`, unclear abbreviations, and `Service`/`Manager`/`Factory` suffixes, while keeping established public names.
- Keep call sites clear: enums over ambiguous `bool` flags, named fields over tuples, and `#[must_use]` where ignoring a result is a bug.

## types

- Use the standard type carrying the invariant (`Path`, `NonZero*`); add a newtype when values are easy to mix up, carry invariants, or hide representation, leaving plain values bare otherwise.
- Validate invariants at construction with `TryFrom`, `FromStr`, or a fallible constructor rather than infallible `From`; reserve panicking `const` constructors for constants, and pair primary `From` impls with a named constructor.
- Above two optional parameters, prefer an options struct with `Default`, or a builder returning `Result` for cross-field validation.
- Implement traits only when their meaning fits; provide `Debug` on public types where practical and `Display` for user-facing text.
- Mark extensible public library enums and field structs `#[non_exhaustive]`.

## errors

- Match return types to recovery: `Option` for obvious absence, `Result` for recoverable failure, and panic only for bugs.
- In libraries, prefer specific error types (keeping `source`) for failures callers distinguish over one catch-all enum; applications keep their report type.
- Implement `From` for `?` only when a source maps unambiguously to one owned variant; use `map_err` to add context.

## docs

- Open with a ~15-word summary of current behavior, then only applicable `# Examples`, `# Errors`, `# Panics`, and `# Safety` sections; use `//!` for module purpose and keep history in commits.
- Name non-obvious magic constants and state the constraint behind them.

## async, concurrency

- Stay synchronous unless awaiting; prefer `async fn` unless a named future is needed for a `Send` or lifetime bound, layout, or measured cost.
- Prefer structured task ownership: give every task an explicit lifecycle and failure policy, and detach a task only when its independent lifetime and failure behavior are intentional. Distinguish timing out a wait from cancelling the underlying work: check whether dropping the future cancels the operation or leaves a separately spawned task running, and preserve ownership, capacity, shutdown, and backpressure until the work actually ends.
- Avoid holding blocking locks or non-`Send` borrows across `.await`.
- Keep long-running CPU work and blocking operations off async executor threads; when cooperative yielding is needed, choose its frequency from measured latency, throughput, and the runtime's scheduling behavior.
- A library `static` or thread-local is per crate version, not process-global; pass state explicitly except for caches. Prefer explicit initialization: avoid running code before `main` unless a platform, runtime, or integration contract requires it.

## unsafe

- Use `unsafe` only where safe code cannot express a sound abstraction, measured speedup, FFI call, or platform operation—never to bypass lifetimes, `Send`, `Sync`, or an `unsafe_code` lint policy.
- No legal safe call may reach undefined behavior; mark `unsafe fn` only for caller preconditions that types and checks cannot enforce.
- State why preconditions hold on every block (`// SAFETY:`) and what callers owe on every `unsafe` fn or trait (`# Safety`).
- Keep `unsafe` small behind a testable safe module boundary, and run Miri or repository soundness checks where available.
- Free raw pointers with the matching allocator and layout (`Box::into_raw` with `Box::from_raw`), initialized and dropped once; reserve `Box::leak` for process-lifetime data.

## ffi

- Keep FFI edges thin: convert ABI types, strings, layout, ownership, and errors at the boundary with safe Rust behind it, catching unwinding panics before foreign frames.

## performance

- Measure before custom allocators, hashers, concurrency, or `unsafe`; otherwise avoid needless allocation, cloning, and recomputation, preallocate from known bounds, and reuse buffers only with clear ownership and peak memory.

## macros

- Prefer functions, traits, and types over macros; keep macro expansion and errors predictable.
- When a proc-macro crate depends on its runtime crate's internals, align versions (such as `=x.y.z`) and release together.

## panics

- Panic only on broken invariants or caller contracts, returning `Result` for operational or input errors, and leave shared state valid on unwind.
- Prefer pattern matching first, then `expect("why")` over `unwrap()` outside tests.
- Use `catch_unwind` only at isolation boundaries—FFI entry points, request workers, or supervisors under `panic = "unwind"`—dropping suspect state and reporting the failure.
- Propagate or abort on poisoned locks unless every panicking path leaves the data valid (`PoisonError::into_inner`).

## logging

- Log constant messages with structured fields via the existing facade, recording each handled error once where its outcome is decided.
- Never log secrets, credentials, raw payloads, or personal data; redact them in custom `Debug` and `Display` impls with a test.
- Sample or aggregate in hot loops and avoid work for filtered events; keep `println!` to CLI output/examples and never commit `dbg!`.

## cargo

- Treat declared MSRV and Edition—not the installed compiler—as the contract; workspace members follow workspace defaults unless intentionally separate.
- Keep Cargo features additive (for example, an optional `std` feature rather than a negative `no_std` feature) so all supported combinations compile, preserving existing `no_std` support.

## lints

- Run the repository's format and Clippy checks; fix root causes and justify unavoidable overrides with `reason = ".."` (1.81+).
- Resolve complexity or argument-count lints by splitting responsibilities, not with one-off argument tuples or forwarding wrappers.

## style

- Defer to `rustfmt` and local patterns.
- Import types by name, qualify functions by module (`fs::read_to_string`), and limit globs to test `super::*`, central enum variants, and preludes.
- Annotate types hidden by inference (`collect`, `parse`, deserialization, chained `into()`, or load-bearing integer widths).
- Prefer `for` loops once chains need early exits, side effects, or multiple accumulators, and `write!`/`format!` over repeated `push_str`.
- Clone only for a needed second value; cloning `Rc` or `Arc` is a cheap handle copy.

## tests

- Test observable behavior, errors, edge cases, and regressions at the layer the project uses, not private implementation structure.
- Add seams for clocks, I/O, randomness, or environment only where needed (value injection or enums before mock traits), gating exported test helpers behind a non-default feature.
