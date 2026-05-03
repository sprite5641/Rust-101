// บทนี้รวม errors ที่เจอบ่อยที่สุดในการเขียน Rust พร้อมวิธีอ่านและแก้
//
// Code ใน main() ใช้ได้จริง — ส่วนที่เป็น "ตัวอย่าง error" เก็บใน comment
// เพื่อไม่ให้ block การ compile (จะคัดลอกออกมาทดสอบเองได้)

fn main() {
    println!("=== วิธีอ่าน Rust compiler errors ===\n");

    error_1_borrow_after_move();
    error_2_cannot_borrow_mutable();
    error_3_lifetime_too_short();
    error_4_type_mismatch();
    error_5_missing_trait();
    error_6_unwrap_on_none();
}

// ========================================
// Error #1: borrow after move (E0382)
// ========================================
fn error_1_borrow_after_move() {
    println!("--- 1. Borrow after move ---");

    // ❌ ผิด:
    // let s = String::from("hello");
    // let s2 = s;
    // println!("{}", s);  // error[E0382]: borrow of moved value: `s`
    //
    // วิธีอ่าน:
    //   error[E0382] = code นี้ค้นได้ใน Rust error index
    //   "borrow of moved value" = ใช้ค่าที่ย้ายไปแล้ว
    //   compiler จะชี้ที่ `let s2 = s;` พร้อมบอก "value moved here"
    //
    // ✅ วิธีแก้: clone, ใช้ reference, หรือทำงานเสร็จก่อน move

    let s = String::from("hello");
    let s2 = s.clone(); // clone ก่อน move
    println!("ทั้ง s = {} และ s2 = {}\n", s, s2);
}

// ========================================
// Error #2: cannot borrow as mutable (E0596)
// ========================================
fn error_2_cannot_borrow_mutable() {
    println!("--- 2. Cannot borrow as mutable ---");

    // ❌ ผิด:
    // let v = vec![1, 2, 3];
    // v.push(4);  // error[E0596]: cannot borrow `v` as mutable
    //
    // วิธีอ่าน: compiler จะแนะนำ "consider changing this to be mutable: `mut v`"
    // ✅ วิธีแก้: เพิ่ม mut

    let mut v = vec![1, 2, 3];
    v.push(4);
    println!("vec ที่เพิ่มแล้ว: {:?}\n", v);
}

// ========================================
// Error #3: borrowed value does not live long enough (E0597)
// ========================================
fn error_3_lifetime_too_short() {
    println!("--- 3. Borrowed value does not live long enough ---");

    // ❌ ผิด:
    // let r;
    // {
    //     let x = 5;
    //     r = &x;  // error[E0597]: `x` does not live long enough
    // }
    // println!("{}", r);
    //
    // วิธีอ่าน: compiler ชี้ที่ `let x = 5;` ว่า x หายไปก่อน r ถูกใช้
    // ✅ วิธีแก้: ย้าย x ออกมา scope เดียวกับ r หรือ clone ค่า

    let x = 5;
    let r = &x;
    println!("r = {}\n", r);
}

// ========================================
// Error #4: type mismatch (E0308)
// ========================================
fn error_4_type_mismatch() {
    println!("--- 4. Type mismatch ---");

    // ❌ ผิด:
    // let x: i32 = 5;
    // let y: u32 = x;  // error[E0308]: mismatched types
    //
    // วิธีอ่าน: compiler บอก "expected `u32`, found `i32`"
    // ✅ วิธีแก้: cast ด้วย `as` (ระวัง overflow) หรือใช้ `try_into`

    let x: i32 = 5;
    let y: u32 = x as u32;
    let z: u32 = u32::try_from(x).expect("ค่าติดลบ cast ไม่ได้");
    println!("x={}, y={}, z={}\n", x, y, z);
}

// ========================================
// Error #5: trait bound not satisfied (E0277)
// ========================================
fn error_5_missing_trait() {
    println!("--- 5. Trait bound not satisfied ---");

    // ❌ ผิด:
    // struct Point { x: i32, y: i32 }
    // let p = Point { x: 1, y: 2 };
    // println!("{}", p);  // error[E0277]: `Point` doesn't implement `Display`
    //
    // วิธีอ่าน: compiler บอก "the trait `std::fmt::Display` is not implemented"
    //   พร้อมแนะนำ "consider using `{:?}` instead" สำหรับ Debug
    // ✅ วิธีแก้: derive Debug แล้วใช้ {:?} หรือ implement Display

    #[derive(Debug)]
    #[allow(dead_code)]
    struct Point {
        x: i32,
        y: i32,
    }
    let p = Point { x: 1, y: 2 };
    println!("p = {:?}\n", p);
}

// ========================================
// Error #6: unwrap บน None / panic
// ========================================
fn error_6_unwrap_on_none() {
    println!("--- 6. Unwrap on None (runtime panic) ---");

    // ❌ ผิด: panic ตอน runtime
    // let v: Vec<i32> = vec![];
    // let first = v.first().unwrap();  // panic!
    //
    // ✅ วิธีแก้: ใช้ match, if let, .unwrap_or, หรือ ?

    let v: Vec<i32> = vec![];
    match v.first() {
        Some(x) => println!("ค่าแรก: {}", x),
        None => println!("vec ว่าง — ไม่ panic"),
    }

    let first_or_zero = v.first().copied().unwrap_or(0);
    println!("first_or_zero = {}\n", first_or_zero);
}

// ========================================
// 5 ขั้นตอนเวลาเจอ error ที่ไม่เคยเจอ
// ========================================
//
// 1. อ่านบรรทัดแรกของ error ก่อน (ระบุชื่อ error และ code เช่น E0382)
// 2. ดูที่ ^^^^ หรือ ===== ที่ compiler ชี้ — มักชี้บรรทัดที่ผิด
// 3. อ่าน "help:" — Rust มักแนะนำวิธีแก้พร้อมเลย
// 4. ถ้ายังไม่เข้าใจ รัน `rustc --explain E0382` (ใส่ error code) ดูคำอธิบายยาว
// 5. ค้น Google ด้วย error code ก่อนค้นด้วยข้อความ — เจอคำตอบเร็วกว่ามาก
