use testing::{add, divide, is_even};

fn main() {
    println!("2 + 3 = {}", add(2, 3));
    println!("10 / 2 = {:?}", divide(10, 2));
    println!("10 / 0 = {:?}", divide(10, 0));
    println!("4 is even? {}", is_even(4));

    println!("\nลองรันคำสั่งเหล่านี้:");
    println!("  cargo test           - รันทุก tests");
    println!("  cargo test add       - รันเฉพาะ tests ที่ชื่อมีคำว่า add");
    println!("  cargo test -- --ignored  - รัน tests ที่ #[ignore] ไว้");
}
