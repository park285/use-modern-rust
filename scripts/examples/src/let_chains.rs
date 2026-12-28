pub fn parse_positive_pair(line: &str, require_ordered: bool) -> Option<(u32, u32)> {
    if let Some((left, right)) = line.split_once(':')
        && let Ok(first) = left.trim().parse::<u32>()
        && let Ok(second) = right.trim().parse::<u32>()
        && (!require_ordered || first < second)
    {
        Some((first, second))
    } else {
        None
    }
}
