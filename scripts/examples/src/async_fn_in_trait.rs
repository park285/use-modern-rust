trait Counter {
    async fn next_value(&mut self) -> u32;
}

struct Seq(u32);

impl Counter for Seq {
    async fn next_value(&mut self) -> u32 {
        let current = self.0;
        self.0 += 1;
        current
    }
}

pub async fn take_two(start: u32) -> (u32, u32) {
    let mut seq = Seq(start);
    (seq.next_value().await, seq.next_value().await)
}
