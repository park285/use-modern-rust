use std::process::Command;

use serde_json::Value;

fn run(arguments: &str) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_modern-rust-guidelines"))
        .args(arguments.split_whitespace())
        .output()
        .expect("run the CLI");
    let text = if output.status.success() {
        output.stdout
    } else {
        output.stderr
    };
    (
        output.status.success(),
        String::from_utf8(text).expect("UTF-8 output"),
    )
}

#[test]
fn list_separates_available_rules_from_unavailable_ones() {
    let (success, output) = run("list --rust-version 1.81 --edition 2018 --topic ffi,control-flow");
    assert!(success, "{output}");
    assert!(output.starts_with("MSRV 1.81, Edition 2018\n"), "{output}");
    let (available, withheld) = output
        .split_once("Do not use here: ")
        .expect("unavailable rules");
    assert!(available.contains("std_offset_of: "), "{output}");
    assert!(!available.contains("c_string_literals"), "{output}");
    assert!(
        withheld.contains("c_string_literals (1.77, Edition 2021)"),
        "{output}"
    );
    assert!(
        withheld.contains("let_chains (1.88, Edition 2024)"),
        "{output}"
    );
}

#[test]
fn list_prints_only_the_requested_conventions_even_without_an_msrv() {
    let (success, output) =
        run("list --rust-version 1.60 --topic errors --topic concurrency,async");
    assert!(success, "{output}");
    assert_eq!(output.matches("catch-all enum").count(), 1, "{output}");
    assert_eq!(
        output.matches("structured task ownership").count(),
        1,
        "{output}"
    );
    assert!(!output.contains("undefined behavior"), "{output}");

    let (success, rules_only) =
        run("list --rust-version 1.85 --edition 2021 --topic errors,async --no-conventions");
    assert!(success, "{rules_only}");
    assert!(rules_only.contains("async_closures: "), "{rules_only}");
    assert!(!rules_only.contains("catch-all enum"), "{rules_only}");

    let (success, json_only) = run(
        "list --rust-version 1.85 --edition 2021 --topic errors,async --no-conventions --format json",
    );
    assert!(success, "{json_only}");
    let parsed: Value = serde_json::from_str(&json_only).expect("JSON");
    assert_eq!(parsed["conventions"], Value::Array(Vec::new()));
}

#[test]
fn list_notes_a_version_or_path_it_cannot_vouch_for() {
    let (_, newer) = run("list --rust-version 1.110 --topic api");
    assert!(newer.contains("audited through Rust 1.101"), "{newer}");
    let (_, patch) = run("list --rust-version 1.101.1 --topic api");
    assert!(!patch.contains("Note:"), "{patch}");
    let (success, missing) = run("list --file-path src/missing.rs --topic api");
    assert!(
        success && missing.contains("does not exist yet"),
        "{missing}"
    );
}

#[test]
fn invalid_input_fails_with_a_reason() {
    for (arguments, reason) in [
        ("", "Usage:"),
        ("lists", "unknown command"),
        ("list --rust-version 1.81", "requires --topic"),
        ("list --topic api", "requires --file-path or --rust-version"),
        (
            "list --rust-version 1.70 --edition 2024 --topic api",
            "requires Rust 1.85",
        ),
        (
            "list --rust-version 1.81 --rust-version 1.82 --topic api",
            "only once",
        ),
        (
            "list --rust-version 1.88 --since 1.80 --since 1.85 --topic api",
            "only once",
        ),
        (
            "list --rust-version 1.88 --since latest --topic api",
            "invalid Rust version",
        ),
        (
            "list --rust-version 1.88 --topic api --explain --explain",
            "only once",
        ),
        (
            "list --rust-version 1.81 --topic api --no-conventions --no-conventions",
            "only once",
        ),
        ("list --rust-version 1.81 --topic", "requires a value"),
        ("list --rust-version 1.81 --topic api,gui", "unknown topic"),
        (
            "list --rust-version 1.81 --topic api --format yaml",
            "unknown format",
        ),
        ("explain", "at least one rule ID"),
        ("explain --brief let_chains", "unknown explain option"),
        (
            "explain let_chains missing",
            "unknown guideline ID `missing`",
        ),
    ] {
        let (success, output) = run(arguments);
        assert!(!success && output.contains(reason), "{arguments}: {output}");
    }
}

#[test]
fn json_carries_the_same_decisions_as_the_text() {
    let arguments = "list --rust-version 1.81 --edition 2021 --topic ffi,control-flow";
    let (success, output) = run(&format!("{arguments} --format json"));
    assert!(success, "{output}");
    let list: Value = serde_json::from_str(&output).expect("one JSON document");
    let expected = r#"{"package":null,"msrv":"1.81","edition":2021,"toolchain":null}"#;
    assert_eq!(list["target"], expected.parse::<Value>().expect("JSON"));

    let (_, text) = run(arguments);
    let (available, withheld) = text
        .split_once("Do not use here: ")
        .expect("unavailable rules");
    for (key, text) in [("rules", available), ("withheld", withheld)] {
        let rules = list[key].as_array().expect("an array of rules");
        assert!(!rules.is_empty(), "{key}");
        for rule in rules {
            let id = rule["id"].as_str().expect("an ID");
            assert!(text.contains(id), "{key}: {id}");
        }
    }
    let section = list["conventions"][0].as_str().expect("a convention");
    assert!(text.contains(section), "{section}");

    let (_, output) = run("explain c_string_literals let_chains sync_view --format json");
    let details: Value = serde_json::from_str(&output).expect("one JSON document");
    let [c_string_literals, let_chains, sync_view] =
        details["rules"].as_array().expect("rules").as_slice()
    else {
        panic!("{output}");
    };
    assert_eq!(c_string_literals["minimum_rust"], "1.77");
    assert_eq!(c_string_literals["minimum_edition"], 2021);
    assert_eq!(c_string_literals["has_example"], false);
    assert!(c_string_literals["example"].is_null());
    assert_eq!(let_chains["minimum_rust"], "1.88");
    assert_eq!(let_chains["minimum_edition"], 2024);
    assert_eq!(let_chains["has_example"], true);
    assert!(let_chains["example"].is_string());
    assert!(sync_view["minimum_edition"].is_null());
    assert_eq!(sync_view["has_example"], true);
    assert!(sync_view["example"].is_string());
}

#[test]
fn list_since_filters_available_rules_while_keeping_withheld_limits() {
    let (success, output) = run(
        "list --rust-version 1.95 --edition 2024 --since 1.88 --topic control-flow --no-conventions",
    );
    assert!(success, "{output}");
    let (available, withheld) = output
        .split_once("Do not use here: ")
        .expect("unavailable rules");
    assert!(available.contains("if_let_guards: "), "{output}");
    assert!(available.contains("let_chains: "), "{output}");
    assert!(!available.contains("exclusive_range_patterns"), "{output}");
    assert!(withheld.contains("drop_guard (1.100)"), "{output}");
    assert!(withheld.contains("never_type (1.100)"), "{output}");

    let (success, empty) = run(
        "list --rust-version 1.85 --edition 2024 --since 1.90 --topic control-flow --no-conventions",
    );
    assert!(success, "{empty}");
    assert!(
        empty.contains("--since 1.90 is newer than target 1.85, so no available rules match."),
        "{empty}"
    );
}

#[test]
fn list_explain_prints_full_details_and_examples_in_one_call() {
    let (success, text) = run(
        "list --rust-version 1.101 --edition 2024 --since 1.100 --topic cargo,cargo --explain --no-conventions",
    );
    assert!(success, "{text}");
    assert!(
        text.contains("cargo_trim_paths (conditional) [1.101]: "),
        "{text}"
    );
    assert!(text.contains("trim-paths = \"object\""), "{text}");
    assert!(
        text.contains("global-min-publish-age = \"7 days\""),
        "{text}"
    );
    assert!(
        text.contains("Source: https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/"),
        "{text}"
    );

    let (success, json_text) = run(
        "list --rust-version 1.101 --edition 2024 --since 1.101 --topic cargo --explain --no-conventions --format json",
    );
    assert!(success, "{json_text}");
    let doc: Value = serde_json::from_str(&json_text).expect("JSON");
    let rules = doc["rules"].as_array().expect("rules");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0]["id"], "cargo_trim_paths");
    assert!(rules[0]["guidance"].is_string());
    assert!(rules[0]["example"].is_string());
    assert!(rules[0]["source"].is_string());
}

#[test]
fn info_reports_curated_rule_and_example_counts() {
    let (success, output) = run("info");
    assert!(success, "{output}");
    assert!(output.contains("curated rules ("), "{output}");
    assert!(output.contains("with examples) from Rust 1.70"), "{output}");
}

#[cfg(unix)]
#[test]
fn a_reader_that_closes_the_pipe_early_is_not_an_error() {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;

    let (reader, writer) = UnixStream::pair().expect("open a socket pair");
    drop(reader);
    let output = Command::new(env!("CARGO_BIN_EXE_modern-rust-guidelines"))
        .args(["list", "--rust-version", "1.81", "--topic", "api"])
        .stdout(OwnedFd::from(writer))
        .output()
        .expect("run the CLI");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success() && stderr.is_empty(), "{stderr}");
}

#[test]
fn cargo_only_rules_explain_their_toolchain_basis_and_accept_cargo_version() {
    let (success, default_msrv) = run("list --rust-version 1.81 --edition 2021 --topic cargo");
    assert!(success, "{default_msrv}");
    assert!(
        default_msrv.contains(
            "Note: Cargo-only rules use MSRV 1.81 because no numeric rust-toolchain is pinned"
        ),
        "{default_msrv}"
    );
    assert!(
        default_msrv.contains("Do not use here: ")
            && default_msrv.contains("cargo_build_warnings (toolchain 1.97)"),
        "{default_msrv}"
    );

    let (success, explicit_cargo) =
        run("list --rust-version 1.81 --edition 2021 --cargo-version 1.100 --topic cargo");
    assert!(success, "{explicit_cargo}");
    assert!(
        explicit_cargo.contains(
            "Note: Cargo-only rules use --cargo-version 1.100; source and Cargo.toml rules stay on MSRV 1.81."
        ),
        "{explicit_cargo}"
    );
    assert!(
        explicit_cargo.contains("cargo_build_warnings (conditional): "),
        "{explicit_cargo}"
    );
    assert!(
        explicit_cargo
            .split_once("Do not use here: ")
            .is_some_and(|(_, withheld)| withheld.contains("cargo_trim_paths (1.101)")),
        "{explicit_cargo}"
    );
}

#[test]
fn capture_bounds_in_traits_wait_for_their_own_release() {
    for (minor, in_traits) in [(82, false), (86, false), (87, true)] {
        let (_, output) = run(&format!("list --rust-version 1.{minor} --topic api"));
        assert!(output.contains("precise_impl_trait_captures (conditional): "));
        assert_eq!(
            output.contains("precise_captures_in_traits (conditional): "),
            in_traits,
            "{output}"
        );
    }
}

#[cfg(unix)]
#[test]
fn the_wrapper_caches_reuses_and_rebuilds_on_demand() {
    let wrapper = concat!(env!("CARGO_MANIFEST_DIR"), "/../run-tool.sh");
    let cache = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("wrapper-cache");
    let _ = std::fs::remove_dir_all(&cache);
    let expected = format!("v{}\n", env!("CARGO_PKG_VERSION"));

    let first = Command::new("sh")
        .args([wrapper, "--version"])
        .env("XDG_CACHE_HOME", &cache)
        .output()
        .expect("initial cached build");
    let first_err = String::from_utf8_lossy(&first.stderr);
    assert_eq!(first.stdout, expected.as_bytes(), "{first_err}");
    assert!(first_err.contains("building "), "{first_err}");

    let second = Command::new("sh")
        .args([wrapper, "--version"])
        .env("XDG_CACHE_HOME", &cache)
        .output()
        .expect("cached reuse");
    let second_err = String::from_utf8_lossy(&second.stderr);
    assert_eq!(second.stdout, expected.as_bytes(), "{second_err}");
    assert!(second_err.is_empty(), "{second_err}");

    let forced = Command::new("sh")
        .args([wrapper, "--version"])
        .env("XDG_CACHE_HOME", &cache)
        .env("MODERN_RUST_GUIDELINES_REBUILD", "1")
        .output()
        .expect("forced rebuild");
    let forced_err = String::from_utf8_lossy(&forced.stderr);
    assert_eq!(forced.stdout, expected.as_bytes(), "{forced_err}");
    assert!(forced_err.contains("building "), "{forced_err}");
}

#[cfg(unix)]
#[test]
fn the_wrapper_runs_without_a_writable_cache() {
    let wrapper = concat!(env!("CARGO_MANIFEST_DIR"), "/../run-tool.sh");
    let output = Command::new("sh")
        .args([wrapper, "--version"])
        .env("XDG_CACHE_HOME", "/dev/null")
        .env("TMPDIR", env!("CARGO_TARGET_TMPDIR"))
        .output()
        .expect("run the wrapper");
    let expected = format!("v{}\n", env!("CARGO_PKG_VERSION"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.stdout, expected.as_bytes(), "{stderr}");
}

#[cfg(unix)]
#[test]
fn the_wrapper_ignores_the_configuration_of_an_enclosing_project() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    let skill = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join("enclosing-project");
    let _ = fs::remove_dir_all(&project);
    let installed = project.join(".agents/skills/use-modern-rust");
    for path in [
        "references/conventions.md",
        "scripts/VERSION",
        "scripts/run-tool.sh",
        "scripts/cli/Cargo.lock",
        "scripts/cli/Cargo.toml",
        "scripts/cli/src",
        "scripts/examples/cargo",
        "scripts/examples/src",
    ] {
        let destination = installed.join(path);
        fs::create_dir_all(destination.parent().expect("a parent")).expect("create a directory");
        let copied = Command::new("cp")
            .arg("-R")
            .args([skill.join(path), destination])
            .status()
            .expect("run cp");
        assert!(copied.success(), "{path}");
    }
    fs::write(
        project.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.81\"\n",
    )
    .expect("pin a toolchain that cannot build the CLI");
    fs::create_dir(project.join(".cargo")).expect("create .cargo");
    fs::write(
        project.join(".cargo/config.toml"),
        "[build]\ntarget = \"thumbv7em-none-eabihf\"\n",
    )
    .expect("configure a target that cannot run the CLI");

    // Without `rustup`, only the working directory decides which toolchain `cargo` starts.
    let stubs = project.join("stubs");
    fs::create_dir(&stubs).expect("create the stub directory");
    fs::write(stubs.join("rustup"), "#!/bin/sh\nexit 1\n").expect("write the rustup stub");
    fs::set_permissions(stubs.join("rustup"), fs::Permissions::from_mode(0o755))
        .expect("make the stub executable");
    let path = std::env::var("PATH").expect("PATH");

    let output = Command::new("sh")
        .arg(installed.join("scripts/run-tool.sh"))
        .arg("--version")
        .current_dir(&project)
        .env("PATH", format!("{}:{path}", stubs.display()))
        .env("XDG_CACHE_HOME", project.join("cache"))
        .env("RUSTFLAGS", "-Z unstable-flag-that-fails-on-stable")
        .env(
            "CARGO_ENCODED_RUSTFLAGS",
            "-Z\x1funstable-flag-that-fails-on-stable",
        )
        .env_remove("RUSTUP_TOOLCHAIN")
        .output()
        .expect("run the wrapper");
    let expected = format!("v{}\n", env!("CARGO_PKG_VERSION"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.stdout, expected.as_bytes(), "{stderr}");
}

#[test]
fn explain_prints_the_requirement_and_the_example() {
    let (success, output) = run("explain let_chains drop_guard drop_guard");
    assert!(success, "{output}");
    assert!(
        output.starts_with("let_chains [1.88, Edition 2024]: "),
        "{output}"
    );
    assert_eq!(output.matches("DropGuard::dismiss(nums);").count(), 1);
    assert!(
        output.ends_with("Source: https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/\n"),
        "{output}"
    );
}
