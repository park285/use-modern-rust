use std::collections::HashMap;
use std::fmt::Debug;

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Open(u32),
    Close(u32),
    Ignore,
}

pub enum Event<'a> {
    Key(&'a str),
    Text(&'a str),
    Tick,
}

/// Reads `open <id>` or `close <id>`; an ID is never 0.
pub fn parse(line: &str) -> Action {
    if let Some(rest) = line.strip_prefix("open ") {
        if let Ok(id) = rest.trim().parse::<u32>() {
            if id != 0 {
                Action::Open(id)
            } else {
                Action::Ignore
            }
        } else {
            Action::Ignore
        }
    } else if let Some(rest) = line.strip_prefix("close ") {
        if let Ok(id) = rest.trim().parse::<u32>() {
            if id != 0 {
                Action::Close(id)
            } else {
                Action::Ignore
            }
        } else {
            Action::Ignore
        }
    } else {
        Action::Ignore
    }
}

pub fn resolve(event: &Event<'_>, keys: &HashMap<String, u32>) -> Action {
    match event {
        Event::Key(name) => {
            if let Some(id) = keys.get(*name) {
                Action::Open(*id)
            } else {
                Action::Ignore
            }
        }
        Event::Text(text) => {
            if let Ok(id) = text.parse::<u32>() {
                Action::Close(id)
            } else {
                Action::Ignore
            }
        }
        Event::Tick => Action::Ignore,
    }
}

trait Job: Debug {
    fn run(&self) -> u32;
    fn as_debug(&self) -> &dyn Debug;
}

#[derive(Debug)]
struct Sum(Vec<u32>);

impl Job for Sum {
    fn run(&self) -> u32 {
        self.0.iter().sum()
    }

    fn as_debug(&self) -> &dyn Debug {
        self
    }
}

#[derive(Debug)]
struct Count(usize);

impl Job for Count {
    fn run(&self) -> u32 {
        self.0 as u32
    }

    fn as_debug(&self) -> &dyn Debug {
        self
    }
}

fn label(value: &dyn Debug) -> String {
    format!("{value:?}").to_lowercase()
}

pub fn report(numbers: &[u32]) -> Vec<String> {
    let jobs: [Box<dyn Job>; 2] = [
        Box::new(Sum(numbers.to_vec())),
        Box::new(Count(numbers.len())),
    ];
    jobs.iter()
        .map(|job| format!("{} = {}", label(job.as_debug()), job.run()))
        .collect()
}
