use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::toml::{self, Entry};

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
}

impl Target {
    pub fn toolchain_version(&self) -> Option<RustVersion> {
        RustVersion::parse(self.toolchain.as_deref()?).ok()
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

enum Field {
    Value(String),
    Inherited,
}

#[derive(Default)]
struct Manifest {
    package_name: Option<String>,
    edition: Option<Field>,
    rust_version: Option<Field>,
    package_workspace: Option<String>,
    is_workspace: bool,
    workspace_edition: Option<String>,
    workspace_rust_version: Option<String>,
    members: Option<Vec<String>>,
    exclude: Option<Vec<String>>,
}

pub fn resolve(file_path: &Path) -> Result<Target, String> {
    let manifest_path = find_nearest_manifest(file_path)?;
    let manifest = parse_manifest(&manifest_path)?;
    if manifest.package_name.is_none() {
        return Err(format!(
            "{} does not declare a package; select a member package file or Cargo.toml",
            manifest_path.display()
        ));
    }

    let inherits = [&manifest.edition, &manifest.rust_version]
        .iter()
        .any(|field| matches!(field, Some(Field::Inherited)));
    let root = if inherits && !manifest.is_workspace {
        Some(find_workspace(&manifest_path, &manifest)?)
    } else {
        None
    };
    let root = root.as_ref().unwrap_or(&manifest);

    let edition = match &manifest.edition {
        Some(field) => parse_edition(field.resolve(&root.workspace_edition, "edition")?)?,
        None => 2015,
    };
    let rust_version = match &manifest.rust_version {
        Some(field) => {
            let value = field.resolve(&root.workspace_rust_version, "rust-version")?;
            Some(RustVersion::parse(value)?)
        }
        None => None,
    };
    let toolchain = find_toolchain(&manifest_path)?;

    Ok(Target {
        package_name: manifest.package_name,
        rust_version,
        edition: Some(edition),
        toolchain,
    })
}

impl Field {
    fn resolve<'a>(&'a self, inherited: &'a Option<String>, name: &str) -> Result<&'a str, String> {
        match self {
            Self::Value(value) => Ok(value),
            Self::Inherited => inherited.as_deref().ok_or_else(|| {
                format!(
                    "package inherits {name}, but the workspace has no workspace.package.{name}"
                )
            }),
        }
    }
}

fn find_nearest_manifest(file_path: &Path) -> Result<PathBuf, String> {
    let path = std::path::absolute(file_path)
        .map_err(|error| format!("cannot resolve {}: {error}", file_path.display()))?;
    let start = if path.is_dir() {
        Some(path.as_path())
    } else {
        path.parent()
    };
    start
        .into_iter()
        .flat_map(Path::ancestors)
        .map(|directory| directory.join("Cargo.toml"))
        .find(|candidate| candidate.is_file())
        .map(|candidate| candidate.canonicalize().unwrap_or(candidate))
        .ok_or_else(|| format!("no Cargo.toml found at or above {}", file_path.display()))
}

fn find_workspace(manifest_path: &Path, manifest: &Manifest) -> Result<Manifest, String> {
    let package_dir = parent(manifest_path);
    if let Some(pointer) = &manifest.package_workspace {
        let path = package_dir.join(pointer).join("Cargo.toml");
        let root = parse_manifest(&path)?;
        return if root.is_workspace {
            Ok(root)
        } else {
            Err(format!("{} has no [workspace]", path.display()))
        };
    }

    for directory in package_dir.ancestors().skip(1) {
        let path = directory.join("Cargo.toml");
        if path.is_file() {
            let root = parse_manifest(&path)?;
            if root.is_workspace && !root.excludes(directory, package_dir) {
                return Ok(root);
            }
        }
    }
    Err(format!(
        "{} inherits workspace metadata, but no workspace contains it",
        manifest_path.display()
    ))
}

impl Manifest {
    /// Cargo와 같이 경로 접두사로 비교하며, `members`에 직접 적힌 경로는 `exclude`보다 우선한다.
    fn excludes(&self, root: &Path, package_dir: &Path) -> bool {
        let lists = |paths: &Option<Vec<String>>| {
            paths
                .iter()
                .flatten()
                .any(|path| package_dir.starts_with(root.join(path)))
        };
        lists(&self.exclude) && !lists(&self.members)
    }
}

fn parent(path: &Path) -> &Path {
    path.parent().unwrap_or(path)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

fn parse_manifest(path: &Path) -> Result<Manifest, String> {
    let mut manifest = Manifest::default();
    let entries =
        toml::entries(&read(path)?).map_err(|error| format!("{}:{error}", path.display()))?;
    for entry in entries {
        manifest
            .read_entry(&entry)
            .map_err(|problem| format!("{}:{}: {problem}", path.display(), entry.line))?;
    }
    Ok(manifest)
}

impl Manifest {
    fn read_entry(&mut self, entry: &Entry) -> Result<(), String> {
        let keys: Vec<&str> = entry.keys.iter().map(String::as_str).collect();
        self.is_workspace |= keys.first() == Some(&"workspace");
        let Some(value) = entry.value.as_deref() else {
            return Ok(());
        };

        let name = keys.join(".");
        let unsupported = || format!("unsupported {name} value");
        let string = || toml::string(value).ok_or_else(unsupported);
        let strings = || toml::string_array(value).ok_or_else(unsupported);
        let field = || {
            if toml::is_workspace_table(value) {
                Ok(Field::Inherited)
            } else {
                string().map(Field::Value)
            }
        };
        let inherited = || {
            (value == "true")
                .then_some(Field::Inherited)
                .ok_or_else(unsupported)
        };

        let is_new = match keys.as_slice() {
            ["package", "name"] => set(&mut self.package_name, string()?),
            ["package", "edition"] => set(&mut self.edition, field()?),
            ["package", "edition", "workspace"] => set(&mut self.edition, inherited()?),
            ["package", "rust-version"] => set(&mut self.rust_version, field()?),
            ["package", "rust-version", "workspace"] => set(&mut self.rust_version, inherited()?),
            ["package", "workspace"] => set(&mut self.package_workspace, string()?),
            ["workspace", "members"] => set(&mut self.members, strings()?),
            ["workspace", "exclude"] => set(&mut self.exclude, strings()?),
            ["workspace", "package", "edition"] => set(&mut self.workspace_edition, string()?),
            ["workspace", "package", "rust-version"] => {
                set(&mut self.workspace_rust_version, string()?)
            }
            ["package"] | ["workspace"] | ["workspace", "package"] => return Err(unsupported()),
            _ => true,
        };
        if is_new {
            Ok(())
        } else {
            Err(format!("duplicate {name}"))
        }
    }
}

fn set<T>(slot: &mut Option<T>, value: T) -> bool {
    slot.replace(value).is_none()
}

fn find_toolchain(manifest_path: &Path) -> Result<Option<String>, String> {
    for directory in parent(manifest_path).ancestors() {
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
}

fn toolchain_channel(path: &Path) -> Result<Option<String>, String> {
    let entries =
        toml::entries(&read(path)?).map_err(|error| format!("{}:{error}", path.display()))?;
    entries
        .iter()
        .find(|entry| entry.keys == ["toolchain", "channel"])
        .and_then(|entry| entry.value.as_deref())
        .map(|value| {
            toml::string(value)
                .ok_or_else(|| format!("{}: unsupported toolchain.channel value", path.display()))
        })
        .transpose()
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
    fn reads_dotted_and_quoted_keys() {
        let project = Project::new(&[
            (
                "Cargo.toml",
                "workspace.members = [\"p\"]\nworkspace.package.edition = \"2024\"\nworkspace.package.'rust-version' = \"1.88\"\n",
            ),
            (
                "p/Cargo.toml",
                "package . name = \"p\"\npackage . \"edition\" . workspace = true\npackage.'rust-version'.workspace = true\n",
            ),
        ]);
        assert_eq!(project.versions("p"), versions(88, 2024));
    }

    #[test]
    fn ignores_assignments_inside_multiline_strings() {
        let project = Project::new(&[(
            "Cargo.toml",
            "[package]\nname = \"p\"\nedition = \"2021\"\nrust-version = \"1.81\"\ndescription = \"\"\"\nrust-version = \"1.101\"\n[workspace]\n\"\"\"\nreadme = '''\nedition = \"2024\"\n'''\n",
        )]);
        assert_eq!(project.versions("."), versions(81, 2021));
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
    fn rejects_what_it_cannot_read_reliably() {
        for (line, problem) in [
            (
                "rust-version = \"1.81\"\nrust-version = \"1.101\"",
                "duplicate",
            ),
            ("edition = \"2021\"\nedition.workspace = true", "duplicate"),
            ("edition.workspace = false", "unsupported package.edition"),
            (
                "rust-version = \"1.\\u0038\"",
                "unsupported package.rust-version",
            ),
            (
                "rust-version = \"\"\"1.81\"\"\"",
                "unsupported package.rust-version",
            ),
            ("description = \"unterminated", "unterminated"),
        ] {
            let manifest = format!("[package]\nname = \"p\"\n{line}\n");
            let project = Project::new(&[("Cargo.toml", &manifest)]);
            let error = project.resolve(".").expect_err(line);
            assert!(error.contains(problem), "{line}: {error}");
        }
        let inline = Project::new(&[("Cargo.toml", "package = { name = \"p\" }\n")]);
        assert!(inline.resolve(".").is_err());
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
