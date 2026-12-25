pub trait Names {
    fn lengths<'a>(&'a self, limit: &usize) -> impl Iterator<Item = usize> + use<'a, Self>;
}

impl Names for Vec<String> {
    fn lengths<'a>(&'a self, limit: &usize) -> impl Iterator<Item = usize> + use<'a> {
        self.iter().map(|name| name.len()).take(*limit)
    }
}
