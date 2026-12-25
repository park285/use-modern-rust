pub trait Names {
    fn lengths(&self, limit: &usize) -> impl Iterator<Item = usize>;
}

impl Names for Vec<String> {
    fn lengths(&self, limit: &usize) -> impl Iterator<Item = usize> {
        self.iter().map(|name| name.len()).take(*limit)
    }
}
