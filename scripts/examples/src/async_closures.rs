pub async fn run_each(items: &[&str], mut step: impl AsyncFnMut(&str)) {
    for item in items {
        step(item).await;
    }
}

pub async fn collect_prefixed(prefix: &str, items: &[&str]) -> Vec<String> {
    let mut out = Vec::with_capacity(items.len());
    // Lends `&mut out` and `prefix` to each returned future without cloning per call.
    run_each(items, async |item| {
        out.push(format!("{prefix}:{item}"));
    })
    .await;
    out
}
