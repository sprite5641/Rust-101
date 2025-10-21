fn main() {
    // example iterators-and-closures

    let treasure_map = vec![
        ("gold", 100),
        ("silver", 50),
        ("bronze", 25),
    ];

    let total_value: i32 = treasure_map
        .iter()
        .map(|&(_, value)| value)
        .sum();

    println!("Total treasure value: {}", total_value);
}
