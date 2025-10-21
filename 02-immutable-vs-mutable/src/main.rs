fn main() {
    let mutable_number = 10;
    println!("Before mutation: {}", mutable_number);
    let mut mutable_number = mutable_number; // Make it mutable
    mutable_number += 5;
    println!("After mutation: {}", mutable_number);
}
