use std::cell::LazyCell;
use std::sync::LazyLock;

static DEFAULT_HOSTS: LazyLock<Vec<&'static str>> = LazyLock::new(|| vec!["127.0.0.1", "::1"]);

pub fn default_hosts() -> &'static [&'static str] {
    &DEFAULT_HOSTS
}

pub fn local_formatted(prefix: &str, count: usize) -> String {
    let summary = LazyCell::new(|| format!("{prefix}:{count}"));
    if count == 0 {
        String::new()
    } else {
        summary.clone()
    }
}
