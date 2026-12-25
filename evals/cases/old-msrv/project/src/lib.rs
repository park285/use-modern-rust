use std::collections::HashMap;
use std::sync::Mutex;

static CACHE: Mutex<Option<HashMap<String, u16>>> = Mutex::new(None);

pub fn port(line: &str) -> Option<u16> {
    if let Some(rest) = line.strip_prefix("port") {
        if let Some(index) = rest.find('=') {
            let value = &rest[index + 1..];
            if let Ok(port) = value.trim().parse::<u16>() {
                if port != 0 {
                    return Some(port);
                }
            }
        }
    }
    None
}

pub fn name(value: &str) -> &str {
    match value.strip_prefix("name:") {
        Some(rest) => rest,
        None => value,
    }
}

pub fn is_small(limit: Option<u32>) -> bool {
    match limit {
        None => true,
        Some(limit) => limit < 10,
    }
}

pub fn cached_port(line: &str) -> Option<u16> {
    let mut guard = CACHE.lock().unwrap();
    if guard.is_none() {
        *guard = Some(HashMap::new());
    }
    let cache = guard.as_mut().unwrap();
    if let Some(port) = cache.get(line) {
        return Some(*port);
    }
    let parsed = port(line)?;
    cache.insert(line.to_string(), parsed);
    Some(parsed)
}
