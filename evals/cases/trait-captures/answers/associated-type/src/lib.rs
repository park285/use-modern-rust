use std::iter::{Map, Take};
use std::slice::Iter;

pub trait Names {
    // `impl Iterator + use<'_, Self>` would need Rust 1.87 in a trait.
    type Lengths<'a>: Iterator<Item = usize>
    where
        Self: 'a;

    fn lengths(&self, limit: &usize) -> Self::Lengths<'_>;
}

impl Names for Vec<String> {
    type Lengths<'a> = Take<Map<Iter<'a, String>, fn(&'a String) -> usize>>;

    fn lengths(&self, limit: &usize) -> Self::Lengths<'_> {
        let length: fn(&String) -> usize = String::len;
        self.iter().map(length).take(*limit)
    }
}
