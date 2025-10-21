fn main() {
    let owned_string: String = String::from("Hello, world!");
    let borrowed_string: &str = &owned_string;

    let mut owned_string2: String = String::from("Goodbye, world!");
    owned_string2.push_str(" See you later.");
    let borrowed_string2: &str = &owned_string2;

    println!("Owned String: {}", owned_string);
    println!("Borrowed String: {}", borrowed_string);

    println!("Modified Owned String 2: {}", owned_string2);
    println!("Borrowed String 2: {}", borrowed_string2);
}
