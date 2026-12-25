Callers of Names::lengths in src/lib.rs cannot drop the `limit` they passed in while they still use the returned iterator. Fix that without changing the parameters of the method.
