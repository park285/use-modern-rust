use std::cell::OnceCell;
use std::sync::OnceLock;

static INSTANCE_ID: OnceLock<String> = OnceLock::new();

pub fn init_instance_id(id: String) -> Result<(), String> {
    INSTANCE_ID.set(id)
}

pub fn instance_id() -> Option<&'static str> {
    INSTANCE_ID.get().map(String::as_str)
}

pub struct CachedLen {
    source: String,
    char_count: OnceCell<usize>,
}

impl CachedLen {
    pub fn new(source: String) -> Self {
        Self {
            source,
            char_count: OnceCell::new(),
        }
    }

    pub fn char_count(&self) -> usize {
        *self.char_count.get_or_init(|| self.source.chars().count())
    }
}
