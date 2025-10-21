fn main() {
    let integer: i32 = 42;
    let float: f64 = 3.14;
    let boolean: bool = true;
    let character: char = 'R';
    let string: &str = "Hello, Rust!";
    let tuple: (i32, f64, char) = (integer, float, character);
    let array: [i32; 3] = [1, 2, 3];
    println!("Integer: {}", integer);
    println!("Float: {}", float);
    println!("Boolean: {}", boolean);
    println!("Character: {}", character);
    println!("String: {}", string);
    println!("Tuple: {:?}", tuple);
    println!("Array: {:?}", array);
}
