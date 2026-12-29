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

pub fn pop_while_above(stack: &mut Vec<u32>, floor: u32) -> usize {
    let mut removed = 0;
    while let Some(&top) = stack.last()
        && top > floor
    {
        stack.pop();
        removed += 1;
    }
    removed
}
