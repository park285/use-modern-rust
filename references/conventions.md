# Conventions

Rules that do not depend on a Rust version. They apply the principles in `SKILL.md` and add only what those do not already decide. Each heading names the `list` topics that print its section.

## api

- Follow this strictly in a library that other crates or teams use. Application code may stay simpler: concrete borrowed parameters and `Vec` returns.
- Give each public item one path, re-exported by name, and the narrowest visibility its callers allow. Behavior is inherent; trait impls forward to it.
- Take the data (`&str`, `&[T]`, `Option<&T>`), not its container. Keep smart pointers, `RefCell`, deep generics, and incidental dependency types out of signatures. Accept `impl AsRef`, `Into`, or `IntoIterator`, or return an iterator, only where callers really vary.
- Make a dependency replaceable only as far as needed: concrete type, then an enum with an in-memory variant, then a narrow trait bound, then `dyn Trait`.
- Without a receiver, write a module function and call it as `parser::parse(..)`. Associated functions are for constructors.
- Let names tell cost and content: `as_`, `to_`, `into_`, no `get_`, no abbreviations, and no `Service`, `Manager`, or `Factory`. Leave established public names alone.
- Make the call site readable: an enum over an unclear `bool`, named fields over tuples, `#[must_use]` where ignoring the result is a bug.

## types

- Use the strongest standard type that carries the invariant, such as `Path`. Add a newtype when values are easy to mix up, have their own semantics, or may change representation; otherwise leave the value bare.
- Give an invariant one door: a fallible constructor with `TryFrom` or `FromStr`, and no infallible `From`. A panicking `const` constructor is for constants only. A type built mainly through `From` also has a named constructor.
- Beyond about two optional parameters, use an options struct with `Default`, or a builder whose `build()` returns `Result` when fields are validated together.
- Implement a trait because its meaning fits, not to complete a set of `Copy`, `Ord`, `Hash`, or `Default`. Public types have `Debug`; what users read has `Display`.
- In a library, mark enums and public-field structs that may grow `#[non_exhaustive]`.

## errors

- Choose by what the caller can do: `Option` when the cause is obvious, `Result` when there is something to handle, a panic when the program has a bug.
- A library has a typed error for each failure callers can tell apart, with its source, not one catch-all enum. An application keeps its report type.
- Implement `From` for `?` when the crate owns the error and the source always means the same variant. Use `map_err` to add context or reach a foreign type.

## docs

- Write one summary line of about 15 words, then only the sections that apply: `# Examples`, `# Errors`, `# Panics`, `# Safety`. `//!` says what a module holds and when to use it. Describe parameters in prose.
- Describe the end state; history belongs in commits or design records.
- Name a magic value and, unless obvious, say why it was chosen and what depends on it.

## async, concurrency

- Stay synchronous unless something is awaited. Use `async fn` unless a named future carries a needed bound, layout, or capture, or a measured cost.
- Every task has an owner that sees it finish, fail, or cancel, so detach nothing. A waiter that times out has not stopped the work: capacity and ownership last until the work ends. Keep shutdown and backpressure intact.
- Hold no blocking lock or borrow across `.await` unless the design needs it and the type makes it safe.
- Move blocking or heavy CPU work off the executor. If it must stay, yield about every 10 to 100 microseconds of work and measure.
- A library's `static` or thread-local is not global: two versions in one build each have their own. Pass the state explicitly, except for caches, and run nothing before `main`.

## unsafe

- Use it only where safe code cannot do the job: a sound abstraction, a measured cost, FFI, or a platform operation. It is never a way around ownership, lifetimes, `Send`, or `Sync`, and a newer unsafe API does not loosen an `unsafe_code` lint.
- No legal safe call can reach undefined behavior. `unsafe fn` marks a condition that the caller must uphold and that cannot be checked or encoded, not other dangers.
- Each block says why its preconditions hold (`// SAFETY:`), and each unsafe function or trait what its user owes (`# Safety`).
- Keep it small, in modules that already allow it, behind a safe API that tests can reach. Run Miri or the repository's soundness checks.
- Ownership returns the way it left: `Box::into_raw` pairs with `Box::from_raw`, with the same allocator and layout, initialized, and destroyed exactly once. `Box::leak` is for storage that lives as long as the process.

## ffi

- Convert names, errors, strings, ownership, and layout at a thin boundary, with the logic in safe Rust behind it. Catch panics at the entry point and return the foreign error form.

## performance

- Specialized allocation, hashing, unsafe code, and concurrency need a measurement first. Without one, just avoid needless allocation, copying, and recomputation, and preallocate from a useful estimate. Reuse a buffer only while its ownership and peak memory stay clear.

## macros

- Write one only when functions, traits, derives, and types cannot say it, and keep its expansion and errors predictable.
- Companion proc-macro crates share one version, pinned with `=x.y.z`, and are published together.

## panics

- A panic means a bug: a broken invariant or caller contract. An expected failure or bad external input is a `Result`. Assume that nobody catches a panic, and leave shared state valid if it unwinds.
- Let `match` or `if let` remove the check first; then, outside tests, prefer `expect` to `unwrap`. The message names the violated expectation and the values. Test assertions need one only when a failure would be ambiguous.
- `catch_unwind` isolates a request or a supervised worker in an application, never in a library. It reports the failure, drops state that may be corrupt, and ends in a restart, a failure response, or degraded health. It needs `panic = "unwind"`.
- A poisoned lock means that its holder panicked: propagate it or stop. Use `PoisonError::into_inner` only when the data is valid at every point that can panic. `parking_lot` locks do not poison.

## logging

- Log a constant message with named fields through the existing facade, in its target, event, and field names, or OpenTelemetry's where used. Log an error once, where its outcome is decided.
- Secrets, credentials, request bodies, message contents, and personal data never reach a field. A type that holds them redacts in a hand-written `Debug` and `Display`, and a test proves it.
- Telemetry stays on under load: aggregate or sample in hot loops, and do no work for events that may be filtered out. `println!` is for command-line output, examples, and benchmarks; never commit `dbg!`.

## cargo

- The declared MSRV and Edition are the contract, not the installed compiler. A new member follows its workspace; a new standalone crate uses the latest stable Edition.
- Features only add: none removes or alters behavior, and every supported combination compiles, so prefer `std` to `no_std`. Check the affected combinations when a feature or optional dependency changes.

## lints

- Use the repository's own format and Clippy commands. Fix a diagnostic; an unavoidable override says why, with `reason = ".."` from Rust 1.81.
- A size or argument-count lint asks for a split by responsibility, not for arguments packed into a tuple or one-off struct, a helper that only forwards, or `_ => unreachable!()`.

## style

- The formatter and the local pattern win over this section.
- Import types by name, call functions through their module (`fs::read_to_string`), and import a trait where it is used. Use globs only for `super::*` in inline tests, for the variants of an enum the code centers on, and for established preludes.
- Show the types a reader cannot see: the target of `collect`, `parse`, deserialization, or a chained `into()`, and a numeric width that matters.
- Prefer `for` to combinators once there are early exits, side effects, or several accumulators, and `format!` or `write!` to repeated `push_str`.
- Clone only for a second owner. Cloning an `Rc` or `Arc` handle is not a deep copy.

## tests

- Test observable behavior, error paths, regressions, and properties, not constants or a mirror of the implementation, in the layer the repository already uses for that risk.
- Make I/O, clocks, randomness, or the environment replaceable only for a case tests cannot otherwise reach, by an injected value or an in-memory enum variant before a mock trait. Test-only helpers stay behind the existing non-default feature.
