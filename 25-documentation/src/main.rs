use documentation::{User, add, factorial, safe_divide};

fn main() {
    println!("add(2, 3) = {}", add(2, 3));
    println!("safe_divide(10, 2) = {:?}", safe_divide(10, 2));
    println!("safe_divide(10, 0) = {:?}", safe_divide(10, 0));
    println!("factorial(5) = {}", factorial(5));

    let user = User::new("Alice", 30);
    println!("{}", user.greet());

    println!("\nลองรันคำสั่งเหล่านี้:");
    println!("  cargo doc --open  - สร้างเอกสารและเปิดในเบราว์เซอร์");
    println!("  cargo test        - รัน doctests ในตัวอย่าง code");
}
