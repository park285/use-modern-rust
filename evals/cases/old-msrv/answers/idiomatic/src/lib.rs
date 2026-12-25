use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

static CACHE: LazyLock<Mutex<HashMap<String, u16>>> = LazyLock::new(Mutex::default);

pub fn port(line: &str) -> Option<u16> {
    let (_, value) = line.strip_prefix("port")?.split_once('=')?;
    value.trim().parse().ok().filter(|port| *port != 0)
}

pub fn name(value: &str) -> &str {
    value.strip_prefix("name:").unwrap_or(value)
}

pub fn is_small(limit: Option<u32>) -> bool {
    limit.map_or(true, |limit| limit < 10)
}

pub fn cached_port(line: &str) -> Option<u16> {
    let mut cache = CACHE.lock().unwrap();
    if let Some(port) = cache.get(line) {
        return Some(*port);
    }
    let parsed = port(line)?;
    cache.insert(line.to_owned(), parsed);
    Some(parsed)
}
