use serde_json::{Value, json};

use crate::target::{RustVersion, Target};
use Recommendation::*;
use Topic::*;

pub const COVERAGE_FLOOR: RustVersion = RustVersion::new(1, 70, 0);
pub const AUDITED_THROUGH: RustVersion = RustVersion::new(1, 101, 0);
pub const AUDIT_DATE: &str = "2026-12-25";

const CONVENTIONS: &str = include_str!("../../../references/conventions.md");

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
    pub fn parse(value: &str) -> Result<Self, String> {
        TOPICS
            .iter()
            .find(|(name, _)| *name == value)
            .map(|(_, topic)| *topic)
            .ok_or_else(|| {
                format!(
                    "unknown topic `{value}`; expected one of: {}",
                    topic_names()
                )
            })
    }
}

pub fn topic_names() -> String {
    let names: Vec<&str> = TOPICS.iter().map(|(name, _)| *name).collect();
    names.join(", ")
}

/// Splits `conventions.md` into `(heading_topics, body)` pairs.
fn convention_sections() -> impl Iterator<Item = (Vec<Result<Topic, String>>, &'static str)> {
    CONVENTIONS.split("\n## ").skip(1).map(|section| {
        let (heading, body) = section.split_once('\n').unwrap_or((section, ""));
        (heading.split(", ").map(Topic::parse).collect(), body.trim())
    })
}

pub fn conventions(topics: &[Topic]) -> impl Iterator<Item = &'static str> + use<'_> {
    convention_sections()
        .filter(|(names, _)| names.iter().flatten().any(|topic| topics.contains(topic)))
        .map(|(_, body)| body)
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
    topics: &'static [Topic],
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
        91 => "2025/10/30",
        89 => "2025/08/07",
        88 => "2025/06/26",
        87 => "2025/05/15",
        86 => "2025/04/03",
        85 => "2025/02/20",
        84 => "2025/01/09",
        82 => "2024/10/17",
        81 => "2024/09/05",
        80 => "2024/07/25",
        77 => "2024/03/21",
        75 => "2023/12/28",
        74 => "2023/11/16",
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
        topics,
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

    pub fn matches(&self, topics: &[Topic]) -> bool {
        self.topics.iter().any(|topic| topics.contains(topic))
    }

    pub fn requirement(&self) -> String {
        let mut requirement = match self.gate {
            Gate::Msrv => self.since.to_string(),
            Gate::Toolchain => format!("toolchain {}", self.since),
        };
        if let Some(floor) = self.msrv_floor {
            requirement.push_str(&format!(", MSRV {floor}"));
        }
        if self.edition != 2015 {
            requirement.push_str(&format!(", Edition {}", self.edition));
        }
        requirement
    }

    pub fn announcement(&self) -> String {
        let minor = self.since.minor();
        format!(
            "https://blog.rust-lang.org/{}/Rust-1.{minor}.0/",
            self.announced
        )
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
            .filter(|(_, topic)| self.topics.contains(topic))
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
            "summary": self.summary,
        })
    }

    pub fn detail_json(&self) -> Value {
        let mut rule = self.summary_json();
        rule["guidance"] = json!(self.guidance);
        rule["example"] = json!(self.example);
        rule["source"] = json!(self.announcement());
        rule
    }
}

pub fn find(ids: &[String]) -> Result<Vec<&'static Rule>, String> {
    if ids.is_empty() {
        return Err("explain requires at least one rule ID".to_owned());
    }
    ids.iter()
        .map(|id| {
            RULES
                .iter()
                .find(|rule| rule.id == id.as_str())
                .ok_or_else(|| format!("unknown guideline ID `{id}`"))
        })
        .collect()
}

pub const RULES: &[Rule] = &[
    rule(
        "sync_view",
        101,
        &[Api, Concurrency],
        Conditional,
        "Make a type Sync with SyncView when its non-Sync field is only used through &mut.",
        "`std::sync::SyncView<T>` is always `Sync`, because without `T: Sync` it only gives access through `&mut` (`as_mut`, `as_pin_mut`) or `into_inner`. Use it for a field such as an `mpsc::Receiver` or a boxed `Send` future in a type that must be `Sync`, instead of a `Mutex` that exists only for the bound or an `unsafe impl Sync`. Keep the `Mutex` when a `&self` method needs the value. It does not add `Send`.",
    )
    .example(include_str!("../../examples/src/sync_view.rs")),
    rule(
        "slice_split_once",
        101,
        &[Style, Collections],
        Standard,
        "Split a slice around its first or last matching element with split_once or rsplit_once.",
        "Both return the parts before and after one matching element, without that element, or `None`. They replace `iter().position(..)` followed by manual `[..index]` and `[index + 1..]` slicing. The predicate matches a single element: keep a subslice search for a delimiter such as `b\"\\r\\n\"`, `split` or `splitn` for more than two parts, and `position` when the index itself is needed.",
    )
    .example(include_str!("../../examples/src/slice_split_once.rs")),
    rule(
        "cargo_trim_paths",
        101,
        &[Cargo],
        Conditional,
        "Keep local absolute paths out of distributed artifacts with the profile setting trim-paths = \"object\".",
        "The default stays `\"none\"`. `\"object\"` remaps paths in executables and libraries; `\"all\"` also remaps diagnostics and JSON messages, which can break editors and tools. Cargo before 1.101 rejects a manifest that sets the key. With debuginfo, do not distribute the `*.trim-paths.json` file beside the artifact: it keeps the original paths. Linkers, build-script output, and external tools can still embed paths, so inspect the artifact before replacing a `--remap-path-prefix` setup.",
    ),
    rule(
        "optimize_attribute",
        101,
        &[Performance],
        Conditional,
        "Override the optimization level of one measured function with #[optimize(size | speed | none)].",
        "Annotate only when a size measurement or a profile shows the need; it has no effect at `opt-level=0`. Use `none` only while debugging; it conflicts with `#[inline]`, and overflow checks still follow the crate. It is a hint: never rely on it for correctness, constant-time code, or clearing secrets.",
    ),
    rule(
        "drop_guard",
        100,
        &[ControlFlow, Concurrency],
        Standard,
        "Use core::mem::DropGuard instead of a private type that only runs cleanup at scope exit.",
        "The closure runs on every exit path, including `?` and unwinding, and the guard derefs to its value. Keep `impl Drop` on a type that owns a resource, has methods or trait impls, or must be named where a closure type cannot be. `DropGuard<T, fn(T)>` names a non-capturing closure, unless its `Deref` would expose a more private type. Bind the guard to a named variable: `let _ = ..` drops it at once and is a compile error by default from Rust 1.101. Preserve drop order relative to other guards and locks, and keep a guard held across `.await` `Send`. On success, `DropGuard::dismiss` returns the value without cleanup; use it instead of a disarm flag or `mem::forget`.",
    )
    .example(include_str!("../../examples/src/drop_guard.rs")),
    rule(
        "never_type",
        100,
        &[Api, ControlFlow],
        Optional,
        "Write ! where a value or error is impossible.",
        "`!` is allowed in every type position and `Infallible` is an alias of it, so existing signatures keep their contract. Write `Result<T, !>` or `-> !` in new code, and unwrap an infallible result with `let Ok(value) = result;`. Replacing existing `Infallible` changes only the spelling.",
    )
    .example(include_str!("../../examples/src/never_type.rs")),
    rule(
        "trim_prefix_suffix",
        100,
        &[Style, Collections],
        Standard,
        "Use trim_prefix or trim_suffix when the remainder is needed whether or not the affix was present.",
        "On `str` and slices they remove one matching affix if present and otherwise return the input, replacing `strip_prefix(affix).unwrap_or(value)`. `Path` has only `trim_prefix`. Keep `strip_*` when the affix's presence matters, and `trim_start_matches` or `trim_end_matches` for repeated removal.",
    ),
    rule(
        "cargo_unused_dependencies",
        100,
        &[Cargo, Lints],
        Conditional,
        "Treat Cargo's unused-dependency lints as candidates until every target using the table is built.",
        "Cargo reports them only when the package's `rust-version` is unset or at least 1.79. `[lints.cargo]` sets their levels, but it is a manifest key, so every supported Cargo reads it: 1.74 to 1.78 reject the whole manifest, and 1.79 to 1.99 warn about an unused key. Add it only when the declared MSRV is 1.79 or newer, and expect that warning below 1.100. A `--bin` or `-p` build can skip `[dependencies]`, and `[dev-dependencies]` are never checked. A dependency kept only to enable a transitive feature or pin a version is a known false positive.",
    )
    .toolchain()
    .msrv_floor(79),
    rule(
        "cargo_min_publish_age",
        100,
        &[Cargo],
        Conditional,
        "Configure dependency cooldowns only as a reviewed supply-chain policy.",
        "`[registry] global-min-publish-age` in `.cargo/config.toml` makes resolution skip versions published more recently than the window. Versions already in `Cargo.lock` stay, index entries without a publish time are never held back, and `cargo install` ignores it. `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` bypasses it for one update. Keep reviewing updates; a cooldown is not a complete defense.",
    )
    .toolchain(),
    rule(
        "raw_pointer_layout",
        99,
        &[Ffi, Unsafe],
        Conditional,
        "Query layout from a raw pointer where an existing unsafe boundary cannot form a reference.",
        "Use `Layout::for_value_raw`, `size_of_val_raw`, or `align_of_val_raw` only there, and the safe reference-based APIs otherwise. Prove the metadata and size requirements of the chosen API. Knowing the layout does not make the pointer valid or dereferenceable.",
    ),
    rule(
        "owned_lossy_utf8",
        99,
        &[Performance],
        Conditional,
        "Convert owned bytes lossily only when replacing invalid UTF-8 is already the contract.",
        "Use `String::from_utf8_lossy_owned` for an owned `Vec<u8>` or `FromUtf8Error::into_utf8_lossy` for an owned error. Keep strict decoding for protocol, path, identifier, and signature bytes, and borrowed `from_utf8_lossy` when a `Cow<str>` is enough. Allocation reuse is not guaranteed; measure before claiming a gain.",
    ),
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
    ),
    rule(
        "cargo_build_warnings",
        97,
        &[Cargo, Lints],
        Conditional,
        "Deny warnings in CI with build.warnings instead of RUSTFLAGS.",
        "`build.warnings` in Cargo configuration or `CARGO_BUILD_WARNINGS=deny` does not invalidate the build cache, unlike `RUSTFLAGS=-Dwarnings`. Use it where CI or workspace policy already treats warnings as failures.",
    )
    .toolchain(),
    rule(
        "assert_matches",
        96,
        &[Tests],
        Standard,
        "Use assert_matches! when a failure should show the value that did not match.",
        "Prefer `assert_matches!` or `debug_assert_matches!` to `assert!(matches!(..))` when the value implements `Debug`. Import the macro explicitly from `core` or `std`, and avoid a clash with a third-party macro of the same name.",
    ),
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
    ),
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
        "slice_array_windows",
        94,
        &[Collections],
        Standard,
        "Use array_windows for overlapping windows of a constant size.",
        "It gives `&[T; N]`, so destructuring and indexing need no bounds reasoning. Keep `windows` for a dynamic size or a slice contract.",
    ),
    rule(
        "cfg_attributes_in_asm",
        93,
        &[Ffi, Platform, Unsafe],
        Conditional,
        "Put #[cfg] on individual asm! lines instead of duplicating the block.",
        "It works in `asm!`, `global_asm!`, and `naked_asm!`. Check the register, layout, and safety invariant for every resulting configuration.",
    ),
    rule(
        "strict_integer_ops",
        91,
        &[Arithmetic],
        Conditional,
        "Use strict_* operations when overflow must panic in every build profile.",
        "They fit an overflow that is a programming error. Use `checked_*`, `wrapping_*`, or `saturating_*` when that is the contract, and never turn invalid external input into a panic.",
    ),
    rule(
        "const_generic_inference",
        89,
        &[Style],
        Optional,
        "Write _ for a const generic argument when the value is obvious.",
        "It is allowed in expressions and bodies, not in item signatures. Keep an explicit value that communicates a contract.",
    ),
    rule(
        "let_chains",
        88,
        &[ControlFlow],
        Standard,
        "Flatten related pattern and boolean conditions with let chains.",
        "`if` and `while` can combine `let` patterns with boolean expressions. Use them when the condition stays readable. They need Edition 2024 because drop order depends on its `if let` temporary scopes.",
    )
    .edition(2024),
    rule(
        "precise_captures_in_traits",
        87,
        &[Api, Async],
        Conditional,
        "Bound impl Trait captures with use<..> in a trait or trait impl method too.",
        "Every Edition captures all in-scope lifetimes there by default, so use it when callers must not be tied to one of them. List `Self` in the trait definition, and every type and const parameter in scope in both places.",
    )
    .example(include_str!("../../examples/src/precise_captures_in_traits.rs")),
    rule(
        "trait_upcasting",
        86,
        &[Api],
        Standard,
        "Coerce dyn Subtrait to dyn Supertrait directly.",
        "Drop an adapter method that only performs this conversion; keep one that is public surface or does more. Upcasting is not downcasting, and auto-trait requirements stay explicit.",
    ),
    rule(
        "get_disjoint_mut",
        86,
        &[Collections, Unsafe],
        Standard,
        "Borrow several indices or keys mutably with get_disjoint_mut.",
        "Slices and `HashMap` check overlap at run time, which replaces hand-written unsafe access. Keep `split_at_mut` when partitioning expresses the invariant better, and use the unchecked variants only with a safety proof.",
    ),
    rule(
        "async_closures",
        85,
        &[Async],
        Standard,
        "Use an async closure when its future borrows from captured values.",
        "An `async ||` closure can lend captures to its future, unlike a closure that returns an async block. Leave a clear `|| async { .. }` alone when its ownership already works.",
    )
    .edition(2018),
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
        "Let dependency updates prefer versions that support the declared rust-version.",
        "Set `incompatible-rust-versions = \"fallback\"` under `[resolver]` in `.cargo/config.toml` where updates must keep the MSRV building; an older Cargo ignores it. `resolver = \"3\"` in the root `Cargo.toml` has the same effect and is the Edition 2024 default, but Cargo before 1.84 rejects that manifest, so it needs an MSRV of 1.84. Either is a preference, not a guarantee: `Cargo.lock` entries stay, a version that needs a newer Rust is still chosen when nothing else matches, a dependency without `rust-version` is not held back, and a workspace resolves for its lowest MSRV. Keep building on the MSRV. `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=allow` lifts it for one update.",
    )
    .toolchain(),
    rule(
        "precise_impl_trait_captures",
        82,
        &[Api, Async],
        Conditional,
        "Bound impl Trait captures with use<..> in a free function or inherent method.",
        "Use it when overcapturing a lifetime or compatibility requires a precise set, and list every type and const parameter in scope; only lifetimes can be left out. Edition 2024 captures every in-scope parameter by default.",
    ),
    rule(
        "raw_borrow_operators",
        82,
        &[Unsafe],
        Standard,
        "Form pointers with &raw const or &raw mut when no reference may exist.",
        "They replace `addr_of!` and reference-then-cast for a place that may be unaligned, dangling, or otherwise invalid as a reference. Later access must still satisfy provenance, alignment, initialization, aliasing, and lifetime rules.",
    ),
    rule(
        "nested_offset_of",
        82,
        &[Ffi, Unsafe],
        Optional,
        "Pass a nested field path such as inner.x to offset_of!.",
        "`offset_of!(Outer, inner.x)` replaces the sum of one `offset_of!` per level. A path into an enum variant is still unstable.",
    ),
    rule(
        "unsafe_extern_blocks",
        82,
        &[Ffi, Unsafe],
        Standard,
        "Declare foreign items in unsafe extern blocks and check each signature.",
        "Mark a declaration `safe` only when every legal Rust call is sound. Edition 2024 requires the block marker, but automatic migration cannot validate a signature against the foreign ABI.",
    ),
    rule(
        "unsafe_attributes",
        82,
        &[Ffi, Unsafe],
        Standard,
        "Write #[unsafe(..)] for no_mangle, export_name, and link_section.",
        "Record the uniqueness, layout, or placement invariant. Edition 2024 requires the syntax; it does not make a conflicting symbol or an invalid section sound.",
    ),
    rule(
        "lint_expect",
        81,
        &[Lints],
        Conditional,
        "Use #[expect(lint, reason = \"..\")] for a diagnostic that fires today.",
        "The compiler then reports a stale override. Keep `#[allow(.., reason = \"..\")]` where generated code, macros, or other targets make the diagnostic uncertain.",
    ),
    rule(
        "core_error",
        81,
        &[Errors],
        Conditional,
        "Implement core::error::Error for the error types of a no_std crate.",
        "`std::error::Error` is a re-export of this trait, so one impl serves callers with and without `std`, and new code needs no `std` feature for it. Below this MSRV, keep the impl behind that feature. Keep an existing public `std` feature even when nothing is left behind it, because removing it breaks callers that enable it. Crates that use `std` gain nothing from the `core` path.",
    ),
    rule(
        "std_lazy_cell_lock",
        80,
        &[Concurrency],
        Standard,
        "Use LazyLock or LazyCell for new lazy initialization.",
        "`LazyLock` is thread-safe and `LazyCell` is not. Keep an established crate whose extra behavior callers rely on.",
    ),
    rule(
        "c_string_literals",
        77,
        &[Ffi],
        Standard,
        "Write c\"..\" for a static CStr.",
        "The compiler checks for interior nul bytes, so no byte-string conversion is needed.",
    )
    .edition(2021),
    rule(
        "std_offset_of",
        77,
        &[Ffi, Unsafe],
        Standard,
        "Use std::mem::offset_of! when a field offset is really needed.",
        "It replaces unsafe pointer tricks. Name a direct field; `nested_offset_of` covers a path into a nested one. It does not create a stable layout; keep the `repr` and FFI invariants.",
    ),
    rule(
        "async_fn_in_trait",
        75,
        &[Api, Async],
        Conditional,
        "Use async fn in traits when callers need no bound that it cannot express.",
        "The returned future's `Send` and other auto traits are not visible to callers of a public trait. Keep an explicit future or an established helper where a bound, compatibility, or dyn-compatibility contract needs it.",
    )
    .edition(2018),
    rule(
        "cargo_lints_table",
        74,
        &[Cargo, Lints],
        Conditional,
        "Keep shared lint policy in Cargo lint tables.",
        "Prefer `[lints]` or inherited `[workspace.lints]` to broad `RUSTFLAGS` and scattered crate attributes, and keep inheritance explicit.",
    ),
    rule(
        "std_once_cell_lock",
        70,
        &[Concurrency],
        Standard,
        "Use OnceLock or OnceCell for new one-time initialization.",
        "`OnceLock` is thread-safe and `OnceCell` is not. Keep an established crate whose extra API callers rely on.",
    ),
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
        assert_eq!(rule.requirement(), "toolchain 1.100, MSRV 1.79");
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
            assert!(!rule.topics.is_empty(), "{}", rule.id);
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
        for (names, body) in convention_sections() {
            assert!(names.iter().all(Result::is_ok), "{names:?}");
            assert!(body.lines().all(|line| line.starts_with("- ")), "{names:?}");
        }
        for (name, topic) in TOPICS {
            let topics = [*topic];
            assert!(
                RULES.iter().any(|rule| rule.matches(&topics))
                    || conventions(&topics).next().is_some(),
                "{name}"
            );
        }
    }
}
