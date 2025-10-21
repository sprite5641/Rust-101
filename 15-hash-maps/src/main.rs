fn main() {
    let mut scores = std::collections::HashMap::new();
    scores.insert("Alice", 10);
    scores.insert("Bob", 20);

    for (name, score) in &scores {
        println!("{}: {}", name, score);
    }
}
