fn main() {
    let values: Vec<u32> = std::env::args().filter_map(|value| value.parse().ok()).collect();
    println!("{}", shipper::first(&values));
}
