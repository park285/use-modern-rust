pub trait Names {
    fn lengths(&self, limit: &usize) -> impl Iterator<Item = usize> + '_;
}

impl Names for Vec<String> {
    fn lengths(&self, limit: &usize) -> impl Iterator<Item = usize> + '_ {
        self.iter().map(|name| name.len()).take(*limit)
    }
}
