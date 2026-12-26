use std::cmp::min;

pub fn get_remaining(limit: usize, used: usize) -> usize {
    limit - min(used, limit)
}
