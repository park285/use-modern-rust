use std::env;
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

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("modern-rust-guidelines: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut arguments = env::args().skip(1);
    let command = arguments.next().ok_or_else(usage)?;
    let arguments: Vec<String> = arguments.collect();
    match command.as_str() {
        "list" => list(parse_list_options(arguments)?),
        "explain" => explain(&arguments),
        "info" | "--version" | "--help" if !arguments.is_empty() => {
            Err(format!("{command} does not accept arguments"))
        }
        "info" => {
            info();
            Ok(())
        }
        "--version" => {
            println!("{VERSION}");
            Ok(())
        }
        "--help" => {
            println!("{}", usage());
            Ok(())
        }
        _ => Err(format!("unknown command `{command}`\n\n{}", usage())),
    }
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

fn list(options: ListOptions) -> Result<(), String> {
    let mut target = match &options.file_path {
        Some(path) => target::resolve(path)?,
        None => Target::default(),
    };
    target.rust_version = options.rust_version.or(target.rust_version);
    target.edition = options.edition.or(target.edition);
    target.check_edition()?;

    println!("{target}");
    if options.file_path.is_some_and(|path| !path.exists()) {
        println!("Note: the path does not exist yet; check that this is the intended package.");
    }
    match target.rust_version {
        None => println!(
            "Note: no declared MSRV, so rules that depend on it are withheld. Pass --rust-version only when the project or user states it."
        ),
        Some(version) if version < COVERAGE_FLOOR => {
            println!("Note: the list covers features from Rust {COVERAGE_FLOOR}.");
        }
        Some(version) if version.minor() > AUDITED_THROUGH.minor() => println!(
            "Note: the list is audited through Rust {AUDITED_THROUGH}; check newer features in the official docs."
        ),
        Some(_) => {}
    }

    let (available, withheld): (Vec<&Rule>, Vec<&Rule>) = RULES
        .iter()
        .filter(|rule| rule.matches(&options.topics))
        .partition(|rule| rule.is_available(&target));
    for rule in &available {
        println!("{}{}: {}", rule.id, rule.strength(), rule.summary);
    }
    if target.rust_version.is_some() && !withheld.is_empty() {
        let withheld: Vec<String> = withheld
            .iter()
            .map(|rule| format!("{} ({})", rule.id, rule.requirement()))
            .collect();
        println!("Do not use here: {}", withheld.join(", "));
    }
    for section in rules::conventions(&options.topics) {
        println!("{section}");
    }
    Ok(())
}

fn explain(ids: &[String]) -> Result<(), String> {
    for rule in rules::find(ids)? {
        println!(
            "{}{} [{}]: {} {}",
            rule.id,
            rule.strength(),
            rule.requirement(),
            rule.summary,
            rule.guidance
        );
        if let Some(example) = rule.example {
            print!("{example}");
        }
    }
    Ok(())
}

fn info() {
    println!(
        "modern-rust-guidelines {VERSION}, build MSRV {}",
        env!("CARGO_PKG_RUST_VERSION")
    );
    println!(
        "{} curated rules from Rust {COVERAGE_FLOOR}, audited through {AUDITED_THROUGH} on {AUDIT_DATE}",
        RULES.len()
    );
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
