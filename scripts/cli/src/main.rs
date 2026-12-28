use std::env;
use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{Value, json};

use rules::{
    AUDIT_DATE, AUDITED_THROUGH, COVERAGE_FLOOR, RULES, Rule, TOPIC_NAMES, Topic, TopicSet,
};
use target::{RustVersion, Target};

mod rules;
mod target;

const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

const USAGE: &str = "Usage:
  modern-rust-guidelines list --file-path PATH [--rust-version VERSION] [--edition EDITION] [--cargo-version VERSION] [--since VERSION] --topic TOPIC[,TOPIC]... [--explain] [--no-conventions] [--format text|json]
  modern-rust-guidelines list --rust-version VERSION [--edition EDITION] [--cargo-version VERSION] [--since VERSION] --topic TOPIC[,TOPIC]... [--explain] [--no-conventions] [--format text|json]
  modern-rust-guidelines explain RULE_ID... [--format text|json]
  modern-rust-guidelines info
  modern-rust-guidelines --version

PATH selects the nearest package at or above it and may name a file that does not exist yet.
VERSION must be a bare numeric version: MAJOR[.MINOR[.PATCH]].";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Format {
    #[default]
    Text,
    Json,
}

impl Format {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "text" => Ok(Self::Text),
            "json" => Ok(Self::Json),
            _ => Err(format!("unknown format `{value}`; expected text or json")),
        }
    }
}

#[derive(Debug, Default)]
struct ListOptions {
    file_path: Option<PathBuf>,
    rust_version: Option<RustVersion>,
    edition: Option<u16>,
    cargo_version: Option<RustVersion>,
    since: Option<RustVersion>,
    topics: TopicSet,
    explain: bool,
    no_conventions: bool,
    format: Option<Format>,
}

enum Failure {
    Request(String),
    Output(io::Error),
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::Request(message)
    }
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Output(error)
    }
}

fn main() -> ExitCode {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let result = run(&mut out).and_then(|()| out.flush().map_err(Failure::from));
    let message = match result {
        Ok(()) => return ExitCode::SUCCESS,
        // Downstream readers such as `head` may close stdout early.
        Err(Failure::Output(error)) if error.kind() == ErrorKind::BrokenPipe => {
            return ExitCode::SUCCESS;
        }
        Err(Failure::Output(error)) => format!("cannot write the output: {error}"),
        Err(Failure::Request(message)) => message,
    };
    eprintln!("modern-rust-guidelines: {message}");
    ExitCode::FAILURE
}

fn run(out: &mut impl Write) -> Result<(), Failure> {
    let mut arguments = env::args().skip(1);
    let command = arguments.next().ok_or_else(usage)?;
    let arguments: Vec<String> = arguments.collect();
    match command.as_str() {
        "list" => list(out, parse_list_options(arguments)?)?,
        "explain" => explain(out, arguments)?,
        "info" | "--version" | "--help" if !arguments.is_empty() => {
            return Err(format!("{command} does not accept arguments").into());
        }
        "info" => info(out)?,
        "--version" => writeln!(out, "{VERSION}")?,
        "--help" => writeln!(out, "{}", usage())?,
        _ => return Err(format!("unknown command `{command}`\n\n{}", usage()).into()),
    }
    Ok(())
}

fn usage() -> String {
    format!("{USAGE}\n\nTopics: {TOPIC_NAMES}")
}

fn parse_list_options(arguments: Vec<String>) -> Result<ListOptions, String> {
    let mut options = ListOptions::default();
    let mut arguments = arguments.into_iter();
    while let Some(option) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .ok_or_else(|| format!("{option} requires a value"))
        };
        let is_repeated = match option.as_str() {
            "--file-path" => options.file_path.replace(value()?.into()).is_some(),
            "--rust-version" => {
                let version = RustVersion::parse(&value()?)?;
                options.rust_version.replace(version).is_some()
            }
            "--cargo-version" => {
                let version = RustVersion::parse(&value()?)?;
                options.cargo_version.replace(version).is_some()
            }
            "--since" => {
                let version = RustVersion::parse(&value()?)?;
                options.since.replace(version).is_some()
            }
            "--edition" => {
                let edition = target::parse_edition(&value()?)?;
                options.edition.replace(edition).is_some()
            }
            "--explain" => std::mem::replace(&mut options.explain, true),
            "--no-conventions" => std::mem::replace(&mut options.no_conventions, true),
            "--format" => options.format.replace(Format::parse(&value()?)?).is_some(),
            "--topic" => {
                for name in value()?.split(',') {
                    options.topics.insert(Topic::parse(name)?);
                }
                false
            }
            _ => return Err(format!("unknown list option `{option}`")),
        };
        if is_repeated {
            return Err(format!("{option} may be specified only once"));
        }
    }

    if options.topics.is_empty() {
        return Err(format!(
            "list requires --topic; expected one or more of: {TOPIC_NAMES}"
        ));
    }
    if options.file_path.is_none() && options.rust_version.is_none() {
        return Err("list requires --file-path or --rust-version".to_owned());
    }
    Ok(options)
}

fn list(out: &mut impl Write, options: ListOptions) -> Result<(), Failure> {
    let mut target = match &options.file_path {
        Some(path) => target::resolve(path)?,
        None => Target::default(),
    };
    target.rust_version = options.rust_version.or(target.rust_version);
    target.edition = options.edition.or(target.edition);
    target.cargo_version = options.cargo_version;
    target.check_edition()?;

    let notes = notes(&options, &target);
    let (mut available, withheld): (Vec<&Rule>, Vec<&Rule>) = RULES
        .iter()
        .filter(|rule| rule.matches(options.topics))
        .partition(|rule| rule.is_available(&target));
    if let Some(since) = options.since {
        available.retain(|rule| rule.since() >= since);
    }

    if options.format == Some(Format::Json) {
        let conventions: Vec<&str> = if options.no_conventions {
            Vec::new()
        } else {
            rules::conventions(options.topics).collect()
        };
        let available_json: Vec<Value> = available
            .iter()
            .map(|rule| {
                if options.explain {
                    rule.detail_json()
                } else {
                    rule.summary_json()
                }
            })
            .collect();
        let withheld_json: Vec<Value> = withheld.iter().map(|rule| rule.summary_json()).collect();
        let document = json!({
            "target": target.to_json(),
            "notes": notes,
            "rules": available_json,
            "withheld": withheld_json,
            "conventions": conventions,
        });
        serde_json::to_writer(&mut *out, &document).map_err(io::Error::from)?;
        writeln!(out)?;
        return Ok(());
    }

    writeln!(out, "{target}")?;
    for note in notes {
        writeln!(out, "Note: {note}")?;
    }
    for rule in &available {
        if options.explain {
            write_rule_detail(out, rule)?;
        } else {
            writeln!(out, "{}{}: {}", rule.id, rule.strength(), rule.summary)?;
        }
    }
    if target.rust_version.is_some() && !withheld.is_empty() {
        write!(out, "Do not use here: ")?;
        for (index, rule) in withheld.iter().enumerate() {
            if index > 0 {
                write!(out, ", ")?;
            }
            write!(out, "{} ({})", rule.id, rule.requirement())?;
        }
        writeln!(out)?;
    }
    if !options.no_conventions {
        for section in rules::conventions(options.topics) {
            writeln!(out, "{section}")?;
        }
    }
    Ok(())
}

fn notes(options: &ListOptions, target: &Target) -> Vec<String> {
    let mut notes = Vec::new();
    if options
        .file_path
        .as_ref()
        .is_some_and(|path| !path.exists())
    {
        notes.push(
            "the path does not exist yet; check that this is the intended package.".to_owned(),
        );
    }
    match target.rust_version {
        None => notes.push("no declared MSRV, so rules that depend on it are withheld. Pass --rust-version only when the project or user states it.".to_owned()),
        Some(version) if version < COVERAGE_FLOOR => {
            notes.push(format!("the list covers features from Rust {COVERAGE_FLOOR}."));
        }
        Some(version) if version.minor() > AUDITED_THROUGH.minor() => notes.push(format!(
            "the list is audited through Rust {AUDITED_THROUGH}; check newer features in the official docs."
        )),
        Some(_) => {}
    }
    let has_toolchain_rule = RULES
        .iter()
        .any(|rule| rule.matches(options.topics) && rule.is_toolchain_gated());
    if has_toolchain_rule {
        notes.extend(cargo_gate_note(target));
    }
    if let Some(since) = options.since {
        let ceiling = if has_toolchain_rule {
            target.effective_cargo_version()
        } else {
            target.rust_version
        };
        if let Some(ceiling) = ceiling {
            if since > ceiling {
                notes.push(format!(
                    "--since {since} is newer than target {ceiling}, so no available rules match."
                ));
            }
        }
    }
    notes
}

fn cargo_gate_note(target: &Target) -> Option<String> {
    let msrv_clause = match target.rust_version {
        Some(msrv) => format!("source and Cargo.toml rules stay on MSRV {msrv}."),
        None => "source and Cargo.toml rules remain withheld without an MSRV.".to_owned(),
    };
    if let Some(cargo) = target.cargo_version {
        return Some(format!(
            "Cargo-only rules use --cargo-version {cargo}; {msrv_clause}"
        ));
    }
    match (
        &target.toolchain,
        target.toolchain_version(),
        target.rust_version,
    ) {
        (_, Some(tc), msrv) if msrv.is_none_or(|msrv| tc > msrv) => Some(format!(
            "Cargo-only rules use pinned toolchain {tc} (verify CI runs at least Cargo {tc}); {msrv_clause}"
        )),
        (Some(channel), None, Some(msrv)) => Some(format!(
            "toolchain `{channel}` is not a fixed version, so Cargo-only rules use MSRV {msrv} (pass --cargo-version VERSION if CI pins a known Cargo)."
        )),
        (Some(channel), None, None) => Some(format!(
            "toolchain `{channel}` is not a fixed version, so Cargo-only rules are withheld (pass --cargo-version VERSION if CI pins a known Cargo)."
        )),
        (None, None, Some(msrv)) => Some(format!(
            "Cargo-only rules use MSRV {msrv} because no numeric rust-toolchain is pinned (pass --cargo-version VERSION if CI pins a newer Cargo)."
        )),
        _ => None,
    }
}

fn explain(out: &mut impl Write, arguments: Vec<String>) -> Result<(), Failure> {
    let mut ids = Vec::new();
    let mut format = Format::default();
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--format" => {
                let value = arguments
                    .next()
                    .ok_or_else(|| "--format requires a value".to_owned())?;
                format = Format::parse(&value)?;
            }
            option if option.starts_with("--") => {
                return Err(format!("unknown explain option `{option}`").into());
            }
            _ => ids.push(argument),
        }
    }

    let rules = rules::find(&ids)?;
    if format == Format::Json {
        let details: Vec<Value> = rules.iter().map(|rule| rule.detail_json()).collect();
        serde_json::to_writer(&mut *out, &json!({ "rules": details })).map_err(io::Error::from)?;
        writeln!(out)?;
        return Ok(());
    }
    for rule in rules {
        write_rule_detail(out, rule)?;
    }
    Ok(())
}

fn write_rule_detail(out: &mut impl Write, rule: &Rule) -> io::Result<()> {
    writeln!(
        out,
        "{}{} [{}]: {} {}",
        rule.id,
        rule.strength(),
        rule.requirement(),
        rule.summary,
        rule.guidance
    )?;
    if let Some(example) = rule.example {
        write!(out, "{example}")?;
    }
    writeln!(out, "Source: {}", rule.announcement())
}

fn info(out: &mut impl Write) -> io::Result<()> {
    let examples = RULES.iter().filter(|rule| rule.example.is_some()).count();
    writeln!(
        out,
        "modern-rust-guidelines {VERSION}, build MSRV {}",
        env!("CARGO_PKG_RUST_VERSION")
    )?;
    writeln!(
        out,
        "{} curated rules ({examples} with examples) from Rust {COVERAGE_FLOOR}, audited through {AUDITED_THROUGH} on {AUDIT_DATE}",
        RULES.len()
    )
}
