# Toolchain upgrades

An upgrade needs explicit authority. Fix what it breaks instead of suppressing it.

## Patches

A patch release changes neither feature gates nor the MSRV, and `list` does not report compiler health. Recommend the fixed patch on an affected line; do not work around a compiler bug in sound code.

- [1.98.1](https://blog.rust-lang.org/2026/09/03/Rust-1.98.1/): trait-object vtable miscompilation in 1.98.0 that can cause undefined behavior.
- [1.99.1](https://blog.rust-lang.org/2026/10/15/Rust-1.99.1/): missing `wcslen` linkage, x86_64 FFI `bool` returns, and macOS `rust-lld` lookup of `libLLVM`.
- [1.100.1](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/): valid `Iterator` implementations that 1.100.0 fails to recognize.
- rustup, versioned separately: [1.29.2](https://blog.rust-lang.org/2026/10/20/Rustup-1.29.2/) updates certificate validation for CVE-2026-111943, [1.29.3](https://blog.rust-lang.org/2026/11/03/Rustup-1.29.3/) fixes regressions on x86_64 CPUs without SSE4.1 and on Solaris, and [1.29.4](https://blog.rust-lang.org/2026/12/17/Rustup-1.29.4/) prefers post-quantum key exchange. Do not run `rustup self update` or change trust stores as a side effect.

## To Rust 1.101

[Release notes](https://github.com/rust-lang/rust/releases/tag/1.101.0)

- `let _ = ..` on a `DropGuard` is a compile error by default (`let_underscore_drop_guard`). Bind it to a named variable, or call `drop` for immediate cleanup.
- `OUT_DIR` is no longer set at run time under `cargo run` or `cargo test`. Read it with `env!("OUT_DIR")` at compile time.
- Cargo fetches Git dependencies with the `git` CLI when it is installed, and otherwise warns and uses its built-in support. Cargo's `http.proxy`, `http.cainfo`, and `net.ssh.known-hosts` are not forwarded; set them in Git. Check CI images and private dependencies. `net.git-fetch-with-cli = false` restores the old behavior temporarily.
- A `#[cfg]` on an expression is rejected when removing the expression would leave invalid syntax, even if the predicate is true. A match guard can no longer assign to a field or element of the matched place.
- Zero-sized `repr(C)` types and arrays are no longer ABI-compatible with other zero-sized types, and `fn_addr_eq` guarantees less than its documentation claimed. Recheck FFI and unsafe code that relied on either.
- New warnings can fail a build that denies them: `#[panic_handler]` on an `unsafe fn`, `#[no_link]`, imports from the unstable `intrinsics` module, and the deprecated `std::vec::from_elem` (use `vec![x; n]`).

## To Rust 1.100

[Release notes](https://raw.githubusercontent.com/rust-lang/rust/refs/tags/1.100.0/RELEASES.md)

- The never-type fallback is `!` on every Edition. Inference in ignored generic results can change, and more code can be reported unreachable.
- Closures capture `if let` variables more precisely, some `Box` impls are generic over allocators, and dyn-compatibility is checked in more places. Each can surface compile errors.
- `box` patterns are no longer syntax, `aligned_fields_in_packed` is denied by default, and repeated `#[repr(..)]` attributes are linted.
- `str::escape_debug` always escapes grapheme extenders, and Unicode data moves to 18.0.0. Snapshot tests of escaped or classified text may change.
- Cargo's intermediate build directory has a new layout. Find artifacts through Cargo's JSON messages or the final outputs, not `deps/` or `build/*/out`. `cargo install` uses the packaged lockfile by default.
- Cargo emits its own lints by default, including unused dependencies, unless `rust-version` is below 1.79. Read `explain cargo_unused_dependencies` before adding `[lints.cargo]`, which older Cargo releases reject.

## CI caches and Miri

- Build tools and build scripts can persist environment variables in `target/`, and [Miri did so](https://blog.rust-lang.org/2026/09/21/github-actions-leaking-secrets-when-miri-output-is-cached/) before nightly 2026-09-22. Keep secrets out of Cargo and Miri steps whose output cache untrusted contributors can read.
- Check configuration and access boundaries, never secret values or cached contents. If exposure is suspected, report the job and cache scope, and recommend isolating the step, clearing the cache, and reviewing credentials; those actions need the owner's approval.
