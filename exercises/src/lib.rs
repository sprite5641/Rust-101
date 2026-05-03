// แบบฝึกหัด Rust 8 ข้อ
//
// วิธีทำ: แทน todo!() ด้วย code ของคุณ แล้วรัน `cargo test`
// ถ้าทุก test ผ่าน = จบ! ถ้าติดให้ดู SOLUTIONS.md ภายหลัง

// ============================================================
// ข้อ 1 - Mutable variable
// บท: 02
// ใบ้: ตัวแปรใน Rust default = immutable ต้องแก้ฟังก์ชันนี้ให้ compile ผ่าน
// ============================================================
pub fn ex01_double() -> i32 {
    let x = 5;
    // TODO: ทำให้ x = x * 2 แล้ว return x
    // (ลองคิดว่าต้องเพิ่ม keyword อะไร)
    todo!("ลบบรรทัดนี้แล้วเขียน code")
}

// ============================================================
// ข้อ 2 - Function signature
// บท: 05
// ใบ้: เขียนฟังก์ชัน max_of ที่รับ i32 สองตัว return ตัวที่มากกว่า
// ============================================================
pub fn ex02_max_of(a: i32, b: i32) -> i32 {
    todo!("return ค่าที่มากกว่า")
}

// ============================================================
// ข้อ 3 - References (borrowing)
// บท: 06
// ใบ้: รับ Vec<i32> โดย "ยืม" (ไม่ใช่เป็นเจ้าของ) แล้ว return ผลรวม
//      อย่าใช้ Vec<i32> เป็น parameter ตรง ๆ — ใช้ &Vec<i32> หรือ &[i32]
// ============================================================
pub fn ex03_sum(nums: &[i32]) -> i32 {
    todo!("คำนวณผลรวมของ nums แล้ว return")
}

// ============================================================
// ข้อ 4 - Struct method
// บท: 08
// ใบ้: เพิ่ม method `area` ใน impl ด้านล่างให้คืนพื้นที่สี่เหลี่ยม
// ============================================================
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    // TODO: เพิ่ม method area(&self) -> f64
    pub fn area(&self) -> f64 {
        todo!("คำนวณ width * height")
    }
}

// ============================================================
// ข้อ 5 - Enum + match
// บท: 09
// ใบ้: เขียน match ให้ครบทุก variant
// ============================================================
pub enum Shape {
    Circle { radius: f64 },
    Square { side: f64 },
    Triangle { base: f64, height: f64 },
}

pub fn ex05_area(shape: &Shape) -> f64 {
    // TODO: ใช้ match กับ shape คำนวณพื้นที่ของแต่ละรูป
    // - Circle: π * r * r  (ใช้ std::f64::consts::PI)
    // - Square: side * side
    // - Triangle: 0.5 * base * height
    todo!("เขียน match")
}

// ============================================================
// ข้อ 6 - Option
// บท: 16
// ใบ้: คืน Some(quotient) ถ้า b != 0, คืน None ถ้า b == 0
// ============================================================
pub fn ex06_safe_divide(a: i32, b: i32) -> Option<i32> {
    todo!("ใช้ if/else คืน Option")
}

// ============================================================
// ข้อ 7 - Result + ? operator
// บท: 16
// ใบ้: parse string เป็น i32 ทั้งสองตัว แล้วบวก
//      ใช้ ? เพื่อ propagate error
// ============================================================
pub fn ex07_add_strings(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    // TODO: parse a และ b ด้วย .parse::<i32>() แล้วบวก
    //       ใช้ ? เพื่อ early-return เมื่อ parse fail
    todo!("ใช้ ? operator")
}

// ============================================================
// ข้อ 8 - Iterator chain
// บท: 14
// ใบ้: รับ &[i32] คืนผลรวมของ "เลขคู่" ที่ "ยกกำลังสอง"
//      ใช้ .iter() .filter() .map() .sum()
// ============================================================
pub fn ex08_sum_even_squares(nums: &[i32]) -> i32 {
    todo!("ใช้ iterator chain: filter -> map -> sum")
}
