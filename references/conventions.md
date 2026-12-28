# Conventions

Version-independent guidance supplementing `SKILL.md` where repository rules and contracts leave a choice open. Headings name the `list` topics that print each section.

## api

- Apply strictly in shared libraries; app internals may use concrete borrows and `Vec` returns.
- Expose each public item at one canonical path with minimal visibility; re-export by name, not `pub use module::*`, unless forwarding a whole surface (e.g., platform module).
- Treat dependency `#[doc(hidden)]` items and macro internals as private; call documented public APIs.
- Before a refactor that could break callers silently, compile downstream checks from another crate: assert existing `Send`/`Sync` bounds on types/futures, call `const fn` in const contexts, and exercise construction/matching. Do not add bounds by default.
- Put core logic in inherent methods and forward trait impls to them; pair `len`/`is_empty`, `iter`/`iter_mut` + `IntoIterator` (`&T`/`&mut T`), and `FromIterator`/`Extend` where semantics fit.
- Accept borrowed views (`&str`, `&[T]`, `Option<&T>`) over containers; keep smart pointers, `RefCell`, deep generics, and incidental dependency types out of signatures, adding `AsRef`/`Into`/`IntoIterator` or iterator returns only where callers vary.
- Widen seams only as needed: concrete type -> enum -> narrow trait bound -> `dyn Trait`.
- Prefer receiverless module functions (`parser::parse(..)`); reserve associated functions mainly for constructors.
- Show cost/ownership in names (`as_`, `to_`, `into_`); avoid `get_`, opaque abbreviations, and `Service`/`Manager`/`Factory` suffixes while keeping public names.
- Keep call sites clear: enums over `bool` flags, named fields over tuples, `#[must_use]` where ignoring a result is a bug.

## types

- Use standard invariant-carrying types (`Path`, `NonZero*`); add a newtype only to prevent confusion, enforce invariants, or hide representation.
- For constrained types, keep fields private when direct access bypasses validation; verify `Default`, conversions, deserialization (including derives), setters, and `&mut`/`DerefMut`/`AsMut`, not just constructors.
- Use `TryFrom`, `FromStr`, or fallible constructors when inputs can fail (panicking `const` constructors for constants only); reserve `From` for infallible conversions and pair primary ones with named constructors.
- Above two optional parameters, use an options struct with valid `Default`, or a builder returning `Result` for cross-field validation.
- Implement traits only when semantics fit; provide `Debug` on public types where practical and `Display` for user-facing text.

## api, types

- Consider `#[non_exhaustive]` on new extensible public enums/structs, not when callers need literals or `..Default::default()`; before retrofitting, check breakage to external construction, destructuring, and exhaustive matches.

## control-flow

- On `#[non_exhaustive]` enums, name known variants whose outcomes matter, group only equivalent cases, and choose wildcard behavior for future variants deliberately.
- Keep `match` exhaustive on owned enums (no catch-all `_`) so new variants force every decision site to be reviewed.
- Use `let ... else` for guard-clause early returns when the happy path needs the bound value, avoiding nesting without swallowing errors.

## errors

- Match return types to recovery: `Option` for expected absence, `Result` for recoverable failure, panic only for bugs.
- In libraries, prefer specific error types (keeping `source`) for failures callers distinguish over one catch-all enum; applications keep their report type.
- Implement `From` for `?` only when a source maps unambiguously to one owned variant; use `map_err` for context.
- Do not repeat an inner error's message in `Display` when `Error::source` exposes it; keep public errors `Send + Sync + 'static` where practical.

## docs

- Open with a ~15-word summary of current behavior, then only applicable `# Examples`, `# Errors`, `# Panics`, and `# Safety`; use `//!` for module purpose and keep history in commits.
- Name non-obvious magic constants and state the constraint behind them.
- Keep doc examples compiling as doctests (`no_run` over `ignore` when I/O blocks execution) and use intra-doc links (`[`Type`]`).

## async, concurrency

- Stay synchronous unless awaiting; prefer `async fn` unless a named future is needed for `Send`/lifetime bounds, layout, or measured cost.
- Prefer structured task ownership with explicit lifecycles and failure policies; detach only when independent lifetime/failure handling is intentional. Distinguish timing out a wait from cancelling work: check whether dropping the future cancels the op or leaves a spawned task running, preserving ownership, capacity, shutdown, and backpressure until work ends.
- Check cancellation safety whenever a future may drop mid-flight (`select!`, timeouts): never lose buffered data, partial writes, permits, or state invariants across `.await`.
- Never hold blocking locks or non-`Send` borrows across `.await`; use `std::sync::Mutex`/`RwLock` for short non-awaited critical sections in consistent lock order, and justify atomic `Ordering` explicitly (never default to `Relaxed` for cross-thread sync).
- Keep heavy CPU and blocking I/O off async executors; tune cooperative yielding from measured latency, throughput, and runtime scheduling.
- Library `static`s and thread-locals are per crate version, not process-global; pass state explicitly except caches, and avoid pre-`main` init unless required by a platform, runtime, or integration contract.

## unsafe

- Explain why safe alternatives fail and cite benchmarks for performance-driven `unsafe`; never bypass lifetimes, thread-safety, or an `unsafe_code` policy.
- No safe call sequence may cause undefined behavior: audit every safe construction, mutation, public field, and unwind path without assuming caller discipline or undocumented dependency behavior.
- Enforce aliasing, alignment, and init rules: no overlapping `&mut`, no mutation behind `&T` outside `UnsafeCell`, `MaybeUninit` for uninit storage, and unaligned pointer ops (never references) for `#[repr(packed)]` fields.
- Use `unsafe fn` only for preconditions types/checks cannot enforce; document caller/implementor obligations in `# Safety`.
- Give each `unsafe` block and `unsafe impl` its own `// SAFETY:` proof; prove `Send` (cross-thread transfer, use, drop) separately from `Sync` (concurrent `&T` access).
- Keep `unsafe` small behind a testable safe boundary, run Miri/soundness checks where available, and free raw pointers once with matching allocator/layout (`Box::into_raw`/`from_raw`; `Box::leak` only for process-lifetime data).

## ffi

- Keep FFI edges thin: convert ABI types, strings, layout, ownership, and errors at the boundary behind safe Rust, catching unwinding panics before foreign frames.
- Across independent dylibs, pass opaque handles or `#[repr(C)]`/`#[repr(transparent)]` ABI data (checking every field); never assume shared Rust layouts, `TypeId`, statics, TLS, runtime state, or allocators, and free in the owning component unless contracted.
- Check C strings for interior nul bytes and platform `c_char` signedness; use `extern "C-unwind"` (1.71+) only when cross-FFI unwinding is an explicit ABI contract.

## performance

- Measure before custom allocators, hashers, concurrency, or `unsafe`; cut needless allocation/cloning/recomputation, preallocate known bounds, and reuse buffers only with clear ownership and peak memory.
- Box large/rare enum variants inflating hot structs or stacks, wrap unbuffered `Read`/`Write` loops in `BufReader`/`BufWriter`, and use `Cow` when most paths borrow.
- Reserve `#[inline]` for measured small cross-crate hot functions/generic wrappers, and `#[inline(always)]` only with benchmark/codegen proof.

## macros

- Prefer functions/traits/types to macros, then `macro_rules!` to proc macros; keep expansion, costs, and errors predictable without silently altering signatures, ownership, control flow, or unrelated public items.
- Pin exact versions (`=x.y.z`) and release together when a proc-macro depends on its runtime crate's internals.

## panics

- Panic only on broken invariants or caller contracts; return `Result` for operational/input errors and keep shared state valid on unwind.
- Prefer pattern matching first, then `expect("why")` over `unwrap()` outside tests.
- Use `catch_unwind` only at isolation boundaries (FFI, workers, supervisors under `panic = "unwind"`), dropping suspect state and reporting failure; propagate/abort on poisoned locks unless every panicking path leaves data valid (`PoisonError::into_inner`).

## logging

- Log constant messages with structured fields via the existing facade, recording each handled error once where its outcome is decided.
- Never log secrets, credentials, raw payloads, or personal data; redact them in custom `Debug`/`Display` impls with a test.
- Sample/aggregate in hot loops, avoid work for filtered events, keep `println!` to CLI output/examples, and never commit `dbg!`.

## cargo

- Treat declared MSRV and Edition—not the installed compiler—as the contract; workspace members follow workspace defaults unless intentionally separate.
- Keep features additive (e.g., optional `std`, not negative `no_std`) so all supported combinations compile while preserving `no_std`.
- Keep build scripts deterministic/hermetic (`cargo:rerun-if-changed`/`env`, no source writes or network), and commit `Cargo.lock` for apps and workspaces with binaries.

## lints

- Run repo format and Clippy checks; fix root causes and justify unavoidable overrides with `reason = ".."` (1.81+).
- Resolve complexity/argument-count lints by splitting responsibilities, not one-off tuples or forwarding wrappers.

## style

- Fallback preferences only: follow repo guides and consistent nearby patterns first; never raise style differences alone as review findings.
- Defer to `rustfmt`/local patterns; import types by name, qualify functions by module (`fs::read_to_string`), limit globs to test `super::*`, central enums, and preludes.
- Annotate inference-hidden types (`collect`, `parse`, deserialization, chained `into()`, load-bearing integer widths).
- Prefer `for` loops once chains need early exits, side effects, or multiple accumulators, and `write!`/`format!` over repeated `push_str`; clone only for a needed second value (`Rc`/`Arc` clones are cheap handles).

## tests

- Test observable behavior, errors, edge cases, and regressions at the project's layer, not private structure.
- Derive expectations independently from specs, boundary examples, properties, or regressions—never mirror implementation constants, formulas, or branches (assert fixed values only when externally contracted).
- Keep concurrency/async tests deterministic (channels, barriers, controlled clocks—no fixed sleeps) and qualify panic tests with `#[should_panic(expected = "..")]`.
- Add seams for clocks, I/O, randomness, or env only as needed (value injection/enums before mock traits), gating exported test helpers behind a non-default feature.

## arithmetic

- Pick overflow semantics explicitly: `checked_*` for untrusted/domain inputs, `saturating_*` for clamps, `wrapping_*` for modular math, `strict_*` (1.91+) or assertions for invariants; never rely on debug overflow panics in release builds.
- Convert widths/signedness with `TryFrom` or infallible `From`/`into`; use `as` only when bounds are proven or bit-truncation is contracted.
- Handle float `NaN`, `-0.0`, and rounding explicitly: `total_cmp` for deterministic order, avoid raw `==` without defined tolerance, use integer minor units or fixed-point for exact decimals.

## collections

- Prefer iterators, slicing, and fallible lookups (`get`, `first`, `split_at_checked` 1.80+) over raw index math on untrusted/computed indices; check bounds at boundaries.
- Use `entry(..).or_insert_with(..)` for single-lookup map updates; double-lookup only to skip key allocation on hot reads.
- Match collection guarantees: `BTreeMap`/`BTreeSet` for deterministic order/range queries, `VecDeque` for queue ends, `HashMap`/`HashSet` with default DoS-resistant hashing unless profiling justifies a non-cryptographic hasher on trusted keys.

## platform

- Keep OS paths/env strings in `Path`/`OsStr` instead of assuming UTF-8; convert lossily only at display boundaries.
- Use fixed-width integers and explicit byte order (`to_be_bytes`, `from_le_bytes`) at wire/file/FFI boundaries; never serialize `usize`/`isize` or native-endian layouts.
- Gate on capabilities (`cfg(unix)`, `cfg(windows)`, `cfg(target_endian)`, `cfg(target_pointer_width)`) before `target_os`; declare custom `cfg` flags instead of globally silencing `unexpected_cfgs`.
