use std::fmt;

use serde_json::{Value, json};

use crate::target::{RustVersion, Target};
use Recommendation::*;
use Topic::*;

pub const COVERAGE_FLOOR: RustVersion = RustVersion::new(1, 70, 0);
pub const AUDITED_THROUGH: RustVersion = RustVersion::new(1, 101, 0);
pub const AUDIT_DATE: &str = "2026-12-29";

const CONVENTIONS: &str = include_str!("../../../references/conventions.md");

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Topic {
    Api,
    Types,
    Errors,
    Docs,
    Async,
    Concurrency,
    Unsafe,
    Ffi,
    Performance,
    Macros,
    Panics,
    Logging,
    Cargo,
    Lints,
    Style,
    Tests,
    Arithmetic,
    Collections,
    ControlFlow,
    Platform,
}

pub const TOPIC_NAMES: &str = "api, types, errors, docs, async, concurrency, unsafe, ffi, performance, macros, panics, logging, cargo, lints, style, tests, arithmetic, collections, control-flow, platform";

pub const TOPICS: &[(&str, Topic)] = &[
    ("api", Api),
    ("types", Types),
    ("errors", Errors),
    ("docs", Docs),
    ("async", Async),
    ("concurrency", Concurrency),
    ("unsafe", Unsafe),
    ("ffi", Ffi),
    ("performance", Performance),
    ("macros", Macros),
    ("panics", Panics),
    ("logging", Logging),
    ("cargo", Cargo),
    ("lints", Lints),
    ("style", Style),
    ("tests", Tests),
    ("arithmetic", Arithmetic),
    ("collections", Collections),
    ("control-flow", ControlFlow),
    ("platform", Platform),
];

impl Topic {
    pub const fn bit(self) -> u32 {
        1u32 << (self as u8)
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "api" => Ok(Api),
            "types" => Ok(Types),
            "errors" => Ok(Errors),
            "docs" => Ok(Docs),
            "async" => Ok(Async),
            "concurrency" => Ok(Concurrency),
            "unsafe" => Ok(Unsafe),
            "ffi" => Ok(Ffi),
            "performance" => Ok(Performance),
            "macros" => Ok(Macros),
            "panics" => Ok(Panics),
            "logging" => Ok(Logging),
            "cargo" => Ok(Cargo),
            "lints" => Ok(Lints),
            "style" => Ok(Style),
            "tests" => Ok(Tests),
            "arithmetic" => Ok(Arithmetic),
            "collections" => Ok(Collections),
            "control-flow" => Ok(ControlFlow),
            "platform" => Ok(Platform),
            _ => Err(format!(
                "unknown topic `{value}`; expected one of: {TOPIC_NAMES}"
            )),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TopicSet(u32);

impl TopicSet {
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn insert(&mut self, topic: Topic) {
        self.0 |= topic.bit();
    }

    pub const fn contains(self, topic: Topic) -> bool {
        (self.0 & topic.bit()) != 0
    }

    pub const fn intersects(self, mask: u32) -> bool {
        (self.0 & mask) != 0
    }
}

const fn topic_mask(topics: &[Topic]) -> u32 {
    let mut mask = 0u32;
    let mut index = 0;
    while index < topics.len() {
        mask |= topics[index].bit();
        index += 1;
    }
    mask
}

pub fn conventions(topics: TopicSet) -> impl Iterator<Item = &'static str> {
    CONVENTIONS
        .split("\n## ")
        .skip(1)
        .filter_map(move |section| {
            let (heading, body) = section.split_once('\n').unwrap_or((section, ""));
            heading
                .split(", ")
                .any(|name| Topic::parse(name).is_ok_and(|topic| topics.contains(topic)))
                .then_some(body.trim())
        })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Recommendation {
    Standard,
    Conditional,
    Optional,
}

/// Selects which version unlocks a rule.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Gate {
    /// Source syntax and `Cargo.toml` keys must work on every supported MSRV compiler.
    Msrv,
    /// `.cargo/config.toml` keys and Cargo diagnostics depend on the running toolchain.
    Toolchain,
}

pub struct Rule {
    pub id: &'static str,
    since: RustVersion,
    gate: Gate,
    /// The lowest declared MSRV for which Cargo applies a toolchain-gated feature.
    msrv_floor: Option<RustVersion>,
    edition: u16,
    topic_mask: u32,
    recommendation: Recommendation,
    announced: &'static str,
    pub summary: &'static str,
    pub guidance: &'static str,
    pub example: Option<&'static str>,
}

/// Fails at compile time if a rule names a release with no recorded announcement date.
const fn announcement_date(minor: u64) -> &'static str {
    match minor {
        101 => "2026/12/24",
        100 => "2026/11/12",
        99 => "2026/10/01",
        98 => "2026/08/20",
        97 => "2026/07/09",
        96 => "2026/05/28",
        95 => "2026/04/16",
        94 => "2026/03/05",
        93 => "2026/01/22",
        92 => "2025/12/11",
        91 => "2025/10/30",
        89 => "2025/08/07",
        88 => "2025/06/26",
        87 => "2025/05/15",
        86 => "2025/04/03",
        85 => "2025/02/20",
        84 => "2025/01/09",
        83 => "2024/11/28",
        82 => "2024/10/17",
        81 => "2024/09/05",
        80 => "2024/07/25",
        79 => "2024/06/13",
        78 => "2024/05/02",
        77 => "2024/03/21",
        75 => "2023/12/28",
        74 => "2023/11/16",
        71 => "2023/07/13",
        70 => "2023/06/01",
        _ => panic!("add the date of the release announcement"),
    }
}

const fn rule(
    id: &'static str,
    minor: u64,
    topics: &'static [Topic],
    recommendation: Recommendation,
    summary: &'static str,
    guidance: &'static str,
) -> Rule {
    Rule {
        id,
        since: RustVersion::new(1, minor, 0),
        gate: Gate::Msrv,
        msrv_floor: None,
        edition: 2015,
        topic_mask: topic_mask(topics),
        recommendation,
        announced: announcement_date(minor),
        summary,
        guidance,
        example: None,
    }
}

impl Rule {
    const fn edition(mut self, minimum: u16) -> Self {
        self.edition = minimum;
        self
    }

    const fn toolchain(mut self) -> Self {
        self.gate = Gate::Toolchain;
        self
    }

    const fn msrv_floor(mut self, minor: u64) -> Self {
        self.msrv_floor = Some(RustVersion::new(1, minor, 0));
        self
    }

    const fn example(mut self, code: &'static str) -> Self {
        self.example = Some(code);
        self
    }

    pub fn since(&self) -> RustVersion {
        self.since
    }

    pub fn is_toolchain_gated(&self) -> bool {
        self.gate == Gate::Toolchain
    }

    pub fn is_available(&self, target: &Target) -> bool {
        let version = match self.gate {
            Gate::Msrv => target.rust_version,
            Gate::Toolchain => target.effective_cargo_version(),
        };
        let below_floor = self
            .msrv_floor
            .zip(target.rust_version)
            .is_some_and(|(floor, msrv)| msrv < floor);
        version.is_some_and(|actual| actual >= self.since)
            && !below_floor
            && (self.edition == 2015 || target.edition.is_some_and(|actual| actual >= self.edition))
    }

    pub fn matches(&self, topics: TopicSet) -> bool {
        topics.intersects(self.topic_mask)
    }

    pub fn requirement(&self) -> RuleRequirement<'_> {
        RuleRequirement(self)
    }

    pub fn announcement(&self) -> RuleAnnouncement<'_> {
        RuleAnnouncement(self)
    }

    pub fn strength(&self) -> &'static str {
        match self.recommendation {
            Standard => "",
            Conditional => " (conditional)",
            Optional => " (optional)",
        }
    }

    pub fn summary_json(&self) -> Value {
        let topics: Vec<&str> = TOPICS
            .iter()
            .filter(|(_, topic)| (self.topic_mask & topic.bit()) != 0)
            .map(|(name, _)| *name)
            .collect();
        json!({
            "id": self.id,
            "minimum_rust": self.since.to_string(),
            "minimum_msrv": self.msrv_floor.map(|floor| floor.to_string()),
            "minimum_edition": (self.edition != 2015).then_some(self.edition),
            "version_source": match self.gate {
                Gate::Msrv => "msrv",
                Gate::Toolchain => "msrv or toolchain",
            },
            "recommendation": match self.recommendation {
                Standard => "standard",
                Conditional => "conditional",
                Optional => "optional",
            },
            "topics": topics,
            "has_example": self.example.is_some(),
            "summary": self.summary,
        })
    }

    pub fn detail_json(&self) -> Value {
        let mut rule = self.summary_json();
        rule["guidance"] = json!(self.guidance);
        rule["example"] = json!(self.example);
        rule["source"] = json!(self.announcement().to_string());
        rule
    }
}

pub struct RuleRequirement<'a>(&'a Rule);

impl fmt::Display for RuleRequirement<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rule = self.0;
        match rule.gate {
            Gate::Msrv => write!(formatter, "{}", rule.since)?,
            Gate::Toolchain => write!(formatter, "toolchain {}", rule.since)?,
        }
        if let Some(floor) = rule.msrv_floor {
            write!(formatter, ", MSRV {floor}")?;
        }
        if rule.edition != 2015 {
            write!(formatter, ", Edition {}", rule.edition)?;
        }
        Ok(())
    }
}

pub struct RuleAnnouncement<'a>(&'a Rule);

impl fmt::Display for RuleAnnouncement<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rule = self.0;
        write!(
            formatter,
            "https://blog.rust-lang.org/{}/Rust-1.{}.0/",
            rule.announced,
            rule.since.minor()
        )
    }
}

pub fn find(ids: &[String]) -> Result<Vec<&'static Rule>, String> {
    if ids.is_empty() {
        return Err("explain requires at least one rule ID".to_owned());
    }
    let mut found = Vec::with_capacity(ids.len());
    for id in ids {
        let rule = RULES
            .iter()
            .find(|rule| rule.id == id.as_str())
            .ok_or_else(|| format!("unknown guideline ID `{id}`"))?;
        if !found.iter().any(|existing: &&Rule| existing.id == rule.id) {
            found.push(rule);
        }
    }
    Ok(found)
}

pub const RULES: &[Rule] = &[
    rule(
        "sync_view",
        101,
        &[Api, Concurrency],
        Conditional,
        "Make a type Sync with SyncView when its non-Sync field only needs &mut.",
        "`std::sync::SyncView<T>` is always `Sync`, exposing non-`Sync` `T` only via `&mut` (`as_mut`, `as_pin_mut`) or `into_inner`. Use it for fields like `mpsc::Receiver` or boxed `Send` futures instead of a bound-only `Mutex` or `unsafe impl Sync`. Keep `Mutex` when `&self` needs access; it does not add `Send`.",
    )
    .example(include_str!("../../examples/src/sync_view.rs")),
    rule(
        "slice_split_once",
        101,
        &[Style, Collections],
        Standard,
        "Split a slice on its first or last matching element with split_once/rsplit_once.",
        "Returns parts before and after one matching element (excluding it), or `None`, replacing `position` plus manual slicing. Matches one element only: keep subslice search for multi-element delimiters (e.g. `b\"\\r\\n\"`), `split`/`splitn` for 3+ parts, and `position` when the index is needed.",
    )
    .example(include_str!("../../examples/src/slice_split_once.rs")),
    rule(
        "cargo_trim_paths",
        101,
        &[Cargo],
        Conditional,
        "Strip local paths from distributed artifacts via profile trim-paths = \"object\".",
        "Default stays `\"none\"`. `\"object\"` remaps paths in executables/libraries; `\"all\"` also remaps diagnostics/JSON and can break editors/tools. Cargo < 1.101 rejects the key. Never distribute `*.trim-paths.json` beside debuginfo artifacts (keeps raw paths). Linkers, build scripts, and external tools can still embed paths; inspect artifacts before dropping `--remap-path-prefix`.",
    )
    .example(include_str!("../../examples/cargo/cargo_trim_paths.toml")),
    rule(
        "optimize_attribute",
        101,
        &[Performance],
        Conditional,
        "Override one measured function's optimization level with #[optimize(size | speed | none)].",
        "Use only with size/profile evidence; no-op at `opt-level=0`. Keep `none` to debugging (conflicts with `#[inline]`; overflow checks still follow the crate). It is a hint—never rely on it for correctness, constant-time code, or zeroizing secrets.",
    )
    .example(include_str!("../../examples/src/optimize_attribute.rs")),
    rule(
        "pointer_try_cast_aligned",
        101,
        &[Unsafe, Ffi],
        Conditional,
        "Check pointer alignment while casting with try_cast_aligned.",
        "`<*const T>::try_cast_aligned`, `<*mut T>::try_cast_aligned`, and `NonNull::try_cast_aligned` combine alignment checks and pointer casts into `Option`, replacing manual modulo checks before `.cast()`. They verify alignment only—never assume non-nullness (for raw pointers), provenance, allocation bounds, aliasing, or valid target bit patterns.",
    )
    .example(include_str!(
        "../../examples/src/pointer_try_cast_aligned.rs"
    )),
    rule(
        "cstr_display",
        101,
        &[Ffi, Logging, Style],
        Standard,
        "Format a CStr lossily for display or logs with CStr::display().",
        "`cstr.display()` formats a `CStr` directly without allocating a `Cow<str>` from `to_string_lossy()`. It replaces invalid UTF-8 with `U+FFFD`, so reserve it for human-readable output and logs—keep `to_str()` or `to_bytes()` for protocols, paths, identifiers, or lossless FFI round-trips.",
    )
    .example(include_str!("../../examples/src/cstr_display.rs")),
    rule(
        "debug_closure_helpers",
        101,
        &[Docs, Logging, Performance],
        Standard,
        "Format custom Debug fields inline with Debug*::field_with/entry_with.",
        "`DebugStruct::field_with`, `DebugTuple::field_with`, `DebugList::entry_with`, `DebugSet::entry_with`, and `DebugMap::key_with`/`value_with` replace throwaway `Debug` wrapper structs for custom formatting and secret redaction. Keep closures pure and cheap without allocations or side effects; never emit unredacted secrets or PII.",
    )
    .example(include_str!("../../examples/src/debug_closure_helpers.rs")),
    rule(
        "drop_guard",
        100,
        &[ControlFlow, Concurrency, Errors],
        Standard,
        "Use core::mem::DropGuard instead of a one-off scope-exit cleanup struct.",
        "Runs on every exit (`?`, unwinding) and derefs to its value. Keep `impl Drop` for resource-owning types with methods/traits or named types (`DropGuard<T, fn(T)>` names non-capturing closures unless `Deref` leaks privacy). Bind to a named variable: `let _ = ..` drops immediately and is a compile error from 1.101. Preserve drop order, keep guards across `.await` `Send`, and use `DropGuard::dismiss` instead of disarm flags or `mem::forget`.",
    )
    .example(include_str!("../../examples/src/drop_guard.rs")),
    rule(
        "never_type",
        100,
        &[Api, ControlFlow, Errors, Types],
        Optional,
        "Write ! where a value or error is impossible.",
        "`!` works in every type position and `Infallible` is an alias of it, preserving existing contracts. Write `Result<T, !>` or `-> !` in new code and unwrap with `let Ok(value) = result;`; do not churn existing `Infallible`.",
    )
    .example(include_str!("../../examples/src/never_type.rs")),
    rule(
        "trim_prefix_suffix",
        100,
        &[Style, Collections],
        Standard,
        "Use trim_prefix/trim_suffix when the remainder is needed even if the affix is absent.",
        "Removes one matching affix on `str`/slices or returns the input, replacing `strip_prefix(..).unwrap_or(v)` (`Path` has `trim_prefix` only). Keep `strip_*` when presence matters, and `trim_start_matches`/`trim_end_matches` for repeated removal.",
    )
    .example(include_str!("../../examples/src/trim_prefix_suffix.rs")),
    rule(
        "cargo_unused_dependencies",
        100,
        &[Cargo, Lints],
        Conditional,
        "Treat Cargo's unused-dependency lints as candidates until all table targets build.",
        "Reported only when `rust-version` is unset or >= 1.79. `[lints.cargo]` is a manifest key: Cargo 1.74–1.78 reject it, and 1.79–1.99 warn on an unused key—add only with MSRV >= 1.79. `--bin`/`-p` can skip `[dependencies]`, `[dev-dependencies]` are unchecked, and deps kept only to enable transitive features or pin versions are false positives.",
    )
    .toolchain()
    .msrv_floor(79)
    .example(include_str!(
        "../../examples/cargo/cargo_unused_dependencies.toml"
    )),
    rule(
        "cargo_min_publish_age",
        100,
        &[Cargo],
        Conditional,
        "Configure dependency cooldowns only as a reviewed supply-chain policy.",
        "`[registry] global-min-publish-age` in `.cargo/config.toml` skips versions newer than the window. Existing `Cargo.lock` entries stay, entries without publish times are unaffected, and `cargo install` ignores it. `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` bypasses once; keep reviewing updates.",
    )
    .toolchain()
    .example(include_str!(
        "../../examples/cargo/cargo_min_publish_age.toml"
    )),
    rule(
        "allocator_api",
        100,
        &[Api, Performance, Unsafe],
        Conditional,
        "Use the Allocator API only when custom allocation strategy is a measured need.",
        "`std::alloc::{Allocator, Global, AllocError}` with `Box::new_in`/`Vec::new_in` enables custom allocators on stable. Stable collection coverage is limited (`Box` and `Vec` today, not `HashMap` or `String`), `unsafe trait Allocator` has strict layout, validity, and no-unwind invariants, and exposing `A: Allocator` adds public generic complexity—keep `Global` unless callers supply custom allocators.",
    )
    .example(include_str!("../../examples/src/allocator_api.rs")),
    rule(
        "raw_pointer_layout",
        99,
        &[Ffi, Unsafe],
        Conditional,
        "Query layout from a raw pointer where an existing unsafe boundary cannot form a reference.",
        "Use `Layout::for_value_raw`, `size_of_val_raw`, or `align_of_val_raw` only there, and the safe reference-based APIs otherwise. Prove the metadata and size requirements of the chosen API. Knowing the layout does not make the pointer valid or dereferenceable.",
    )
    .example(include_str!("../../examples/src/raw_pointer_layout.rs")),
    rule(
        "owned_lossy_utf8",
        99,
        &[Performance],
        Conditional,
        "Convert owned bytes lossily only when replacing invalid UTF-8 is already the contract.",
        "Use `String::from_utf8_lossy_owned` for an owned `Vec<u8>` or `FromUtf8Error::into_utf8_lossy` for an owned error. Keep strict decoding for protocol, path, identifier, and signature bytes, and borrowed `from_utf8_lossy` when a `Cow<str>` is enough. Allocation reuse is not guaranteed; measure before claiming a gain.",
    )
    .example(include_str!("../../examples/src/owned_lossy_utf8.rs")),
    rule(
        "integer_format_into",
        98,
        &[Performance],
        Conditional,
        "Format integers into a reusable NumBuffer on a measured hot path.",
        "`format_into` writes a primitive integer in decimal into a `core::fmt::NumBuffer` without the dynamic dispatch of general formatting. Keep `format!` and `write!` elsewhere.",
    )
    .example(include_str!("../../examples/src/integer_format_into.rs")),
    rule(
        "algebraic_float_ops",
        98,
        &[Performance],
        Conditional,
        "Use algebraic float methods only where non-deterministic rounding is acceptable.",
        "`algebraic_add` and its siblings allow reassociation and wider vectorization. Use them on a measured hot path, never where reproducibility or exact rounding matters.",
    )
    .example(include_str!("../../examples/src/algebraic_float_ops.rs")),
    rule(
        "cargo_build_warnings",
        97,
        &[Cargo, Lints],
        Conditional,
        "Deny warnings in CI with build.warnings instead of RUSTFLAGS.",
        "`build.warnings` in Cargo configuration or `CARGO_BUILD_WARNINGS=deny` does not invalidate the build cache, unlike `RUSTFLAGS=-Dwarnings`. Use it where CI or workspace policy already treats warnings as failures.",
    )
    .toolchain()
    .example(include_str!(
        "../../examples/cargo/cargo_build_warnings.toml"
    )),
    rule(
        "assert_matches",
        96,
        &[Tests],
        Standard,
        "Use assert_matches! when a failure should show the value that did not match.",
        "Prefer `assert_matches!` or `debug_assert_matches!` to `assert!(matches!(..))` when the value implements `Debug`. Import the macro explicitly from `core` or `std`, and avoid a clash with a third-party macro of the same name.",
    )
    .example(include_str!("../../examples/src/assert_matches.rs")),
    rule(
        "core_range_types",
        96,
        &[Api, Collections],
        Standard,
        "Accept impl RangeBounds publicly, and store core::range types when a range must be Copy.",
        "`core::range` types implement `IntoIterator` rather than `Iterator`, so they can be `Copy`. `impl RangeBounds` accepts both the new and the legacy types; range syntax still produces the legacy ones.",
    )
    .example(include_str!("../../examples/src/core_range_types.rs")),
    rule(
        "if_let_guards",
        95,
        &[ControlFlow],
        Standard,
        "Bind a pattern in a match guard when the condition belongs to that arm.",
        "An `if let` guard removes nesting inside the arm. It can chain more conditions with `&&` in every Edition. Guard patterns do not count toward exhaustiveness, so keep the remaining arms complete.",
    )
    .example(include_str!("../../examples/src/if_let_guards.rs")),
    rule(
        "cfg_select",
        95,
        &[Platform],
        Standard,
        "Use cfg_select! for mutually exclusive compile-time branches.",
        "It takes the first matching arm and can replace repeated `#[cfg]` blocks. Keep the branch order, and an explicit fallback where one is required.",
    )
    .example(include_str!("../../examples/src/cfg_select.rs")),
    rule(
        "atomic_update",
        95,
        &[Concurrency],
        Standard,
        "Use Atomic*::update/try_update instead of hand-written CAS loops.",
        "`update` handles infallible read-modify-write loops without `Result` boilerplate, and `try_update` replaces `fetch_update` with `Option`-based short-circuiting. Choose `set_order` and `fetch_order` explicitly (never default to `Relaxed` for cross-thread sync), and keep the closure pure and fast because contention retries re-run it.",
    )
    .example(include_str!("../../examples/src/atomic_update.rs")),
    rule(
        "slice_array_windows",
        94,
        &[Collections],
        Standard,
        "Use array_windows for overlapping windows of a constant size.",
        "It gives `&[T; N]`, so destructuring and indexing need no bounds reasoning. Keep `windows` for a dynamic size or a slice contract.",
    )
    .example(include_str!("../../examples/src/slice_array_windows.rs")),
    rule(
        "maybe_uninit_slice",
        93,
        &[Unsafe, Performance],
        Conditional,
        "Use MaybeUninit slice methods instead of manual slice casts and raw copies.",
        "Prefer safe `write_copy_of_slice`/`write_clone_of_slice` (panic-safe cleanup) to initialize `[MaybeUninit<T>]`, and `assume_init_ref`/`assume_init_mut`/`assume_init_drop` over manual slice casts. Keep initialized buffers unless avoiding zero-init is measured; prove full subslice init before `assume_init_*` and never double-drop.",
    )
    .example(include_str!("../../examples/src/maybe_uninit_slice.rs")),
    rule(
        "cfg_attributes_in_asm",
        93,
        &[Ffi, Platform, Unsafe],
        Conditional,
        "Put #[cfg] on individual asm! lines instead of duplicating the block.",
        "It works in `asm!`, `global_asm!`, and `naked_asm!`. Check the register, layout, and safety invariant for every resulting configuration.",
    )
    .example(include_str!("../../examples/src/cfg_attributes_in_asm.rs")),
    rule(
        "fmt_from_fn",
        93,
        &[Logging, Performance, Style],
        Standard,
        "Use fmt::from_fn for one-off lazy Display/Debug formatting without wrapper structs.",
        "`std::fmt::from_fn` (const from 1.95) formats values directly into a `Formatter` without intermediate `String` allocations or throwaway newtypes. Keep the closure pure and inexpensive—it runs each time the value is formatted—and prefer a named type for reusable or `'static` formatters.",
    )
    .example(include_str!("../../examples/src/fmt_from_fn.rs")),
    rule(
        "slice_as_array",
        93,
        &[Collections, Style],
        Standard,
        "Convert an exact-length slice to an array reference with as_array/as_mut_array.",
        "`slice.as_array::<N>()` and `as_mut_array::<N>()` return `Option<&[T; N]>` or `Option<&mut [T; N]>`, replacing `<&[T; N]>::try_from(slice).ok()`. They require `slice.len() == N` exactly—keep `first_chunk` (1.77) or `as_chunks` (1.88) when trailing elements are allowed.",
    )
    .example(include_str!("../../examples/src/slice_as_array.rs")),
    rule(
        "rwlock_downgrade",
        92,
        &[Concurrency],
        Conditional,
        "Atomically downgrade a write lock to a read lock with RwLockWriteGuard::downgrade.",
        "`RwLockWriteGuard::downgrade` converts exclusive access to shared access without releasing the lock in between, preventing another writer from interleaving as happens with `drop` plus `read`. Keep critical sections short, never hold across `.await`, and handle poisoning consistently.",
    )
    .example(include_str!("../../examples/src/rwlock_downgrade.rs")),
    rule(
        "new_zeroed_alloc",
        92,
        &[Unsafe, Performance],
        Conditional,
        "Allocate zeroed heap memory directly with Box/Rc/Arc::new_zeroed.",
        "`Box::new_zeroed`, `Box::new_zeroed_slice`, and `Rc`/`Arc` equivalents allocate zero-initialized `MaybeUninit` storage directly on the heap, avoiding stack overflows on large arrays. Call `assume_init` only when all-zero bytes are a valid bit pattern for `T` (never for references, `NonNull`, `NonZero`, or enums without a zero discriminant).",
    )
    .example(include_str!("../../examples/src/new_zeroed_alloc.rs")),
    rule(
        "strict_integer_ops",
        91,
        &[Arithmetic],
        Conditional,
        "Use strict_* operations when overflow must panic in every build profile.",
        "They fit an overflow that is a programming error. Use `checked_*`, `wrapping_*`, or `saturating_*` when that is the contract, and never turn invalid external input into a panic.",
    )
    .example(include_str!("../../examples/src/strict_integer_ops.rs")),
    rule(
        "const_generic_inference",
        89,
        &[Style],
        Optional,
        "Write _ for a const generic argument when the value is obvious.",
        "It is allowed in expressions and bodies, not in item signatures. Keep an explicit value that communicates a contract.",
    )
    .example(include_str!("../../examples/src/const_generic_inference.rs")),
    rule(
        "file_lock",
        89,
        &[Concurrency, Platform],
        Conditional,
        "Use File::lock/try_lock for cross-process file locking instead of raw OS FFI.",
        "`File::{lock, lock_shared, try_lock, try_lock_shared, unlock}` provide portable whole-file locking. Semantics vary by OS (advisory on Unix, mandatory on Windows, unsupported on some targets) and release on close. Keep blocking `lock` off async executors, unlock on early exit/unwind if the handle outlives the scope, and use `Mutex`/`RwLock` within one process.",
    )
    .example(include_str!("../../examples/src/file_lock.rs")),
    rule(
        "let_chains",
        88,
        &[ControlFlow],
        Standard,
        "Flatten related pattern and boolean conditions with let chains.",
        "`if` and `while` can combine `let` patterns with boolean expressions when readability improves. Requires Edition 2024 because drop order depends on its `if let` temporary scopes.",
    )
    .edition(2024)
    .example(include_str!("../../examples/src/let_chains.rs")),
    rule(
        "slice_as_chunks",
        88,
        &[Collections, Arithmetic, Performance],
        Standard,
        "Split slices into fixed-size arrays plus remainder via as_chunks/as_rchunks.",
        "`as_chunks`/`as_chunks_mut`/`as_rchunks`/`as_rchunks_mut::<N>()` yield `&[[T; N]]` plus the remainder without `try_into`. Keep `chunks`/`chunks_exact` for runtime sizes or slice contracts; `N == 0` panics, and handle the remainder explicitly.",
    )
    .example(include_str!("../../examples/src/slice_as_chunks.rs")),
    rule(
        "precise_captures_in_traits",
        87,
        &[Api, Async],
        Conditional,
        "Bound impl Trait captures with use<..> in trait and trait-impl methods too.",
        "Every Edition captures all in-scope lifetimes there by default; use `use<..>` to drop unneeded lifetime bounds. List `Self` in the trait definition and every in-scope type/const parameter in both places.",
    )
    .example(include_str!("../../examples/src/precise_captures_in_traits.rs")),
    rule(
        "io_pipe",
        87,
        &[Platform, Concurrency, Tests],
        Conditional,
        "Use std::io::pipe for anonymous OS pipes instead of raw FFI or extra crates.",
        "Returns a portable `(PipeReader, PipeWriter)` convertible to `process::Stdio` for child I/O or merged stdout/stderr. Keep channels/buffers when no OS descriptor is needed, and drain concurrently to avoid full-buffer deadlocks.",
    )
    .example(include_str!("../../examples/src/io_pipe.rs")),
    rule(
        "trait_upcasting",
        86,
        &[Api],
        Standard,
        "Coerce dyn Subtrait to dyn Supertrait directly.",
        "Drop an adapter method that only performs this conversion; keep one that is public surface or does more. Upcasting is not downcasting, and auto-trait requirements stay explicit.",
    )
    .example(include_str!("../../examples/src/trait_upcasting.rs")),
    rule(
        "get_disjoint_mut",
        86,
        &[Collections, Unsafe],
        Standard,
        "Borrow several indices or keys mutably with get_disjoint_mut.",
        "Slices and `HashMap` check overlap at run time, which replaces hand-written unsafe access. Keep `split_at_mut` when partitioning expresses the invariant better, and use the unchecked variants only with a safety proof.",
    )
    .example(include_str!("../../examples/src/get_disjoint_mut.rs")),
    rule(
        "async_closures",
        85,
        &[Async],
        Standard,
        "Use an async closure when its future borrows from captured values.",
        "An `async ||` closure can lend captures to its future, unlike a closure that returns an async block. Leave a clear `|| async { .. }` alone when its ownership already works.",
    )
    .edition(2018)
    .example(include_str!("../../examples/src/async_closures.rs")),
    rule(
        "waker_noop",
        85,
        &[Async, Unsafe, Tests],
        Conditional,
        "Use Waker::noop() for manual polls that need no wake notification.",
        "`Context::from_waker(Waker::noop())` replaces a hand-built no-op `RawWaker` without unsafe code. It discards every wake. Use it only when progress and the test's assertions are independent of notifications. Keep a real waker for wake-driven executors and tests of wake behavior; do not replace waiting with a busy loop.",
    )
    .example(include_str!("../../examples/src/waker_noop.rs")),
    rule(
        "cargo_msrv_resolver",
        84,
        &[Cargo],
        Conditional,
        "Prefer MSRV-compatible dependency versions during resolution.",
        "Set `[resolver] incompatible-rust-versions = \"fallback\"` in `.cargo/config.toml` (older Cargo ignores it). `resolver = \"3\"` in root `Cargo.toml` (Edition 2024 default) has the same effect but requires Cargo/MSRV 1.84. Both are preferences, not guarantees: `Cargo.lock` stays, newer deps still resolve if no older version fits, deps without `rust-version` are unconstrained, and workspaces use their lowest MSRV. Keep MSRV builds; `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=allow` bypasses once.",
    )
    .toolchain()
    .example(include_str!("../../examples/cargo/cargo_msrv_resolver.toml")),
    rule(
        "strict_provenance",
        84,
        &[Unsafe, Ffi],
        Conditional,
        "Use strict provenance pointer methods instead of pointer-integer as casts.",
        "Use `addr`/`with_addr`/`map_addr` on raw pointers to inspect or mask addresses while preserving provenance, and `ptr::without_provenance` for non-dereferenced sentinels. Keep `add`/`byte_add`/`offset` within one allocation, reserve `expose_provenance`/`with_exposed_provenance` for integer FFI boundaries, and never dereference `without_provenance`.",
    )
    .example(include_str!("../../examples/src/strict_provenance.rs")),
    rule(
        "macro_expr_2021",
        83,
        &[Macros],
        Conditional,
        "Use $x:expr_2021 in macro_rules! when Edition 2024 expr matching breaks arms.",
        "In Edition 2024, `$x:expr` also matches `const { .. }` and `_`, risking ambiguity with `const`/`_` arms. `$x:expr_2021` keeps Edition 2021 matching across all Editions; use plain `$x:expr` in new macros meant to accept `const` blocks and `_`.",
    )
    .example(include_str!("../../examples/src/macro_expr_2021.rs")),
    rule(
        "precise_impl_trait_captures",
        82,
        &[Api, Async],
        Conditional,
        "Bound impl Trait captures with use<..> in a free function or inherent method.",
        "Use it when overcapturing a lifetime or compatibility requires a precise set, and list every type and const parameter in scope; only lifetimes can be left out. Edition 2024 captures every in-scope parameter by default.",
    )
    .example(include_str!("../../examples/src/precise_impl_trait_captures.rs")),
    rule(
        "raw_borrow_operators",
        82,
        &[Unsafe, Ffi],
        Standard,
        "Form pointers with &raw const or &raw mut when no reference may exist.",
        "They replace `addr_of!` and reference-then-cast for a place that may be unaligned, dangling, or otherwise invalid as a reference. Later access must still satisfy provenance, alignment, initialization, aliasing, and lifetime rules.",
    )
    .example(include_str!("../../examples/src/raw_borrow_operators.rs")),
    rule(
        "nested_offset_of",
        82,
        &[Ffi, Unsafe],
        Optional,
        "Pass a nested field path such as inner.x to offset_of!.",
        "`offset_of!(Outer, inner.x)` replaces the sum of one `offset_of!` per level. A path into an enum variant is still unstable.",
    )
    .example(include_str!("../../examples/src/nested_offset_of.rs")),
    rule(
        "unsafe_extern_blocks",
        82,
        &[Ffi, Unsafe],
        Standard,
        "Declare foreign items in unsafe extern blocks and check each signature.",
        "Mark a declaration `safe` only when every legal Rust call is sound. Edition 2024 requires the block marker, but automatic migration cannot validate a signature against the foreign ABI.",
    )
    .example(include_str!("../../examples/src/unsafe_extern_blocks.rs")),
    rule(
        "unsafe_attributes",
        82,
        &[Ffi, Unsafe],
        Standard,
        "Write #[unsafe(..)] for no_mangle, export_name, and link_section.",
        "Record the uniqueness, layout, or placement invariant. Edition 2024 requires the syntax; it does not make a conflicting symbol or an invalid section sound.",
    )
    .example(include_str!("../../examples/src/unsafe_attributes.rs")),
    rule(
        "lint_expect",
        81,
        &[Lints],
        Conditional,
        "Use #[expect(lint, reason = \"..\")] for a diagnostic that fires today.",
        "The compiler then reports a stale override. Keep `#[allow(.., reason = \"..\")]` where generated code, macros, or other targets make the diagnostic uncertain.",
    )
    .example(include_str!("../../examples/src/lint_expect.rs")),
    rule(
        "core_error",
        81,
        &[Errors],
        Conditional,
        "Implement core::error::Error for error types in no_std crates.",
        "`std::error::Error` re-exports it, so one impl works with and without `std` (no `std` feature needed for new crates; below 1.81 keep it gated). Keep an existing public `std` feature so callers enabling it still build. `std` crates gain nothing from the `core` path.",
    )
    .example(include_str!("../../examples/src/core_error.rs")),
    rule(
        "fs_exists",
        81,
        &[Platform, Errors],
        Standard,
        "Use std::fs::exists instead of Path::exists so I/O and permission errors stay visible.",
        "`std::fs::exists` returns `io::Result<bool>`, whereas `Path::exists` collapses permission and I/O errors into `false`. Both follow symlinks and treat broken symlinks as absent (use `fs::symlink_metadata` to inspect the link itself). Existence checks remain subject to TOCTOU races—open or create the file directly (`File::open`, `File::create_new`) when acting on it next.",
    )
    .example(include_str!("../../examples/src/fs_exists.rs")),
    rule(
        "std_lazy_cell_lock",
        80,
        &[Concurrency],
        Standard,
        "Use LazyLock or LazyCell for new lazy initialization.",
        "`LazyLock` is thread-safe and `LazyCell` is not. Keep an established crate whose extra behavior callers rely on.",
    )
    .example(include_str!("../../examples/src/std_lazy_cell_lock.rs")),
    rule(
        "exclusive_range_patterns",
        80,
        &[ControlFlow, Arithmetic],
        Standard,
        "Use exclusive range patterns (start..end) for half-open match arms.",
        "Avoids off-by-one `end - 1` bounds, especially with named constants. Keep `..=` for inclusive upper bounds (including `T::MAX`), and do not churn clear existing arms.",
    )
    .example(include_str!("../../examples/src/exclusive_range_patterns.rs")),
    rule(
        "split_at_checked",
        80,
        &[Collections, Panics],
        Standard,
        "Use split_at_checked on slices and str when the split index is not proven valid.",
        "`split_at_checked` and `split_at_mut_checked` return `Option` instead of panicking on out-of-bounds indices or non-UTF-8 char boundaries in `str`. Keep `split_at` only when the index is already guaranteed valid by construction.",
    )
    .example(include_str!("../../examples/src/split_at_checked.rs")),
    rule(
        "inline_const",
        79,
        &[Types, Performance, Arithmetic],
        Conditional,
        "Use inline const { .. } for generic const asserts and non-Copy array init.",
        "`const { assert!(..) }` checks generic type/const invariants at compile time (evaluated on monomorphization), and `[const { None }; N]` initializes non-`Copy` arrays without `unsafe` or runtime loops. Keep named `const` items when shared and runtime checks for external inputs.",
    )
    .example(include_str!("../../examples/src/inline_const.rs")),
    rule(
        "associated_type_bounds",
        79,
        &[Api, Types],
        Optional,
        "Write associated type bounds inline (Iterator<Item: Display>) when clearer.",
        "Avoids extra `where` clauses or helper type params, especially in return-position `impl Trait`. Keep `where` clauses for long, shared, or higher-ranked bounds; avoid style-only churn.",
    )
    .example(include_str!("../../examples/src/associated_type_bounds.rs")),
    rule(
        "path_absolute",
        79,
        &[Platform],
        Conditional,
        "Make a path absolute without touching symlinks or requiring existence via path::absolute.",
        "`std::path::absolute` resolves relative paths against the current directory and cleans `.` without requiring the target to exist or emitting Windows `\\\\?\\` verbatim prefixes like `fs::canonicalize`. It does not resolve symlinks (and keeps `..` on Unix while `GetFullPathNameW` collapses lexical `..` on Windows)—never rely on it alone as a path-traversal sandbox boundary.",
    )
    .example(include_str!("../../examples/src/path_absolute.rs")),
    rule(
        "diagnostic_on_unimplemented",
        78,
        &[Api, Docs],
        Conditional,
        "Add #[diagnostic::on_unimplemented(..)] to traits with misleading default errors.",
        "Customize `message`, `label`, and `note` (`{Self}` and generic placeholders) on blanket, handler, or conversion traits. Leave traits with clear default errors alone; it is a compiler hint and invalid keys only warn.",
    )
    .example(include_str!("../../examples/src/diagnostic_on_unimplemented.rs")),
    rule(
        "c_string_literals",
        77,
        &[Ffi],
        Standard,
        "Write c\"..\" for a static CStr.",
        "The compiler checks for interior nul bytes, so no byte-string conversion is needed.",
    )
    .edition(2021)
    .example(include_str!("../../examples/src/c_string_literals.rs")),
    rule(
        "std_offset_of",
        77,
        &[Ffi, Unsafe],
        Standard,
        "Use std::mem::offset_of! when a field offset is really needed.",
        "It replaces unsafe pointer tricks. Name a direct field; `nested_offset_of` covers a path into a nested one. It does not create a stable layout; keep the `repr` and FFI invariants.",
    )
    .example(include_str!("../../examples/src/std_offset_of.rs")),
    rule(
        "file_create_new",
        77,
        &[Platform, Errors],
        Standard,
        "Create a file exclusively with File::create_new to prevent overwrite races.",
        "`File::create_new` atomically creates a new file (`O_CREAT | O_EXCL`) and fails with `ErrorKind::AlreadyExists` if the path exists, avoiding `exists()` plus `File::create()` TOCTOU races and accidental truncation. Keep `File::create` only when truncating an existing file is the intended contract.",
    )
    .example(include_str!("../../examples/src/file_create_new.rs")),
    rule(
        "async_fn_in_trait",
        75,
        &[Api, Async],
        Conditional,
        "Use async fn in traits when callers need no bound that it cannot express.",
        "The returned future's `Send` and other auto traits are not visible to callers of a public trait. Keep an explicit future or an established helper where a bound, compatibility, or dyn-compatibility contract needs it.",
    )
    .edition(2018)
    .example(include_str!("../../examples/src/async_fn_in_trait.rs")),
    rule(
        "cargo_lints_table",
        74,
        &[Cargo, Lints],
        Conditional,
        "Keep shared lint policy in Cargo lint tables.",
        "Prefer `[lints]` or inherited `[workspace.lints]` to broad `RUSTFLAGS` and scattered crate attributes, and keep inheritance explicit.",
    )
    .example(include_str!("../../examples/cargo/cargo_lints_table.toml")),
    rule(
        "extern_c_unwind",
        71,
        &[Ffi, Panics],
        Conditional,
        "Use extern \"C-unwind\" only when unwinding across FFI is an explicit ABI contract.",
        "Use `extern \"C-unwind\"` (or `\"system-unwind\"`) for foreign callbacks or C++ interop where unwinding across frames is defined and handled. Otherwise keep `extern \"C\"` and catch unwinding panics before foreign frames (`extern \"C\"` aborts on uncaught unwinds from Rust 1.81 and is undefined behavior earlier).",
    )
    .example(include_str!("../../examples/src/extern_c_unwind.rs")),
    rule(
        "std_once_cell_lock",
        70,
        &[Concurrency],
        Standard,
        "Use OnceLock or OnceCell for new one-time initialization.",
        "`OnceLock` is thread-safe and `OnceCell` is not. Keep an established crate whose extra API callers rely on.",
    )
    .example(include_str!("../../examples/src/std_once_cell_lock.rs")),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::fs;
    use std::path::Path;

    fn target(minor: u64, edition: u16) -> Target {
        Target {
            rust_version: Some(RustVersion::new(1, minor, 0)),
            edition: Some(edition),
            ..Target::default()
        }
    }

    fn by_id(id: &str) -> &'static Rule {
        find(&[id.to_owned()]).expect("known rule ID")[0]
    }

    #[test]
    fn edition_gates_match_compiler_probes() {
        let gated = [
            ("async_closures", 2018),
            ("async_fn_in_trait", 2018),
            ("c_string_literals", 2021),
            ("let_chains", 2024),
        ];
        for (id, edition) in gated {
            assert!(by_id(id).is_available(&target(101, edition)), "{id}");
            assert!(!by_id(id).is_available(&target(101, edition - 3)), "{id}");
            let unknown = Target {
                edition: None,
                ..target(101, edition)
            };
            assert!(!by_id(id).is_available(&unknown), "{id}");
        }
        for rule in RULES {
            if !gated.iter().any(|(id, _)| *id == rule.id) {
                assert!(rule.is_available(&target(101, 2015)), "{}", rule.id);
            }
        }
    }

    #[test]
    fn msrv_gates_source_rules_and_toolchain_gates_cargo_configuration() {
        let old_msrv = Target {
            toolchain: Some("1.101.0".to_owned()),
            ..target(81, 2021)
        };
        assert!(by_id("cargo_build_warnings").is_available(&old_msrv));
        assert!(!by_id("cargo_trim_paths").is_available(&old_msrv));
        assert!(!by_id("sync_view").is_available(&old_msrv));

        for channel in ["stable", "beta", "nightly"] {
            let floating = Target {
                toolchain: Some(channel.to_owned()),
                ..target(81, 2021)
            };
            assert!(
                !by_id("cargo_build_warnings").is_available(&floating),
                "{channel}"
            );
        }
        assert!(by_id("cargo_build_warnings").is_available(&target(97, 2021)));
    }

    #[test]
    fn a_new_toolchain_does_not_unlock_unused_dependencies_below_their_msrv_floor() {
        let rule = by_id("cargo_unused_dependencies");
        for (msrv, available) in [
            (Some(74), false),
            (Some(78), false),
            (Some(79), true),
            (None, true),
        ] {
            let pinned = Target {
                rust_version: msrv.map(|minor| RustVersion::new(1, minor, 0)),
                toolchain: Some("1.101.0".to_owned()),
                ..target(101, 2021)
            };
            assert_eq!(rule.is_available(&pinned), available, "{msrv:?}");
        }
        assert_eq!(rule.requirement().to_string(), "toolchain 1.100, MSRV 1.79");
    }

    #[test]
    fn every_rule_starts_at_its_release_and_needs_a_known_version() {
        for rule in RULES {
            let minor = rule.since.minor();
            assert!(rule.is_available(&target(minor, 2024)), "{}", rule.id);
            assert!(!rule.is_available(&target(minor - 1, 2024)), "{}", rule.id);
            let unknown = Target {
                rust_version: None,
                ..target(minor, 2024)
            };
            assert!(!rule.is_available(&unknown), "{}", rule.id);
        }
    }

    #[test]
    fn registry_is_complete_sorted_and_within_the_audited_range() {
        assert!(RULES.is_sorted_by(|left, right| left.since >= right.since));
        let mut ids = HashSet::new();
        for rule in RULES {
            assert!(ids.insert(rule.id), "duplicate ID: {}", rule.id);
            assert_ne!(rule.topic_mask, 0, "{}", rule.id);
            assert!(!rule.summary.is_empty(), "{}", rule.id);
            assert!(!rule.guidance.is_empty(), "{}", rule.id);
            assert!(
                (COVERAGE_FLOOR..=AUDITED_THROUGH).contains(&rule.since),
                "{}",
                rule.id
            );
        }
    }

    #[test]
    fn every_source_rule_has_a_probe_for_its_release_and_edition() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("probes");
        let source_rules: Vec<&Rule> = RULES
            .iter()
            .filter(|rule| !rule.id.starts_with("cargo_"))
            .collect();
        for rule in &source_rules {
            let path = directory.join(rule.id).with_extension("rs");
            let probe = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            let header = format!("// since {}, edition {}", rule.since, rule.edition);
            assert_eq!(probe.lines().next(), Some(header.as_str()), "{}", rule.id);
        }
        let probes = fs::read_dir(&directory).expect("probe directory").count();
        assert_eq!(probes, source_rules.len(), "a probe has no rule");
    }

    #[test]
    fn every_cargo_rule_has_a_check_for_its_release_and_msrv_floor() {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../check-rule-versions.sh");
        let script = fs::read_to_string(script).expect("check-rule-versions.sh");
        let checks: HashSet<(&str, &str)> = script
            .lines()
            .filter(|line| line.starts_with("cargo_"))
            .filter_map(|line| line.split_once(' '))
            .filter_map(|(id, rest)| Some((id, rest.split_once(' ')?.0)))
            .collect();
        let expected: Vec<(&str, String)> = RULES
            .iter()
            .filter(|rule| rule.id.starts_with("cargo_"))
            .flat_map(|rule| {
                std::iter::once(rule.since)
                    .chain(rule.msrv_floor)
                    .map(|version| (rule.id, version.minor().to_string()))
            })
            .collect();
        for (id, minor) in &expected {
            assert!(checks.contains(&(*id, minor.as_str())), "{id} 1.{minor}");
        }
        assert_eq!(
            checks.len(),
            expected.len(),
            "a check has no rule: {checks:?}"
        );
    }

    #[test]
    fn every_topic_has_content_and_every_heading_names_topics() {
        let joined: Vec<&str> = TOPICS.iter().map(|(name, _)| *name).collect();
        assert_eq!(TOPIC_NAMES, joined.join(", "));
        for section in CONVENTIONS.split("\n## ").skip(1) {
            let (heading, body) = section.split_once('\n').unwrap_or((section, ""));
            let names: Vec<Result<Topic, String>> = heading.split(", ").map(Topic::parse).collect();
            assert!(names.iter().all(Result::is_ok), "{names:?}");
            assert!(
                body.trim().lines().all(|line| line.starts_with("- ")),
                "{names:?}"
            );
        }
        for (name, topic) in TOPICS {
            assert_eq!(Topic::parse(name), Ok(*topic), "{name}");
            let mut topics = TopicSet::default();
            topics.insert(*topic);
            assert!(
                conventions(topics).next().is_some(),
                "{name} has no conventions"
            );
        }
    }

    #[test]
    fn every_example_file_is_embedded_by_a_rule() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples");
        let mut files = HashSet::new();
        for entry in fs::read_dir(base.join("src")).expect("examples src directory") {
            let path = entry.expect("example entry").path();
            let stem = path
                .file_stem()
                .expect("file stem")
                .to_string_lossy()
                .into_owned();
            if stem != "lib" {
                assert!(files.insert(stem.clone()), "duplicate example: {stem}");
            }
        }
        for entry in fs::read_dir(base.join("cargo")).expect("examples cargo directory") {
            let path = entry.expect("cargo example entry").path();
            let contents = fs::read_to_string(&path).expect("read cargo example");
            contents
                .parse::<toml::Table>()
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            let stem = path
                .file_stem()
                .expect("file stem")
                .to_string_lossy()
                .into_owned();
            assert!(files.insert(stem.clone()), "duplicate example: {stem}");
        }
        let embedded: HashSet<&str> = RULES
            .iter()
            .filter(|rule| rule.example.is_some())
            .map(|rule| rule.id)
            .collect();
        for stem in &files {
            assert!(
                embedded.contains(stem.as_str()),
                "example {stem} is not embedded by any rule"
            );
        }
        assert_eq!(
            embedded.len(),
            files.len(),
            "rule examples and files diverged"
        );
    }

    #[test]
    fn json_reports_absent_and_present_examples() {
        let without = rule("sample", 70, &[Api], Standard, "summary", "guidance");
        assert_eq!(without.summary_json()["has_example"], false);
        assert!(without.detail_json()["example"].is_null());

        let with = without.example("pub fn demo() {}\n");
        assert_eq!(with.summary_json()["has_example"], true);
        assert_eq!(with.detail_json()["example"], "pub fn demo() {}\n");
    }
}
