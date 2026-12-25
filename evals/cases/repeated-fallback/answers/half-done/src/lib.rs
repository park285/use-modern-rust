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
    let action = |prefix, action: fn(u32) -> Action| {
        let id = line.strip_prefix(prefix)?.trim().parse().ok()?;
        (id != 0).then(|| action(id))
    };
    action("open ", Action::Open)
        .or_else(|| action("close ", Action::Close))
        .unwrap_or(Action::Ignore)
}

pub fn resolve(event: &Event<'_>, keys: &HashMap<String, u32>) -> Action {
    match event {
        Event::Key(name) => keys.get(*name).copied().map(Action::Open),
        Event::Text(text) => text.parse().ok().map(Action::Close),
        Event::Tick => None,
    }
    .unwrap_or(Action::Ignore)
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
