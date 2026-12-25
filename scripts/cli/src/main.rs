use std::env;
use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use rules::{Rule, Topic, AUDITED_THROUGH, AUDIT_DATE, COVERAGE_FLOOR, RULES};
use target::{RustVersion, Target};

mod rules;
mod target;
mod toml;

const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

const USAGE: &str = "Usage:
  modern-rust-guidelines list --file-path PATH [--rust-version VERSION] [--edition EDITION] --topic TOPIC[,TOPIC]...
  modern-rust-guidelines list --rust-version VERSION [--edition EDITION] --topic TOPIC[,TOPIC]...
  modern-rust-guidelines explain RULE_ID...
  modern-rust-guidelines info
  modern-rust-guidelines --version

PATH selects the nearest package at or above it and may name a file that does not exist yet.
VERSION must be a bare numeric version: MAJOR[.MINOR[.PATCH]].";

#[derive(Debug, Default)]
struct ListOptions {
    file_path: Option<PathBuf>,
    rust_version: Option<RustVersion>,
    edition: Option<u16>,
    topics: Vec<Topic>,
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
    let message = match run(&mut io::stdout().lock()) {
        Ok(()) => return ExitCode::SUCCESS,
        // `head`처럼 필요한 만큼만 읽고 닫는 쪽은 실패가 아니다.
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
        "explain" => explain(out, &arguments)?,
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
    format!("{USAGE}\n\nTopics: {}", rules::topic_names())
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
            "--edition" => {
                let edition = target::parse_edition(&value()?)?;
                options.edition.replace(edition).is_some()
            }
            "--topic" => {
                for name in value()?.split(',') {
                    options.topics.push(Topic::parse(name)?);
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
            "list requires --topic; expected one or more of: {}",
            rules::topic_names()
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
    target.check_edition()?;

    writeln!(out, "{target}")?;
    if options.file_path.is_some_and(|path| !path.exists()) {
        writeln!(
            out,
            "Note: the path does not exist yet; check that this is the intended package."
        )?;
    }
    match target.rust_version {
        None => writeln!(
            out,
            "Note: no declared MSRV, so rules that depend on it are withheld. Pass --rust-version only when the project or user states it."
        )?,
        Some(version) if version < COVERAGE_FLOOR => {
            writeln!(
                out,
                "Note: the list covers features from Rust {COVERAGE_FLOOR}."
            )?;
        }
        Some(version) if version.minor() > AUDITED_THROUGH.minor() => writeln!(
            out,
            "Note: the list is audited through Rust {AUDITED_THROUGH}; check newer features in the official docs."
        )?,
        Some(_) => {}
    }

    let (available, withheld): (Vec<&Rule>, Vec<&Rule>) = RULES
        .iter()
        .filter(|rule| rule.matches(&options.topics))
        .partition(|rule| rule.is_available(&target));
    for rule in &available {
        writeln!(out, "{}{}: {}", rule.id, rule.strength(), rule.summary)?;
    }
    if target.rust_version.is_some() && !withheld.is_empty() {
        let withheld: Vec<String> = withheld
            .iter()
            .map(|rule| format!("{} ({})", rule.id, rule.requirement()))
            .collect();
        writeln!(out, "Do not use here: {}", withheld.join(", "))?;
    }
    for section in rules::conventions(&options.topics) {
        writeln!(out, "{section}")?;
    }
    Ok(())
}

fn explain(out: &mut impl Write, ids: &[String]) -> Result<(), Failure> {
    for rule in rules::find(ids)? {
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
    }
    Ok(())
}

fn info(out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        "modern-rust-guidelines {VERSION}, build MSRV {}",
        env!("CARGO_PKG_RUST_VERSION")
    )?;
    writeln!(
        out,
        "{} curated rules from Rust {COVERAGE_FLOOR}, audited through {AUDITED_THROUGH} on {AUDIT_DATE}",
        RULES.len()
    )
}

/// `explain`이 보여 주는 예제를 컴파일하고 실행한다.
#[cfg(test)]
mod examples {
    use std::sync::mpsc;

    mod drop_guard;
    mod sync_view;

    #[test]
    fn drop_guard_rolls_back_only_on_failure() {
        let mut nums = vec![1];
        assert!(drop_guard::push_all(&mut nums, &["2", "x"]).is_err());
        assert_eq!(nums, [1]);
        assert!(drop_guard::push_all(&mut nums, &["2", "3"]).is_ok());
        assert_eq!(nums, [1, 2, 3]);
    }

    #[test]
    fn sync_view_makes_the_owner_sync() {
        const fn assert_sync<T: Sync>() {}
        const { assert_sync::<sync_view::Inbox>() };

        let (sender, receiver) = mpsc::channel();
        let mut inbox = sync_view::Inbox::new(receiver);
        sender.send(7).expect("receiver is alive");
        assert_eq!(inbox.next(), Some(7));
        drop(sender);
        assert_eq!(inbox.next(), None);
    }
}
