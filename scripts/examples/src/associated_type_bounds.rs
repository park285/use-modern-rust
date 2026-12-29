use std::fmt::Display;

pub fn format_all(items: impl IntoIterator<Item: Display>) -> Vec<String> {
    items.into_iter().map(|item| item.to_string()).collect()
}

pub fn non_empty_lines(text: &str) -> impl Iterator<Item: Display> + '_ {
    text.lines().filter(|line| !line.is_empty())
}
