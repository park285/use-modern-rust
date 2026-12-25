//! 패키지 해석 결과를 실제 Cargo와 비교한다.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

const INHERITING: &str = "edition.workspace = true\nrust-version = { workspace = true }\n";

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str, manifests: &[(&str, &str)]) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if root.exists() {
            fs::remove_dir_all(&root).expect("remove the previous fixture");
        }
        for (directory, manifest) in manifests {
            let source = root.join(directory).join("src");
            fs::create_dir_all(&source).expect("create a package");
            fs::write(source.join("lib.rs"), "").expect("write lib.rs");
            fs::write(root.join(directory).join("Cargo.toml"), manifest).expect("write a manifest");
        }
        Self(root)
    }

    fn cargo(&self, directory: &str) -> Output {
        let cargo = std::env::var_os("CARGO").expect("tests run under Cargo");
        Command::new(cargo)
            .args(["metadata", "--no-deps", "--offline", "--format-version=1"])
            .arg("--manifest-path")
            .arg(self.0.join(directory).join("Cargo.toml"))
            .output()
            .expect("run cargo metadata")
    }

    fn guidelines(&self, directory: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_modern-rust-guidelines"))
            .args(["list", "--topic", "errors", "--file-path"])
            .arg(self.0.join(directory).join("src/lib.rs"))
            .output()
            .expect("run the CLI")
    }

    /// 패키지 이름은 마지막 디렉터리 이름과 같다.
    fn assert_same(&self, directory: &str) {
        let name = directory.rsplit('/').next().unwrap_or(directory);
        let cargo = self.cargo(directory);
        assert!(
            cargo.status.success(),
            "{directory}: {}",
            text(&cargo.stderr)
        );
        let metadata: Value = serde_json::from_slice(&cargo.stdout).expect("cargo metadata");
        let package = metadata["packages"]
            .as_array()
            .and_then(|packages| packages.iter().find(|package| package["name"] == name))
            .expect("the package is in the metadata");
        let msrv = package["rust_version"].as_str().unwrap_or("unknown");
        let msrv = msrv.strip_suffix(".0").unwrap_or(msrv);
        let edition = package["edition"].as_str().expect("an edition");
        let expected = format!("{name}: MSRV {msrv}, Edition {edition}");

        let guidelines = self.guidelines(directory);
        assert!(guidelines.status.success(), "{}", text(&guidelines.stderr));
        let actual = text(&guidelines.stdout);
        assert_eq!(actual.lines().next(), Some(expected.as_str()));
    }

    fn assert_both_reject(&self, directory: &str) {
        for output in [self.cargo(directory), self.guidelines(directory)] {
            assert!(!output.status.success(), "{}", text(&output.stdout));
        }
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn package_values_match_cargo() {
    let fixture = Fixture::new(
        "package-values",
        &[
            ("bare", "[package]\nname = \"bare\"\n[workspace]\n"),
            (
                "patch",
                "[package]\nname = 'patch'\nedition = '2021'\n\"rust-version\" = \"1.81.1\" # \"1.90\"\n[workspace]\n",
            ),
            (
                "crlf",
                "[package]\r\nname = \"crlf\"\r\nedition = \"2018\"\r\nrust-version = \"1.70.0\"\r\n[workspace]\r\n",
            ),
            (
                "decoy",
                "[package]\nname = \"decoy\"\nedition = \"2021\"\nrust-version = \"1.81\"\ndescription = \"\"\"\nedition = \"2024\"\n[workspace.package]\n\"\"\"\n[workspace]\n[package.metadata.x]\nedition = \"2015\"\n",
            ),
            (
                "inline",
                "package = { name = \"inline\", edition = \"2021\", rust-version = \"1.8\\u0031\" }\nworkspace = {}\n",
            ),
            (
                "itself",
                &format!(
                    "[package]\nname = \"itself\"\n{INHERITING}[workspace.package]\nedition = \"2024\"\nrust-version = \"1.88\"\n"
                ),
            ),
        ],
    );
    for directory in ["bare", "patch", "crlf", "decoy", "inline", "itself"] {
        fixture.assert_same(directory);
    }
}

#[test]
fn workspace_values_match_cargo() {
    let member = |name: &str| format!("[package]\nname = \"{name}\"\n{INHERITING}");
    let fixture = Fixture::new(
        "workspace-values",
        &[
            (
                ".",
                "[workspace]\nresolver = \"3\"\nmembers = [\n  \"crates/*\", # glob\n  \"inner/outside\",\n]\n[workspace.package]\nedition = \"2021\"\nrust-version = \"1.81\"\n",
            ),
            ("crates/globbed", &member("globbed")),
            (
                "crates/own",
                "package.name = \"own\"\npackage.edition = \"2018\"\npackage.rust-version.workspace = true\n[dependencies]\n",
            ),
            (
                "inner",
                "[workspace]\nresolver = \"3\"\nmembers = [\"kept\"]\nexclude = [\"outside\"]\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.101\"\n",
            ),
            ("inner/kept", &member("kept")),
            ("inner/outside", &member("outside")),
        ],
    );
    for directory in [
        "crates/globbed",
        "crates/own",
        "inner/kept",
        "inner/outside",
    ] {
        fixture.assert_same(directory);
    }

    let pointed = Fixture::new(
        "pointed-workspace",
        &[
            (
                "root",
                "[workspace]\nresolver = \"3\"\nmembers = [\"../sibling\"]\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.90\"\n",
            ),
            (
                "sibling",
                &format!("[package]\nname = \"sibling\"\nworkspace = \"../root\"\n{INHERITING}"),
            ),
        ],
    );
    pointed.assert_same("sibling");
}

#[test]
fn invalid_manifests_are_rejected_like_cargo_does() {
    let fixture = Fixture::new(
        "invalid",
        &[
            (
                "duplicate",
                "[package]\nname = \"duplicate\"\nedition = \"2021\"\nedition = \"2024\"\n[workspace]\n",
            ),
            (
                "too-old",
                "[package]\nname = \"too-old\"\nedition = \"2024\"\nrust-version = \"1.70\"\n[workspace]\n",
            ),
            (
                "no-value",
                "[package]\nname = \"no-value\"\nedition.workspace = true\n[workspace]\n",
            ),
            (
                "range",
                "[package]\nname = \"range\"\nedition = \"2021\"\nrust-version = \">=1.81\"\n[workspace]\n",
            ),
        ],
    );
    for directory in ["duplicate", "too-old", "no-value", "range"] {
        fixture.assert_both_reject(directory);
    }
}

#[cfg(unix)]
#[test]
fn the_cli_builds_inside_the_workspace_of_a_project() {
    let fixture = Fixture::new(
        "project",
        &[(".", "[package]\nname = \"p\"\n[workspace]\n")],
    );
    std::os::unix::fs::symlink(env!("CARGO_MANIFEST_DIR"), fixture.0.join("skill"))
        .expect("link the CLI into the project");
    let cargo = fixture.cargo("skill");
    assert!(cargo.status.success(), "{}", text(&cargo.stderr));
}
