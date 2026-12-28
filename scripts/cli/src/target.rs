use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use toml::{Table, Value};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RustVersion {
    major: u64,
    minor: u64,
    patch: u64,
}

impl RustVersion {
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    pub fn parse(input: &str) -> Result<Self, String> {
        let invalid = || format!("invalid Rust version: {input}");
        let mut components = [0; 3];
        for (index, text) in input.split('.').enumerate() {
            let slot = components.get_mut(index).ok_or_else(invalid)?;
            if text.is_empty()
                || !text.bytes().all(|byte| byte.is_ascii_digit())
                || (text.len() > 1 && text.starts_with('0'))
            {
                return Err(invalid());
            }
            *slot = text.parse().map_err(|_| invalid())?;
        }
        let [major, minor, patch] = components;
        Ok(Self::new(major, minor, patch))
    }

    pub const fn minor(self) -> u64 {
        self.minor
    }
}

impl fmt::Display for RustVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.major, self.minor)?;
        if self.patch != 0 {
            write!(formatter, ".{}", self.patch)?;
        }
        Ok(())
    }
}

pub fn parse_edition(value: &str) -> Result<u16, String> {
    match value {
        "2015" => Ok(2015),
        "2018" => Ok(2018),
        "2021" => Ok(2021),
        "2024" => Ok(2024),
        _ => Err(format!("unsupported Rust edition: {value}")),
    }
}

#[derive(Debug, Default)]
pub struct Target {
    pub package_name: Option<String>,
    pub rust_version: Option<RustVersion>,
    pub edition: Option<u16>,
    pub toolchain: Option<String>,
    pub cargo_version: Option<RustVersion>,
}

impl Target {
    pub fn toolchain_version(&self) -> Option<RustVersion> {
        RustVersion::parse(self.toolchain.as_deref()?).ok()
    }

    pub fn effective_cargo_version(&self) -> Option<RustVersion> {
        self.cargo_version
            .or_else(|| self.rust_version.max(self.toolchain_version()))
    }

    pub fn to_json(&self) -> serde_json::Value {
        json!({
            "package": self.package_name,
            "msrv": self.rust_version.map(|version| version.to_string()),
            "edition": self.edition,
            "toolchain": self.toolchain,
        })
    }

    pub fn check_edition(&self) -> Result<(), String> {
        let (Some(version), Some(edition)) = (self.rust_version, self.edition) else {
            return Ok(());
        };
        let minimum = RustVersion::new(
            1,
            match edition {
                2024 => 85,
                2021 => 56,
                2018 => 31,
                _ => 0,
            },
            0,
        );
        if version < minimum {
            return Err(format!(
                "Edition {edition} requires Rust {minimum}, but the MSRV is {version}"
            ));
        }
        Ok(())
    }
}

impl fmt::Display for Target {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(name) = &self.package_name {
            write!(formatter, "{name}: ")?;
        }
        match self.rust_version {
            Some(version) => write!(formatter, "MSRV {version}")?,
            None => formatter.write_str("MSRV unknown")?,
        }
        match self.edition {
            Some(edition) => write!(formatter, ", Edition {edition}")?,
            None => formatter.write_str(", Edition unknown")?,
        }
        if let Some(channel) = &self.toolchain {
            write!(formatter, ", toolchain {channel}")?;
        }
        Ok(())
    }
}

/// Parsed TOML document; unexpected value types fail closed rather than guessing.
struct Document {
    path: PathBuf,
    table: Table,
}

impl Document {
    fn read(path: &Path) -> Result<Self, String> {
        let table = read(path)?
            .parse()
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(Self {
            path: path.to_path_buf(),
            table,
        })
    }

    fn get(&self, keys: &[&str]) -> Option<&Value> {
        let (first, rest) = keys.split_first()?;
        rest.iter()
            .try_fold(self.table.get(*first)?, |value, key| value.get(key))
    }

    fn string(&self, keys: &[&str]) -> Result<Option<&str>, String> {
        self.get(keys)
            .map(|value| value.as_str().ok_or_else(|| self.unsupported(keys)))
            .transpose()
    }

    fn strings(&self, keys: &[&str]) -> Result<Vec<&str>, String> {
        let Some(value) = self.get(keys) else {
            return Ok(Vec::new());
        };
        value
            .as_array()
            .and_then(|items| items.iter().map(Value::as_str).collect())
            .ok_or_else(|| self.unsupported(keys))
    }

    fn unsupported(&self, keys: &[&str]) -> String {
        format!("{}: unsupported {}", self.path.display(), keys.join("."))
    }

    fn is_workspace(&self) -> bool {
        self.table.contains_key("workspace")
    }

    fn inherits(&self, name: &str) -> Result<bool, String> {
        let keys = ["package", name];
        let Some(Value::Table(field)) = self.get(&keys) else {
            return Ok(false);
        };
        if field.len() == 1 && field.get("workspace") == Some(&Value::Boolean(true)) {
            Ok(true)
        } else {
            Err(self.unsupported(&keys))
        }
    }

    fn package_field<'a>(&'a self, name: &str, root: &'a Self) -> Result<Option<&'a str>, String> {
        if !self.inherits(name)? {
            return self.string(&["package", name]);
        }
        let inherited = root.string(&["workspace", "package", name])?;
        inherited.map(Some).ok_or_else(|| {
            format!("package inherits {name}, but the workspace has no workspace.package.{name}")
        })
    }

    /// Matches Cargo's prefix rule, where an explicit `members` entry overrides `exclude`.
    fn excludes(&self, package_dir: &Path) -> Result<bool, String> {
        let excluded = self.strings(&["workspace", "exclude"])?;
        if excluded.is_empty() {
            return Ok(false);
        }
        let package_dir = normalize_existing(package_dir);
        let root_dir = parent(&self.path);
        let matches_any = |paths: &[&str]| {
            paths
                .iter()
                .any(|path| package_dir.starts_with(normalize_existing(&root_dir.join(path))))
        };
        if !matches_any(&excluded) {
            return Ok(false);
        }
        let members = self.strings(&["workspace", "members"])?;
        Ok(!matches_any(&members))
    }
}

fn normalize_existing(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

pub fn resolve(file_path: &Path) -> Result<Target, String> {
    let manifest = Document::read(&find_nearest_manifest(file_path)?)?;
    let Some(package_name) = manifest.string(&["package", "name"])? else {
        return Err(format!(
            "{} does not declare a package; select a member package file or Cargo.toml",
            manifest.path.display()
        ));
    };

    let inherits = manifest.inherits("edition")? || manifest.inherits("rust-version")?;
    let root = if inherits && !manifest.is_workspace() {
        Some(find_workspace(&manifest)?)
    } else {
        None
    };
    let root = root.as_ref().unwrap_or(&manifest);

    let edition = manifest.package_field("edition", root)?;
    let rust_version = manifest.package_field("rust-version", root)?;
    Ok(Target {
        package_name: Some(package_name.to_owned()),
        rust_version: rust_version.map(RustVersion::parse).transpose()?,
        edition: Some(edition.map_or(Ok(2015), parse_edition)?),
        toolchain: find_toolchain(&manifest.path)?,
        cargo_version: None,
    })
}

fn find_nearest_manifest(file_path: &Path) -> Result<PathBuf, String> {
    let path = std::path::absolute(file_path)
        .map_err(|error| format!("cannot resolve {}: {error}", file_path.display()))?;
    let search = |target: &Path| {
        let start = if target.is_dir() {
            Some(target)
        } else {
            target.parent()
        };
        start
            .into_iter()
            .flat_map(Path::ancestors)
            .map(|directory| directory.join("Cargo.toml"))
            .find(|candidate| candidate.is_file())
    };
    if let Some(manifest) = search(&path) {
        return Ok(manifest);
    }
    if let Ok(canonical) = file_path.canonicalize() {
        if let Some(manifest) = search(&canonical) {
            return Ok(manifest);
        }
    }
    Err(format!(
        "no Cargo.toml found at or above {}",
        file_path.display()
    ))
}

fn find_workspace(manifest: &Document) -> Result<Document, String> {
    let package_dir = parent(&manifest.path);
    if let Some(pointer) = manifest.string(&["package", "workspace"])? {
        let root = Document::read(&package_dir.join(pointer).join("Cargo.toml"))?;
        return if root.is_workspace() {
            Ok(root)
        } else {
            Err(format!("{} has no [workspace]", root.path.display()))
        };
    }

    let search = |start: &Path| -> Result<Option<Document>, String> {
        for directory in start.ancestors().skip(1) {
            let path = directory.join("Cargo.toml");
            if path.is_file() {
                let root = Document::read(&path)?;
                if root.is_workspace() && !root.excludes(start)? {
                    return Ok(Some(root));
                }
            }
        }
        Ok(None)
    };
    if let Some(root) = search(package_dir)? {
        return Ok(root);
    }
    if let Ok(canonical_manifest) = manifest.path.canonicalize() {
        let canonical_dir = parent(&canonical_manifest);
        if canonical_dir != package_dir {
            if let Some(root) = search(canonical_dir)? {
                return Ok(root);
            }
        }
    }
    Err(format!(
        "{} inherits workspace metadata, but no workspace contains it",
        manifest.path.display()
    ))
}

fn parent(path: &Path) -> &Path {
    path.parent().unwrap_or(path)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

fn find_toolchain(manifest_path: &Path) -> Result<Option<String>, String> {
    let search = |start: &Path| -> Result<Option<String>, String> {
        for directory in start.ancestors() {
            let modern = directory.join("rust-toolchain.toml");
            let legacy = directory.join("rust-toolchain");
            match (modern.is_file(), legacy.is_file()) {
                (true, true) => {
                    return Err(format!(
                        "both rust-toolchain.toml and rust-toolchain exist in {}",
                        directory.display()
                    ));
                }
                (true, false) => return toolchain_channel(&modern),
                (false, true) => {
                    let contents = read(&legacy)?;
                    let channel = contents.trim();
                    return if channel.contains(['[', '=']) {
                        toolchain_channel(&legacy)
                    } else {
                        Ok(Some(channel.to_owned()))
                    };
                }
                (false, false) => {}
            }
        }
        Ok(None)
    };
    if let Some(channel) = search(parent(manifest_path))? {
        return Ok(Some(channel));
    }
    if let Ok(canonical) = manifest_path.canonicalize() {
        let canonical_dir = parent(&canonical);
        if canonical_dir != parent(manifest_path) {
            return search(canonical_dir);
        }
    }
    Ok(None)
}

fn toolchain_channel(path: &Path) -> Result<Option<String>, String> {
    let document = Document::read(path)?;
    Ok(document
        .string(&["toolchain", "channel"])?
        .map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

    struct Project(PathBuf);

    impl Project {
        fn new(files: &[(&str, &str)]) -> Self {
            let root = env::temp_dir().join(format!(
                "modern-rust-guidelines-{}-{}",
                std::process::id(),
                NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
            ));
            for (path, contents) in files {
                let path = root.join(path);
                fs::create_dir_all(parent(&path)).expect("create directory");
                fs::write(path, contents).expect("write file");
            }
            Self(root)
        }

        fn resolve(&self, path: &str) -> Result<Target, String> {
            resolve(&self.0.join(path))
        }

        fn versions(&self, path: &str) -> (Option<RustVersion>, Option<u16>) {
            let target = self.resolve(path).expect("resolve target");
            (target.rust_version, target.edition)
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("remove directory");
        }
    }

    const fn versions(minor: u64, edition: u16) -> (Option<RustVersion>, Option<u16>) {
        (Some(RustVersion::new(1, minor, 0)), Some(edition))
    }

    const INHERITING: &str =
        "[package]\nname = \"p\"\nedition.workspace = true\nrust-version = { workspace = true }\n";

    #[test]
    fn parses_and_orders_versions() {
        assert_eq!(RustVersion::parse("1"), Ok(RustVersion::new(1, 0, 0)));
        assert_eq!(RustVersion::parse("1.99.1"), Ok(RustVersion::new(1, 99, 1)));
        assert!(RustVersion::parse("1.100") > RustVersion::parse("1.99"));
        for value in [
            "",
            "1.",
            ".99",
            "1..1",
            "1.99.1.0",
            "1.99.0-beta.1",
            "1.99.1-nightly",
            "1.99.1 garbage",
            ">=1.99",
            "+1.99",
            "1.099",
            "1.99.18446744073709551616",
        ] {
            assert!(RustVersion::parse(value).is_err(), "{value:?}");
        }
    }

    #[test]
    fn inherits_from_the_workspace_and_keeps_the_toolchain_separate() {
        let project = Project::new(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\n  \"member\", # comment\n]\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.88\"\n",
            ),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"1.97.1\"\n"),
            ("member/Cargo.toml", INHERITING),
        ]);
        let target = project
            .resolve("member/src/new.rs")
            .expect("resolve member");
        assert_eq!(target.rust_version, Some(RustVersion::new(1, 88, 0)));
        assert_eq!(target.edition, Some(2024));
        assert_eq!(target.toolchain_version(), Some(RustVersion::new(1, 97, 1)));
        assert!(project.resolve("Cargo.toml").is_err(), "virtual workspace");
    }

    #[test]
    fn root_package_keeps_its_own_values_or_inherits_from_itself() {
        let workspace = "[workspace.package]\nedition = \"2024\"\nrust-version = \"1.99\"\n";
        let own = "[package]\nname = \"p\"\nedition = \"2021\"\nrust-version = \"1.81\"\n";
        let project = Project::new(&[
            ("own/Cargo.toml", &format!("{own}{workspace}")),
            ("inherited/Cargo.toml", &format!("{INHERITING}{workspace}")),
        ]);
        assert_eq!(project.versions("own"), versions(81, 2021));
        assert_eq!(project.versions("inherited"), versions(99, 2024));
    }

    #[test]
    fn an_excluded_package_skips_that_workspace() {
        let project = Project::new(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"inner/x\"]\n[workspace.package]\nedition = \"2021\"\nrust-version = \"1.81\"\n",
            ),
            (
                "inner/Cargo.toml",
                "[workspace]\nmembers = [\"y/keep\"]\nexclude = [\"x\", \"y\"]\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.101\"\n",
            ),
            ("inner/x/Cargo.toml", INHERITING),
            ("inner/y/keep/Cargo.toml", INHERITING),
        ]);
        assert_eq!(project.versions("inner/x"), versions(81, 2021));
        assert_eq!(project.versions("inner/y/keep"), versions(101, 2024));

        let orphan = Project::new(&[
            (
                "Cargo.toml",
                "[workspace]\nexclude = [\"demo\"]\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.101\"\n",
            ),
            ("demo/Cargo.toml", INHERITING),
        ]);
        let error = orphan.resolve("demo").expect_err("no workspace is left");
        assert!(error.contains("no workspace contains it"), "{error}");
    }

    #[test]
    fn a_value_of_another_shape_is_an_error() {
        for (line, problem) in [
            ("edition = 2021", "unsupported package.edition"),
            ("edition.workspace = false", "unsupported package.edition"),
            (
                "rust-version = { version = \"1.81\" }",
                "unsupported package.rust-version",
            ),
            (
                "description = \"unterminated",
                "Cargo.toml: TOML parse error",
            ),
        ] {
            let manifest = format!("[package]\nname = \"p\"\n{line}\n");
            let project = Project::new(&[("Cargo.toml", &manifest)]);
            let error = project.resolve(".").expect_err(line);
            assert!(error.contains(problem), "{line}: {error}");
        }
    }

    #[test]
    fn an_edition_needs_the_release_that_stabilized_it() {
        for (edition, minor) in [(2018, 31), (2021, 56), (2024, 85)] {
            let target = |minor| Target {
                rust_version: Some(RustVersion::new(1, minor, 0)),
                edition: Some(edition),
                ..Target::default()
            };
            assert!(target(minor).check_edition().is_ok(), "{edition}");
            assert!(target(minor - 1).check_edition().is_err(), "{edition}");
        }
    }
}
