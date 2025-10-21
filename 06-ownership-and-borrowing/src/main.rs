fn main() {
    let s1 = String::from("Hello");
    let s2 = s1;
    // println!("{}", s1); // This will cause a compile-time error

    println!("{}", s2);

    let s3 = String::from("World");
    let len = calculate_length(&s3);

    println!("The length of '{}' is {}.", s3, len);

    // heap allocation
    let mut s4 = String::from("Hello");
    s4.push_str(", world!");
    println!("{}", s4);

    // stack allocation
    let x = 5;
    let y = x;  

    println!("x: {}, y: {}", x, y);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}