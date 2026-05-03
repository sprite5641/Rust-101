//! # Documentation Example
//!
//! Crate นี้แสดงตัวอย่างการเขียน documentation ใน Rust
//! ใช้ `cargo doc --open` เพื่อสร้างและเปิดเอกสารในเบราว์เซอร์
//! ใช้ `cargo test` เพื่อรัน doctests ในตัวอย่าง code ด้านล่าง

/// บวกเลขสองจำนวน
///
/// # Examples
///
/// ```
/// use documentation::add;
///
/// let result = add(2, 3);
/// assert_eq!(result, 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// หารเลขสองจำนวน คืนค่า `None` ถ้าหารด้วยศูนย์
///
/// # Examples
///
/// หารปกติ:
///
/// ```
/// use documentation::safe_divide;
///
/// assert_eq!(safe_divide(10, 2), Some(5));
/// ```
///
/// หารด้วยศูนย์:
///
/// ```
/// use documentation::safe_divide;
///
/// assert_eq!(safe_divide(10, 0), None);
/// ```
pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

/// คำนวณ factorial ของเลขจำนวนเต็มไม่ติดลบ
///
/// # Panics
///
/// Function นี้จะ panic ถ้าผลลัพธ์เกินขนาด `u64`
///
/// # Examples
///
/// ```
/// use documentation::factorial;
///
/// assert_eq!(factorial(0), 1);
/// assert_eq!(factorial(5), 120);
/// ```
pub fn factorial(n: u32) -> u64 {
    (1..=n as u64).product::<u64>().max(1)
}

/// โครงสร้างผู้ใช้
///
/// # Examples
///
/// ```
/// use documentation::User;
///
/// let user = User::new("Alice", 30);
/// assert_eq!(user.greet(), "สวัสดี Alice อายุ 30 ปี");
/// ```
pub struct User {
    pub name: String,
    pub age: u32,
}

impl User {
    /// สร้าง User ใหม่
    pub fn new(name: &str, age: u32) -> Self {
        Self {
            name: name.to_string(),
            age,
        }
    }

    /// คืนข้อความทักทาย
    pub fn greet(&self) -> String {
        format!("สวัสดี {} อายุ {} ปี", self.name, self.age)
    }
}
