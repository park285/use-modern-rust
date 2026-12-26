# Conventions

Version-independent guidance supplementing `SKILL.md` where repository rules and contracts leave a choice open. Headings name the `list` topics that print each section.

## api

- Apply strictly in shared libraries; application internals may use simpler concrete borrows and `Vec` returns.
- Expose each public item at one canonical path with minimal visibility. Re-export by name, not `pub use module::*`, unless deliberately forwarding an entire surface such as a platform implementation.
- Treat dependencies' `#[doc(hidden)]` items and macro internals as private. Call documented public APIs.
- When a refactor could silently break callers, compile examples from another crate: assert existing `Send` and `Sync` bounds on types and returned futures, call `const fn` in const contexts, and exercise construction and matching. Do not add bounds by default.
- Keep core logic in inherent methods and forward trait impls to them. Where the semantics fit, pair `len` with `is_empty`, `iter`/`iter_mut` with `IntoIterator` for `&T`/`&mut T`, and consider `FromIterator` and `Extend` for collections.
- Take borrowed data (`&str`, `&[T]`, `Option<&T>`) instead of containers, keeping smart pointers, `RefCell`, deep generics, and incidental dependency types out of signatures; add `AsRef`, `Into`, `IntoIterator`, or iterator returns only where callers vary.
- Widen dependency seams only as needed: concrete type, enum, narrow trait bound, then `dyn Trait`.
- Prefer module functions (`parser::parse(..)`) without a receiver, reserving associated functions mainly for constructors.
- Show cost and ownership in names (`as_`, `to_`, `into_`); avoid `get_`, unclear abbreviations, and `Service`/`Manager`/`Factory` suffixes, while keeping established public names.
- Keep call sites clear: enums over ambiguous `bool` flags, named fields over tuples, and `#[must_use]` where ignoring a result is a bug.

## types

- Use the standard type carrying the invariant (`Path`, `NonZero*`); add a newtype when values are easy to mix up, carry invariants, or hide representation, leaving plain values bare otherwise.
- For constrained types, keep fields private if direct access can bypass validation. Check `Default`, conversions, deserialization (including derives), setters, and mutable access (`DerefMut`, `AsMut`, `&mut`); a checked constructor alone is not enough.
- Use `TryFrom`, `FromStr`, or a fallible constructor when some inputs are invalid; reserve panicking `const` constructors for constants. Use `From` only for infallible conversions and pair primary ones with a named constructor.
- Above two optional parameters, prefer an options struct with a valid `Default`, or a builder returning `Result` for cross-field validation.
- Implement traits only when their meaning fits; provide `Debug` on public types where practical and `Display` for user-facing text.

## api, types

- Consider `#[non_exhaustive]` for new extensible public enums and structs, not when callers need literals or `..Default::default()` updates. Before retrofitting it, check for breaking changes to external construction, destructuring, and exhaustive matches.

## control-flow

- When matching a `#[non_exhaustive]` enum, name known variants whose outcomes matter. Group only equivalent cases and choose deliberately what the wildcard does for future variants.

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

- Explain why safe alternatives are insufficient; cite benchmarks for performance-driven `unsafe`. Never use it to bypass lifetimes, thread-safety requirements, or an `unsafe_code` policy.
- No safe call sequence may cause undefined behavior. Check every safe construction and mutation path, including public fields and unwinding. Never assume caller discipline or undocumented dependency behavior.
- Use `unsafe fn` only for safety preconditions that types and checks cannot enforce. State caller or implementor obligations in `# Safety` on unsafe functions and traits.
- Give each block and each `unsafe impl` its own `// SAFETY:` proof of the relevant obligations. Prove `Send` (transfer, use and drop on another thread) separately from `Sync` (safe cross-thread access through shared references).
- Keep `unsafe` small behind a testable safe module boundary, and run Miri or repository soundness checks where available.
- Free raw pointers with the matching allocator and layout (`Box::into_raw` with `Box::from_raw`), initialized and dropped once; reserve `Box::leak` for process-lifetime data.

## ffi

- Keep FFI edges thin: convert ABI types, strings, layout, ownership, and errors at the boundary with safe Rust behind it, catching unwinding panics before foreign frames.
- Across independently built dynamic libraries, pass opaque handles or explicitly ABI-compatible data (check every `#[repr(C)]` field). Never assume common Rust layouts, `TypeId`, statics, thread-local or runtime state, or allocators. Destroy and free in the owning component unless an explicit contract permits otherwise.

## performance

- Measure before custom allocators, hashers, concurrency, or `unsafe`; otherwise avoid needless allocation, cloning, and recomputation, preallocate from known bounds, and reuse buffers only with clear ownership and peak memory.

## macros

- Prefer functions, traits, and types to macros, then `macro_rules!` to procedural macros when sufficient. Keep expansion, costs, and errors predictable; do not silently change signatures, ownership, or control flow, or generate unrelated public items.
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

- These are fallback preferences. Follow repository style guides and consistent local patterns first. Do not treat stylistic differences alone as review findings.
- Defer to `rustfmt` and local patterns.
- Import types by name, qualify functions by module (`fs::read_to_string`), and limit globs to test `super::*`, central enum variants, and preludes.
- Annotate types hidden by inference (`collect`, `parse`, deserialization, chained `into()`, or load-bearing integer widths).
- Prefer `for` loops once chains need early exits, side effects, or multiple accumulators, and `write!`/`format!` over repeated `push_str`.
- Clone only for a needed second value; cloning `Rc` or `Arc` is a cheap handle copy.

## tests

- Test observable behavior, errors, edge cases, and regressions at the layer the project uses, not private implementation structure.
- Derive expectations independently from specifications, boundary examples, properties, or reproducible regressions. Do not mirror implementation constants, formulas, or branches; assert a fixed value when it is itself an external contract.
- Add seams for clocks, I/O, randomness, or environment only where needed (value injection or enums before mock traits), gating exported test helpers behind a non-default feature.
