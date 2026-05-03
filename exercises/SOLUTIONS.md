# Solutions

⚠️ ลองคิดเองก่อน! การคิดเองคือทักษะที่สำคัญที่สุดในการเรียน Rust

---

## ข้อ 1 - Mutable variable

```rust
pub fn ex01_double() -> i32 {
    let mut x = 5;
    x = x * 2;
    x
}
```

หมายเหตุ: เพิ่ม `mut` เพื่อให้แก้ไข x ได้ บรรทัดสุดท้ายไม่มี `;` = expression ที่จะถูก return

---

## ข้อ 2 - Function signature

```rust
pub fn ex02_max_of(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}
```

หรือใช้ `.max()` ของ stdlib: `a.max(b)`

---

## ข้อ 3 - Sum with reference

```rust
pub fn ex03_sum(nums: &[i32]) -> i32 {
    nums.iter().sum()
}
```

หรือใช้ for loop:

```rust
let mut total = 0;
for n in nums {
    total += n;
}
total
```

`&[i32]` ดีกว่า `&Vec<i32>` เพราะรองรับทั้ง Vec และ array

---

## ข้อ 4 - Struct method

```rust
pub fn area(&self) -> f64 {
    self.width * self.height
}
```

---

## ข้อ 5 - Enum match

```rust
pub fn ex05_area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        Shape::Square { side } => side * side,
        Shape::Triangle { base, height } => 0.5 * base * height,
    }
}
```

---

## ข้อ 6 - Option

```rust
pub fn ex06_safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}
```

---

## ข้อ 7 - Result + ?

```rust
pub fn ex07_add_strings(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    let a: i32 = a.parse()?;
    let b: i32 = b.parse()?;
    Ok(a + b)
}
```

`?` คือทางลัดของ:

```rust
let a = match a.parse::<i32>() {
    Ok(v) => v,
    Err(e) => return Err(e),
};
```

---

## ข้อ 8 - Iterator chain

```rust
pub fn ex08_sum_even_squares(nums: &[i32]) -> i32 {
    nums.iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * n)
        .sum()
}
```

อ่านได้ว่า: "เริ่มจาก nums → กรองเฉพาะคู่ → ยกกำลังสอง → รวม"

iterator แบบนี้ Rust optimize ให้เร็วเท่า for loop เลย — เป็นจุดเด่นของภาษานี้
