use std::cmp;

pub fn get_remaining(limit: usize, used: usize) -> usize {
    limit - cmp::min(used, limit)
}
