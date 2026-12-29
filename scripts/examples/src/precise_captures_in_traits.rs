pub trait Names {
    // List `Self` in the trait signature; omit `limit`'s borrow from captures.
    fn lengths<'a>(&'a self, limit: &usize) -> impl Iterator<Item = usize> + use<'a, Self>;
}

impl<T: AsRef<str>> Names for Vec<T> {
    // List every in-scope type/const parameter (`T`) in the impl signature.
    fn lengths<'a>(&'a self, limit: &usize) -> impl Iterator<Item = usize> + use<'a, T> {
        let limit = *limit;
        self.iter().map(|name| name.as_ref().len()).take(limit)
    }
}
