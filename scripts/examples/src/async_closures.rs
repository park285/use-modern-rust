pub async fn run_twice(mut step: impl AsyncFnMut(&mut Vec<u8>)) -> Vec<u8> {
    let mut log = Vec::new();
    step(&mut log).await;
    step(&mut log).await;
    log
}

pub async fn append_tag(tag: u8) -> Vec<u8> {
    run_twice(async |log| {
        log.push(tag);
    })
    .await
}
