# Maintaining this skill

## Where a rule lives

- `scripts/cli/src/rules.rs` holds every rule that depends on a Rust version, and `explain` is the only place for its details. `target.rs` resolves the package; it rarely changes with a release.
- `conventions.md` holds every rule that does not depend on a version. The CLI embeds it and prints a section when one of the topics in its heading is requested. `toolchain-upgrades.md` holds compiler patches and upgrade notes.
- The conventions are one set in our own terms: a principle in `SKILL.md` first, then a topic rule only for what the principle does not decide. Fold a new idea into the rule it belongs to instead of appending it.
- `scripts/examples` holds the code that `explain` prints, as a crate of its own because it needs the newest audited Rust. The CLI keeps the lowest `rust-version` that builds it, so that installing the skill needs no recent toolchain.
- The CLI depends on `toml` and `serde_json` only. Another dependency needs a reason that outweighs a longer first build, and must build on the same `rust-version`.
- Keep every rule usable in any Rust project. Repository names, paths, layouts, and gate commands belong in that repository's instructions.

## Adding a version-gated rule

Add one only when an official Rust release announces the feature as stable, the advice is broadly reusable and improves clarity, safety, diagnostics, compatibility, or a measured cost, and the text states when not to use it. Leave out unstable features, dependency advice, narrow API additions, and syntax churn.

- Mark a feature that only the running Cargo reads, such as `.cargo/config.toml` or a Cargo diagnostic, with `.toolchain()`. A manifest key stays on the MSRV, because every supported Cargo reads the manifest. When the text of a `.toolchain()` rule names a manifest key, state the MSRV that key needs, and add `.msrv_floor(..)` when Cargo itself ignores the feature below some `rust-version`.
- Compile new syntax on Editions 2015, 2018, 2021, and 2024. If one rejects it, add `.edition(..)` and an entry in the `edition_gates_match_compiler_probes` test.
- Give a rule an example when its syntax or import is too new to be common knowledge. An example is a file in `scripts/examples/src/` with a test in `lib.rs`.
- Give every rule about source code a probe, `scripts/cli/probes/<id>.rs`, that uses each position and each API its text names. `scripts/check-rule-versions.sh` compiles it on the stated release and on the one before. Give every `cargo_` rule a line and a check function in that script, one for each version its text depends on. CI runs the whole script on every push.
- A feature that reached a second place in a later release is a second rule with its own version, as with `use<..>` in traits and nested `offset_of!` paths. A convention that names a newer feature says from which release. `explain` links the announcement of the rule's release; the build fails until `announcement_date` knows its date.

## Evaluating with real agents

`evals/run.py` gives the same task to Claude Code, Codex, or OMP; `--baseline` repeats it with only this skill switched off. Each run is a model call on your account. Run it after a change to `SKILL.md`, its description, or the CLI output, and add a case when an agent misused a rule. Both `evals/` and the maintenance scripts live in the development repository and are omitted from lightweight user archives.

- The agents load the installed skill, so install the change first. Keep `evals/` out of that copy, because agents search the skill directory and would find the answers: `git -C ~/.agents/skills/use-modern-rust sparse-checkout set --no-cone '/*' '!/evals/'`.
- The agent sees an isolated `RUSTUP_HOME` with only the newest audited toolchain and a private `TMPDIR`. The grader builds a copy of the result at another path, on each package's declared MSRV (resolving `[workspace.package]` inheritance), so each of those toolchains must be installed on the host.
- A run ends as `PASS`, `FAIL` with the reason, or `ERROR` (excluded from pass/fail rates and reported separately) when it says nothing about the skill: a timeout, a non-zero agent exit, an agent that saw `evals/cases/`, a baseline run that read the skill anyway, or a run that bypassed the isolated `RUSTUP_HOME`. `cli` counts both text headers and `--format json` answers for a declared package; reading `SKILL.md` alone is `no-cli`.
- `--output DIR` writes per-run `.jsonl` transcripts and `<agent>.json` with the skill version, Git commit, agent version, actual model, target MSRVs and Editions, elapsed seconds, tokens when reported, and changed files. Compare rates across multiple runs with `--runs`. After a full run, update `docs/evaluation.md` and the table in `README.md`.
- Grade the result, not its wording: prefer a build, a test, or the binary to a text pattern. `checks.json` lists `"packages"` for multi-crate cases, optional `"keep_dependencies": true`, and `"answers"` mapping `"unchanged"`, at least one passing answer (`[]`), and each mistake the case targets to the checks it must fail.
- Each grading Cargo command has a 60-second limit. A timeout stops its process group and counts as `ERROR`, not a failed answer or a detected regression.
- For a single library, `forbid_unsafe` rejects unsafe code before running tests. `compile_fail` maps targets in `hidden/tests/` to acceptable compiler error codes for invalid downstream uses. Keep one invalid operation per target. These type checks can still run without executing a rejected answer.
- Put a separate downstream build in `hidden/consumer/Cargo.toml` when the test harness itself supplies facilities the caller must not need, such as `std` or a global allocator.
- For a tests-only task, `test_target` names the submitted integration test in `tests/`. It must pass against the original library and report a failed test for each replacement `src/lib.rs` in `regressions/*.rs`. Build errors do not count as detected regressions.
- `keep_files` lists unrelated files an edit must leave unchanged. For a review-only task, `review` lists the expected lines in `review.txt` (order independent). Grade the findings, not whether the deliberately flawed input compiles. No source edits are allowed.
- After a change to `run.py` or a case, run `uv run --no-project python evals/test_run.py`. It grades those answers and calls no agent.

## New Rust release

1. Read the announcement, the release notes, and the Cargo changelog, and check the Rust blog for patch, rustup, and security posts since the audit date that `info` prints.
2. Write the probe first and compile it with the new and the previous toolchain, for each behavior the text will claim.
3. Add rules, newest first, and upgrade notes. Update `AUDITED_THROUGH` and `AUDIT_DATE`.
4. Set the same new version in `scripts/VERSION`, `Cargo.toml`, and `Cargo.lock`. The wrapper caches the binary by version, so an edit to `conventions.md` needs this too.
5. Set `rust-version` in `scripts/examples` to the audited release, and update that release in `README.md`. When the `rust-version` of the CLI changes, update it there and in `docs/`.
6. Add a `CHANGELOG.md` section for the version in `scripts/VERSION`; CI compares the newest section with it. Record the features you left out below, with the reason unless it is the default one.
7. Run `scripts/check-msrv.sh` and `scripts/check-rule-versions.sh`, then `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` in `scripts/cli` and `scripts/examples`. Set `CARGO_TARGET_DIR` outside the skill. rustfmt skips the rule table when a line is very long, so keep one argument per line by hand.

## Reviewed and left out

Releases 1.70 to 1.99 were checked on 2026-12-29 against the language, library, stabilized API, and Cargo sections of the [release notes](https://github.com/rust-lang/rust/blob/1.101.0/RELEASES.md) and the added and changed sections of the [Cargo changelog](https://doc.rust-lang.org/cargo/CHANGELOG.html).

An entry without a reason is a narrow addition: its own documentation is enough advice, and the MSRV check in `SKILL.md` finds a use that is too early. Lints, target features, platform intrinsics, trait impls, and functions that became `const` are left out of every release and not listed.

- 1.101: `Vec::try_remove`, `String::into_chars`, `CStr::display`, the `fmt` builder `*_with` methods, `NonZero` conversions, funnel shifts, `try_cast_aligned`, pointer `cast_slice`, `#[inline(always)]` with `#[target_feature]`, `build.profile`, `install.profile`, and `-Cembed-metadata`. The Clippy changelog had no 1.101 section on 2026-12-25.
- 1.100: the `Allocator` API, `conjure_zst`, `UnsafeCell` accessors, `extern "custom"`, `Box::take`, `Vec::from_fn`, `bool::toggle`, and the `map` methods on `Box`, `Rc`, and `Arc`.
- 1.99: `Vec::into_parts`, `Box::into_non_null`, `VecDeque::retain_back`, `fs::set_times`, and the `debug` profile. C-variadic definitions and custom attributes on `mod foo;` serve few crates. Overriding `default-features` of an inherited dependency is a workspace layout choice, and Cargo 1.98 rejects the manifest.
- 1.98: `strip_circumfix`, `substr_range`, `subslice_range`, `Option::map_or_default`, `bool::ok_or`, UTF-16 decoding on `String`, `Atomic::from_mut`, and `PathBuf::into_string`. `core::derive` changes only an import path.
- 1.97: `highest_one`, `lowest_one`, `bit_width`, the `isolate_*` methods, `cfg(target_has_atomic_primitive_alignment)`, and `resolver.lockfile-path`.
- 1.96: `expr` metavariables in `cfg`, and a dependency with both a Git repository and an alternate registry.
- 1.95: `Vec::push_mut`, `Vec::insert_mut`, `update` and `try_update` on atomics, `as_ref_unchecked`, and `Layout::repeat`. `hint::cold_path` needs a measurement in each case.
- 1.94: `element_offset`, `LazyLock::get`, `LazyLock::force_mut`, `Peekable::next_if_map`, and math constants. The configuration key `include` is a repository layout choice. TOML 1.1 syntax in `Cargo.toml` is cosmetic, and Cargo before 1.94 rejects it.
- 1.93: `Vec::into_raw_parts`, `as_array` on slices, `VecDeque::pop_front_if`, `fmt::from_fn`, `Duration::from_nanos_u128`, `char::MAX_LEN_UTF8`, and the `MaybeUninit` slice methods.
- 1.92: `RwLockWriteGuard::downgrade`, `new_zeroed`, `btree_map::Entry::insert_entry`, and `&raw` on union fields in safe code.
- 1.91: `Path::file_prefix`, `Path::with_added_extension`, `Duration::from_mins`, `array::repeat`, `iter::chain`, `BTreeMap::extract_if`, `carrying_add`, `floor_char_boundary`, and `AtomicPtr::fetch_ptr_add`. `build.build-dir` and `host-tuple` configure one machine or CI job.
- 1.90: `checked_sub_signed` and its siblings. `cargo publish --workspace` belongs to a release process.
- 1.89: `File::lock`, `Result::flatten`, `NonNull::from_ref`, `NonZero<char>`, `OsString::leak`, and `repr(u128)`.
- 1.88: `Cell::update`, `HashMap::extract_if`, `as_chunks`, and `cfg(true)`. Naked functions serve few crates, and `hint::select_unpredictable` needs a measurement in each case.
- 1.87: `Vec::extract_if`, `split_off_first`, `io::pipe`, `is_multiple_of`, `cast_signed`, `unbounded_shl`, `offset_from_unsigned`, `String::extend_from_within`, and `asm_goto`.
- 1.86: `Vec::pop_if`, `OnceLock::wait`, `next_up`, and `NonZero::count_ones`. Safe `#[target_feature]` functions serve few crates.
- 1.85: `ptr::fn_addr_eq`, `midpoint`, and `#[diagnostic::do_not_recommend]`. Edition 2024 is a migration that needs a request.
- 1.84: `isqrt`, `Pin::as_deref_mut`, and `cargo::error` in build scripts. The strict provenance methods matter only to code that converts between pointers and integers.
- 1.83: `ControlFlow::break_value`, `Option::get_or_insert_default`, `Waker::new`, `hash_map::Entry::insert_entry`, new `ErrorKind` variants, `BufRead::skip_until`, and `package.autolib`. Mutable references in `const fn` need no new syntax. Cargo chooses the lockfile format from `rust-version`, so no advice is needed.
- 1.82: `Option::is_none_or`, `is_sorted`, `iter::repeat_n`, `new_uninit`, and `cargo info`. Omitting patterns for empty types and float arithmetic in `const fn` need no new syntax.
- 1.81: `fs::exists`, `hint::assert_unchecked`, `Duration::abs_diff`, `IoSlice::advance`, and the `PanicHookInfo` rename.
- 1.80: `Option::take_if`, `split_at_checked`, `trim_ascii`, `as_flattened`, `Seek::seek_relative`, pointer methods on `NonNull`, `Ipv4Addr::to_bits`, and exclusive range patterns. The compiler checks `cfg` names by itself and explains how to declare a custom one.
- 1.79: `path::absolute`, `utf8_chunks`, `unchecked_add`, `io::Error::downcast`, generic `NonZero`, inline `const` blocks, and associated type bounds. `cargo add` respects `rust-version` by itself.
- 1.78: `cfg(target_abi)`. `#[diagnostic::on_unimplemented]` helps only traits that callers often fail to implement.
- 1.77: `array::each_ref`, `first_chunk`, `chunk_by`, `File::create_new`, `core::net`, `Mutex::clear_poison`, and recursive `async fn`. The `cargo::` syntax in build scripts gains little over `cargo:`; Cargo 1.73 to 1.76 rejects it, and older releases ignore the directive without an error.
- 1.76: `Result::inspect_err`, `Option::inspect`, `Arc::unwrap_or_clone`, `ptr::from_ref`, `ptr::addr_eq`, and `type_name_of_val`.
- 1.75: `Option::as_slice`, `File::set_times`, `byte_add` on pointers, and `Atomic*::from_ptr`. `impl Trait` as a return type in traits raises the questions that `async_fn_in_trait` answers. Omitting `package.version` saves one line, and Cargo 1.74 rejects the manifest.
- 1.74: `io::Error::other`, `Saturating`, `OsStr::as_encoded_bytes`, and `--keep-going`. Registry authentication is a site policy.
- 1.73: `div_ceil`, `next_multiple_of`, `LocalKey::with_borrow`, and `unix::fs::chown`.
- 1.72: `String::leak`.
- 1.71: `BuildHasher::hash_one`, `CStr::is_empty`, `raw-dylib`, and named `debug` levels in profiles, which Cargo 1.70 rejects.
- 1.70: `Option::is_some_and`, `Result::is_ok_and`, `IsTerminal`, `Rc::into_inner`, `BinaryHeap::retain`, and `NonZero*::MIN`.
