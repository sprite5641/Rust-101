# Rust 101 - เรียนรู้ Rust แบบง่ายๆ

คู่มือนี้จะพาคุณเรียนรู้พื้นฐาน Rust ตั้งแต่ศูนย์จนถึงระดับกลาง เรียงลำดับจากง่ายไปยากทีละขั้น

## ก่อนเริ่ม

ยังไม่ได้ติดตั้ง Rust? อ่าน **[SETUP.md](SETUP.md)** ก่อน — มีขั้นตอน install Rust, ตั้งค่า VS Code + rust-analyzer, และคำสั่ง cargo ที่ใช้บ่อย

## สารบัญ

- [01 - Hello World](#01---hello-world)
- [02 - Immutable vs Mutable](#02---immutable-vs-mutable)
- [03 - Data Types](#03---data-types)
- [04 - Control Flow](#04---control-flow)
- [05 - Function](#05---function)
- [06 - Ownership and Borrowing](#06---ownership-and-borrowing)
- [07 - Lifetimes](#07---lifetimes)
- [08 - Structs](#08---structs)
- [09 - Enums](#09---enums)
- [10 - Traits and Generics](#10---traits-and-generics)
- [11 - String vs Borrowed String](#11---string-vs-borrowed-string)
- [12 - Loops](#12---loops)
- [13 - Vectors](#13---vectors)
- [14 - Iterators and Closures](#14---iterators-and-closures)
- [15 - Hash Maps](#15---hash-maps)
- [16 - Error Handling](#16---error-handling)
- [17 - Smart Pointers](#17---smart-pointers)
- [18 - Trait as Type](#18---trait-as-type)
- [19 - Threading](#19---threading)
- [20 - Channels](#20---channels)
- [21 - Tokio and Async](#21---tokio-and-async)
- [22 - Modules and Crates](#22---modules-and-crates)
- [23 - Macros](#23---macros)
- [24 - Testing](#24---testing)
- [25 - Documentation and Doctests](#25---documentation-and-doctests)
- [26 - Common Crates](#26---common-crates)
- [27 - CLI Project (Todo App)](#27---cli-project-todo-app)
- [28 - Reading Compiler Errors](#28---reading-compiler-errors)
- [29 - Common Patterns and Idioms](#29---common-patterns-and-idioms)
- [30 - File I/O and Environment](#30---file-io-and-environment)
- [31 - Logging with tracing](#31---logging-with-tracing)

หลังอ่านครบ:
- ทำ [แบบฝึกหัดใน `exercises/`](exercises/README.md) — ฝึกเขียนเองด้วยโจทย์ 8 ข้อ
- ดู [Project Ideas](#project-ideas) — โปรเจคต่อยอดเรียงจากง่ายไปยาก

---

## 01 - Hello World

**เรื่องอะไร:** โปรแกรม Rust แรกของเรา

ในบทนี้เราจะได้เรียนรู้:
- โครงสร้างพื้นฐานของโปรแกรม Rust
- ฟังก์ชัน `main()` ที่เป็นจุดเริ่มต้นของโปรแกรม
- การใช้ `println!` macro สำหรับแสดงข้อความออกหน้าจอ

```rust
fn main() {
    println!("Hello, world!");
}
```

**จำไว้นะ:**
- ทุกโปรแกรม Rust จะเริ่มต้นที่ฟังก์ชัน `main()` เสมอ
- `println!` มีเครื่องหมาย `!` เพราะมันเป็น macro
- รันโปรแกรมด้วยคำสั่ง `cargo run`

---

## 02 - Immutable vs Mutable

**เรื่องอะไร:** ตัวแปรที่เปลี่ยนค่าได้กับเปลี่ยนไม่ได้

ในบทนี้เราจะได้เรียนรู้:
- ตัวแปรใน Rust จะเปลี่ยนค่าไม่ได้ (immutable) โดยปกติ
- ถ้าอยากให้เปลี่ยนค่าได้ ต้องใส่ `mut` ข้างหน้า
- ทำไม Rust ถึงออกแบบแบบนี้ (เพื่อความปลอดภัย)

```rust
fn main() {
    let mutable_number = 10;  // immutable
    println!("Before mutation: {}", mutable_number);

    let mut mutable_number = mutable_number;  // ทำให้เป็น mutable
    mutable_number += 5;
    println!("After mutation: {}", mutable_number);
}
```

**จำไว้นะ:**
- ถ้าไม่ใส่ `mut` ตัวแปรจะเปลี่ยนค่าไม่ได้
- การบังคับให้ระบุ `mut` ช่วยป้องกันเราเปลี่ยนค่าโดยไม่ตั้งใจ
- Rust แนะนำให้ใช้ immutable เท่าที่ทำได้

---

## 03 - Data Types

**เรื่องอะไร:** ชนิดข้อมูลต่างๆ ใน Rust

ในบทนี้เราจะได้เรียนรู้:
- ชนิดข้อมูลพื้นฐาน: เลขจำนวนเต็ม, เลขทศนิยม, true/false, ตัวอักษร
- ชนิดข้อมูลแบบรวมกัน: tuple กับ array
- การบอก Rust ว่าเราใช้ชนิดข้อมูลอะไร

**ชนิดข้อมูลที่มี:**
- **เลขจำนวนเต็ม:** `i8`, `i16`, `i32`, `i64`, `i128`, `isize` (มีติดลบได้) และ `u8`, `u16`, `u32`, `u64`, `u128`, `usize` (บวกอย่างเดียว)
- **เลขทศนิยม:** `f32`, `f64`
- **Boolean:** `bool` (true/false)
- **ตัวอักษร:** `char` (รองรับ Unicode)
- **Tuple:** `(i32, f64, char)` (รวมหลายชนิดเข้าด้วยกัน)
- **Array:** `[i32; 5]` (เก็บ i32 จำนวน 5 ตัว)

**จำไว้นะ:**
- Rust ต้องรู้ชนิดข้อมูลตอน compile ทุกครั้ง
- ส่วนใหญ่ Compiler จะเดาชนิดข้อมูลให้เราได้เอง
- Array จะมีขนาดคงที่ เพิ่มลดไม่ได้

---

## 04 - Control Flow

**เรื่องอะไร:** การควบคุมทิศทางการทำงานของโปรแกรม

ในบทนี้เราจะได้เรียนรู้:
- การใช้ `if`, `else if`, `else` ตามปกติ
- `if` ใน Rust สามารถส่งค่ากลับได้ด้วย (ไม่เหมือนภาษาอื่น)
- การใช้ `match` ในการเลือกแบบหลายเงื่อนไข

```rust
fn main() {
    let number = 6;

    if number % 2 == 0 {
        println!("even");
    } else {
        println!("odd");
    }

    // if เป็น expression ได้
    let result = if number > 5 { "big" } else { "small" };
}
```

**จำไว้นะ:**
- เงื่อนไขใน `if` ต้องเป็น `bool` เท่านั้น (ไม่เหมือน JavaScript ที่เอาอะไรก็ได้)
- `match` ต้องครอบคลุมทุกกรณีไม่งั้น compile ไม่ผ่าน
- Rust ไม่มี `switch` ให้ใช้ `match` แทน (ซึ่งทรงพลังกว่าเยอะ)

---

## 05 - Function

**เรื่องอะไร:** การสร้างและใช้งานฟังก์ชัน

ในบทนี้เราจะได้เรียนรู้:
- การประกาศฟังก์ชันด้วยคำว่า `fn`
- พารามิเตอร์และค่าที่ส่งกลับมา
- ความแตกต่างระหว่าง statements กับ expressions

```rust
fn main() {
    let result = add(5, 3);
    println!("5 + 3 = {}", result);
}

fn add(a: i32, b: i32) -> i32 {
    a + b  // expression ไม่มี semicolon
}
```

**จำไว้นะ:**
- ต้องระบุชนิดข้อมูลของพารามิเตอร์ทุกตัวเสมอ
- ใช้ `->` เพื่อบอกชนิดข้อมูลที่จะ return
- บรรทัดสุดท้ายที่ไม่มี semicolon จะเป็นค่าที่ return กลับไป (ไม่ต้องเขียน `return`)

---

## 06 - Ownership and Borrowing

**เรื่องอะไร:** จุดเด่นหลักของ Rust ที่ทำให้ปลอดภัยจาก memory bugs

ในบทนี้เราจะได้เรียนรู้:
- กฎของ ownership: แต่ละค่ามีเจ้าของได้คนเดียว
- การย้าย ownership (move)
- การยืม (borrowing) ด้วย references (`&`)
- ความแตกต่างระหว่าง stack กับ heap

```rust
fn main() {
    let s1 = String::from("Hello");
    let s2 = s1;  // s1 ถูก move ไปที่ s2
    // println!("{}", s1);  // Error! s1 ใช้ไม่ได้แล้ว

    let s3 = String::from("World");
    let len = calculate_length(&s3);  // ยืม s3 ไปใช้ชั่วคราว
    println!("The length of '{}' is {}.", s3, len);  // s3 ยังใช้ได้ปกติ
}

fn calculate_length(s: &String) -> usize {
    s.len()
}
```

**จำไว้นะ:**
- Ownership ช่วยป้องกัน memory leaks และ dangling pointers
- Borrowing ให้เราเข้าถึงข้อมูลได้โดยไม่ต้องโอนความเป็นเจ้าของ
- ข้อมูลบน stack อย่าง `i32` จะ copy ได้ ไม่มีเรื่อง move

---

## 07 - Lifetimes

**เรื่องอะไร:** การบอกอายุการใช้งานของ references

ในบทนี้เราจะได้เรียนรู้:
- Lifetimes ช่วยให้ Rust รู้ว่า references จะอยู่ได้นานแค่ไหน
- การใช้ lifetime parameters (`'a`, `'b`)
- การป้องกัน dangling references (อ้างอิงไปที่ข้อมูลที่ถูกลบไปแล้ว)

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

**จำไว้นะ:**
- Lifetimes ไม่ได้เปลี่ยนอายุของข้อมูล แค่อธิบายความสัมพันธ์ระหว่าง references
- ส่วนใหญ่ Compiler จะเดา lifetimes ให้เราได้เอง
- ต้องระบุ lifetimes เองก็ต่อเมื่อ Compiler เดาไม่ออก

---

## 08 - Structs

**เรื่องอะไร:** การสร้างชนิดข้อมูลของเราเอง

ในบทนี้เราจะได้เรียนรู้:
- การประกาศ struct เพื่อจัดกลุ่มข้อมูลที่เกี่ยวข้องกัน
- การสร้าง instances ของ struct
- การเพิ่ม methods ด้วย `impl` block

```rust
struct User {
    username: String,
    email: String,
    active: bool,
}

impl User {
    fn new(username: String, email: String) -> Self {
        User {
            username,
            email,
            active: true,
        }
    }

    fn deactivate(&mut self) {
        self.active = false;
    }
}
```

**จำไว้นะ:**
- Structs ใช้รวบรวมข้อมูลที่เกี่ยวข้องกันไว้ด้วยกัน
- Methods ใช้ `&self` (อ่านอย่างเดียว), `&mut self` (แก้ไขได้), หรือ `self` (เอา ownership ไป)
- Associated functions ไม่มี `self` เช่น `new()` ใช้สร้าง instance

---

## 09 - Enums

**เรื่องอะไร:** ชนิดข้อมูลที่มีได้หลายรูปแบบ

ในบทนี้เราจะได้เรียนรู้:
- การสร้าง enums เพื่อแทนค่าที่เป็นไปได้หลายแบบ
- การใช้ `match` กับ enums
- `Option<T>` และ `Result<T, E>` ที่สำคัญมากใน Rust

```rust
enum Status {
    Active,
    Inactive,
    Pending,
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn main() {
    let msg = Message::Write(String::from("Hello"));

    match msg {
        Message::Quit => println!("Quit"),
        Message::Move { x, y } => println!("Move to ({}, {})", x, y),
        Message::Write(text) => println!("Text: {}", text),
    }
}
```

**จำไว้นะ:**
- แต่ละ variant ของ enum สามารถเก็บข้อมูลได้ด้วย
- `Option<T>` ใช้แทนค่าที่อาจจะมีหรือไม่มี (ไม่ใช้ `null` เหมือนภาษาอื่น)
- `Result<T, E>` ใช้จัดการ errors อย่างปลอดภัย

---

## 10 - Traits and Generics

**เรื่องอะไร:** การเขียนโค้ดที่ใช้ได้กับหลายชนิดข้อมูล

ในบทนี้เราจะได้เรียนรู้:
- Generics ทำให้เขียนโค้ดที่รองรับหลายชนิดข้อมูลได้
- Traits กำหนดพฤติกรรมที่ใช้ร่วมกัน
- Trait bounds เพื่อจำกัดว่า generics ต้องทำอะไรได้บ้าง

```rust
struct Inventory<T> {
    items: Vec<T>,
}

impl<T> Inventory<T> {
    fn new() -> Self {
        Inventory { items: Vec::new() }
    }

    fn add_item(&mut self, item: T) {
        self.items.push(item);
    }
}

fn describe_inventory<T: std::fmt::Debug>(inventory: &Inventory<T>) {
    println!("Inventory contains: {:?}", inventory.items);
}
```

**จำไว้นะ:**
- Generics ช่วยลดโค้ดซ้ำซ้อน
- Traits คล้ายๆ interfaces ในภาษาอื่น
- Standard traits ที่ควรรู้จัก: `Debug`, `Clone`, `Copy`, `Display`

---

## 11 - String vs Borrowed String

**เรื่องอะไร:** ความแตกต่างระหว่าง `String` กับ `&str`

ในบทนี้เราจะได้เรียนรู้:
- `String` เป็น owned text ที่ขยายขนาดได้
- `&str` เป็น borrowed string slice
- ควรใช้แบบไหนเมื่อไหร่

```rust
fn main() {
    let s1: String = String::from("Hello");  // owned
    let s2: &str = "World";                   // string literal
    let s3: &str = &s1;                       // borrowed slice

    print_str(s2);
    print_str(&s1);  // แปลง String เป็น &str ได้
}

fn print_str(s: &str) {
    println!("{}", s);
}
```

**จำไว้นะ:**
- `String` เก็บข้อมูลบน heap เปลี่ยนแปลงและขยายได้
- `&str` เป็น reference ไปยังข้อมูล string ที่อยู่ที่อื่น
- String literals (ข้อความในโค้ด) จะเป็นชนิด `&str` และมี lifetime `'static`

---

## 12 - Loops

**เรื่องอะไร:** การวนซ้ำหลายแบบ

ในบทนี้เราจะได้เรียนรู้:
- `loop` - วนซ้ำไม่จำกัด
- `while` - วนซ้ำตามเงื่อนไข
- `for` - วนซ้ำผ่าน iterator
- `break` และ `continue`

```rust
fn main() {
    // loop
    let mut count = 0;
    loop {
        count += 1;
        if count == 5 {
            break;
        }
    }

    // while
    let mut n = 3;
    while n > 0 {
        println!("{}", n);
        n -= 1;
    }

    // for
    for i in 0..5 {
        println!("{}", i);
    }

    let arr = [10, 20, 30];
    for element in arr.iter() {
        println!("{}", element);
    }
}
```

**จำไว้นะ:**
- `loop` สามารถ return ค่าออกมาได้จาก `break`
- `for` loop ปลอดภัยกว่าการใช้ index เอง
- Ranges: `0..5` (ไม่รวม 5), `0..=5` (รวม 5 ด้วย)

---

## 13 - Vectors

**เรื่องอะไร:** Array ที่เพิ่มลดขนาดได้

ในบทนี้เราจะได้เรียนรู้:
- `Vec<T>` คือ collection ที่เก็บข้อมูลชนิดเดียวกันหลายตัว
- การสร้าง, เพิ่ม, เข้าถึง และแก้ไข vectors
- การวนซ้ำผ่าน vectors

```rust
fn main() {
    // สร้าง vector
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // หรือใช้ macro สะดวกกว่า
    let v2 = vec![1, 2, 3, 4, 5];

    // เข้าถึงข้อมูล
    let third = &v2[2];
    println!("Third element: {}", third);

    // เข้าถึงแบบปลอดภัย (ไม่ panic ถ้าไม่มี)
    match v2.get(2) {
        Some(third) => println!("Third element: {}", third),
        None => println!("No third element"),
    }

    // วนซ้ำ
    for i in &v2 {
        println!("{}", i);
    }
}
```

**จำไว้นะ:**
- Vectors เก็บข้อมูลบน heap
- ห้ามเพิ่มข้อมูลในขณะที่มี immutable borrow อยู่
- ใช้ `get()` เพื่อเข้าถึงแบบปลอดภัย (จะได้ `Option` กลับมา)

---

## 14 - Iterators and Closures

**เรื่องอะไร:** การประมวลผลข้อมูลแบบ functional

ในบทนี้เราจะได้เรียนรู้:
- Closures คือ anonymous functions ที่จับตัวแปรรอบข้างได้
- Iterators สำหรับวนซ้ำผ่านข้อมูล
- Iterator methods ที่มีประโยชน์: `map`, `filter`, `fold`

```rust
fn main() {
    // Closure
    let add_one = |x| x + 1;
    println!("{}", add_one(5));

    let v = vec![1, 2, 3, 4, 5];

    // Iterator methods
    let sum: i32 = v.iter().sum();

    let doubled: Vec<i32> = v.iter()
        .map(|x| x * 2)
        .collect();

    let evens: Vec<&i32> = v.iter()
        .filter(|x| *x % 2 == 0)
        .collect();
}
```

**จำไว้นะ:**
- Closures สามารถจับตัวแปรจาก scope รอบข้างได้
- Iterators เป็น lazy คือจะประมวลผลตอนที่ใช้งานจริงๆ
- Iterator methods มี zero-cost abstractions (ไม่ช้ากว่า loop ธรรมดา)

---

## 15 - Hash Maps

**เรื่องอะไร:** การเก็บข้อมูลแบบ key-value

ในบทนี้เราจะได้เรียนรู้:
- `HashMap<K, V>` สำหรับเก็บข้อมูลแบบ key-value pairs
- การเพิ่ม, เข้าถึง และอัพเดทข้อมูล
- การวนซ้ำผ่าน hash maps

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Red"), 50);

    // เข้าถึงข้อมูล
    let team_name = String::from("Blue");
    let score = scores.get(&team_name);

    // วนซ้ำ
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }

    // เพิ่มก็ต่อเมื่อยังไม่มี key นี้
    scores.entry(String::from("Yellow")).or_insert(50);
}
```

**จำไว้นะ:**
- Keys ต้องมี traits `Eq` และ `Hash`
- `get()` จะคืน `Option<&V>` กลับมา
- `entry()` API มีประโยชน์มากสำหรับการอัพเดทแบบมีเงื่อนไข

---

## 16 - Error Handling

**เรื่องอะไร:** การจัดการข้อผิดพลาดอย่างปลอดภัย

ในบทนี้เราจะได้เรียนรู้:
- `Result<T, E>` สำหรับ errors ที่กู้คืนได้
- `panic!` สำหรับ errors ที่กู้คืนไม่ได้
- `?` operator สำหรับส่งต่อ error
- `unwrap()` และ `expect()` สำหรับจัดการ Result

```rust
fn main() {
    let result = divide(10, 0);
    match result {
        Ok(value) => println!("Result: {}", value),
        Err(e) => println!("Error: {}", e),
    }

    // ใช้ ? operator
    if let Err(e) = process() {
        println!("Error: {}", e);
    }
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("หารด้วยศูนย์ไม่ได้นะ"))
    } else {
        Ok(a / b)
    }
}

fn process() -> Result<(), String> {
    let result = divide(10, 2)?;  // ถ้า error จะส่งต่อไปเลย
    println!("Result: {}", result);
    Ok(())
}
```

**จำไว้นะ:**
- Rust ไม่มี exceptions ใช้ `Result` แทน
- `?` operator ทำให้การจัดการ error สั้นลงเยอะ
- `unwrap()` จะ panic ถ้าเป็น `Err` ใช้อย่างระวัง

---

## 17 - Smart Pointers

**เรื่องอะไร:** Pointers ที่มี metadata และความสามารถพิเศษ

ในบทนี้เราจะได้เรียนรู้:
- `Box<T>` - heap allocation
- `Rc<T>` - reference counting สำหรับหลายเจ้าของ
- `RefCell<T>` - interior mutability
- `Arc<T>` - atomic reference counting สำหรับ threading

```rust
use std::rc::Rc;
use std::cell::RefCell;

fn main() {
    // Box - เก็บข้อมูลบน heap
    let b = Box::new(5);
    println!("b = {}", b);

    // Rc - มีหลายเจ้าของได้
    let data = Rc::new(vec![1, 2, 3]);
    let data2 = Rc::clone(&data);
    println!("Reference count: {}", Rc::strong_count(&data));

    // RefCell - แก้ไขได้ภายในแม้จะเป็น immutable
    let value = RefCell::new(5);
    *value.borrow_mut() += 1;
}
```

**จำไว้นะ:**
- `Box` ใช้เก็บข้อมูลบน heap
- `Rc` ไม่ thread-safe ถ้าใช้กับ threading ให้ใช้ `Arc` แทน
- `RefCell` จะเช็ค borrowing rules ตอน runtime แทน compile time

---

## 18 - Trait as Type

**เรื่องอะไร:** การใช้ traits เป็นชนิดข้อมูล

ในบทนี้เราจะได้เรียนรู้:
- Trait objects (`dyn Trait`)
- Static dispatch vs dynamic dispatch
- `impl Trait` syntax

```rust
trait Draw {
    fn draw(&self);
}

struct Circle;
struct Square;

impl Draw for Circle {
    fn draw(&self) {
        println!("Drawing circle");
    }
}

impl Draw for Square {
    fn draw(&self) {
        println!("Drawing square");
    }
}

// Static dispatch - ไว
fn draw_static(item: impl Draw) {
    item.draw();
}

// Dynamic dispatch - ยืดหยุ่น
fn draw_dynamic(item: &dyn Draw) {
    item.draw();
}

fn main() {
    let shapes: Vec<Box<dyn Draw>> = vec![
        Box::new(Circle),
        Box::new(Square),
    ];

    for shape in shapes {
        shape.draw();
    }
}
```

**จำไว้นะ:**
- `impl Trait` ใช้ static dispatch (เร็วกว่า)
- `dyn Trait` ใช้ dynamic dispatch (ยืดหยุ่นกว่า)
- Trait objects ต้องเป็น object-safe

---

## 19 - Threading

**เรื่องอะไร:** การทำงานพร้อมกันด้วย threads

ในบทนี้เราจะได้เรียนรู้:
- การสร้าง threads ด้วย `thread::spawn`
- การรอ thread ด้วย `join()`
- การแชร์ข้อมูลระหว่าง threads อย่างปลอดภัย
- `Mutex` กับ `Arc` สำหรับแชร์ state

```rust
use std::thread;
use std::sync::{Arc, Mutex};

fn main() {
    let handle = thread::spawn(|| {
        println!("Hello from thread!");
    });

    handle.join().unwrap();

    // แชร์ข้อมูลระหว่าง threads
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
```

**จำไว้นะ:**
- Rust ป้องกัน data races ตั้งแต่ตอน compile time เลย
- ใช้ `Arc<Mutex<T>>` pattern สำหรับแชร์ mutable state
- `Mutex` รับรองว่ามี thread เดียวเข้าถึงข้อมูลในเวลาเดียวกัน

---

## 20 - Channels

**เรื่องอะไร:** การสื่อสารระหว่าง threads

ในบทนี้เราจะได้เรียนรู้:
- Message passing ด้วย channels
- `mpsc` (multiple producer, single consumer)
- การส่งและรับข้อความ

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("Hello from thread");
        tx.send(val).unwrap();
    });

    let received = rx.recv().unwrap();
    println!("Got: {}", received);

    // หลาย producers
    let (tx, rx) = mpsc::channel();

    for i in 0..5 {
        let tx_clone = tx.clone();
        thread::spawn(move || {
            tx_clone.send(i).unwrap();
        });
    }
    drop(tx);

    for received in rx {
        println!("Got: {}", received);
    }
}
```

**จำไว้นะ:**
- Channels ใช้ ownership เพื่อป้องกันการแชร์ข้อมูลไม่ปลอดภัย
- `send()` จะโอน ownership ของข้อมูลไป
- `recv()` จะหยุดรอ thread จนกว่าจะได้รับข้อความ

---

## 21 - Tokio and Async

**เรื่องอะไร:** Asynchronous programming

ในบทนี้เราจะได้เรียนรู้:
- `async`/`await` syntax
- Tokio runtime สำหรับรัน async code
- การสร้าง async functions กับ tasks

```rust
use tokio;

#[tokio::main]
async fn main() {
    let handle1 = tokio::spawn(example_async_function());
    let handle2 = tokio::spawn(another_async_function());

    let _ = tokio::join!(handle1, handle2);
}

async fn example_async_function() {
    println!("This is an example async function.");
}

async fn another_async_function() {
    println!("This is another async function.");
}
```

**จำไว้นะ:**
- Async functions จะคืน `Future` กลับมา
- ต้องใช้ async runtime (เช่น Tokio) เพื่อรัน futures
- `await` รอให้ future เสร็จโดยไม่ block thread
- เหมาะกับงาน I/O-bound (เช่น network, file I/O)

---

## 22 - Modules and Crates

**เรื่องอะไร:** การจัดระเบียบและแชร์โค้ด

ในบทนี้เราจะได้เรียนรู้:
- Modules สำหรับจัดระเบียบโค้ดภายใน crate
- Crates คือหน่วยของการ compile
- `pub` keyword สำหรับควบคุม visibility
- `use` สำหรับ import items

```rust
// lib.rs
pub mod utils {
    pub fn helper() {
        println!("Helper function");
    }

    fn private_function() {
        println!("This is private");
    }
}

// main.rs
use my_crate::utils;

fn main() {
    utils::helper();
}
```

**จำไว้นะ:**
- Modules ช่วยจัดระเบียบและซ่อน implementation details
- Crates สามารถเป็น binary หรือ library
- ใช้ `cargo` จัดการ dependencies
- Crates.io คือที่เก็บ packages ของ Rust

---

## 23 - Macros

**เรื่องอะไร:** Metaprogramming ใน Rust

ในบทนี้เราจะได้เรียนรู้:
- Declarative macros ด้วย `macro_rules!`
- Macros ทำงานตอน compile time
- Pattern matching ใน macros
- การสร้าง macros ที่รับ arguments หลายแบบ

```rust
macro_rules! say_hello {
    () => {
        println!("Hello, world!");
    };
}

macro_rules! say_something {
    ($msg:expr) => {
        println!("You said: {}", $msg);
    };
}

macro_rules! magic_spelling {
    (foo) => {
        println!("You spelled 'foo'!");
    };
    (bar) => {
        println!("You spelled 'bar'!");
    };
}

fn main() {
    say_hello!();
    say_something!("Hello, Rust!");
    magic_spelling!(foo);
    magic_spelling!(bar);
}
```

**จำไว้นะ:**
- Macros ขยาย code ตอน compile time
- สังเกตเครื่องหมาย `!` ตอนเรียกใช้ macro
- Macros รับ arguments ได้ไม่จำกัด
- มี 2 แบบ: declarative (`macro_rules!`) กับ procedural

---

## 24 - Testing

**เรื่องอะไร:** การเขียนเทสต์ใน Rust ซึ่งเป็นทักษะที่ใช้ในทุกโปรเจคจริง

ในบทนี้เราจะได้เรียนรู้:
- Unit tests ใน module เดียวกับ code (`#[cfg(test)] mod tests`)
- Integration tests ในโฟลเดอร์ `tests/`
- Macros ที่ใช้บ่อย: `assert!`, `assert_eq!`, `assert_ne!`
- `#[should_panic]` สำหรับเทสต์ว่า code panic จริงไหม
- `#[ignore]` สำหรับ skip เทสต์ที่ใช้เวลานาน

```rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_works() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    #[should_panic(expected = "boom")]
    fn panic_test_example() {
        panic!("boom");
    }
}
```

**คำสั่งที่ใช้บ่อย:**
- `cargo test` - รันทุกเทสต์
- `cargo test add` - รันเฉพาะเทสต์ที่ชื่อมีคำว่า `add`
- `cargo test -- --ignored` - รันเทสต์ที่ `#[ignore]`
- `cargo test -- --nocapture` - แสดง `println!` ในเทสต์

**จำไว้นะ:**
- Unit test เขียนติดกับ code, integration test แยกใน `tests/`
- Integration tests ต้องมี `lib.rs` (เพราะเรียกผ่าน public API)
- `#[cfg(test)]` ทำให้ code เทสต์ไม่ถูก compile ตอน build จริง
- เทสต์รัน parallel โดยปริยาย ใช้ `--test-threads=1` ถ้าอยากรันทีละตัว

---

## 25 - Documentation and Doctests

**เรื่องอะไร:** การเขียนเอกสารใน Rust แบบที่ตัวอย่าง code ในเอกสารรันได้จริง

ในบทนี้เราจะได้เรียนรู้:
- Doc comments ด้วย `///` (อธิบาย item) กับ `//!` (อธิบาย module/crate)
- Doctests — ตัวอย่างใน doc comments จะถูกรันเป็น test ด้วย `cargo test`
- หัวข้อมาตรฐาน: `# Examples`, `# Panics`, `# Errors`, `# Safety`
- สร้างเอกสารสวย ๆ ด้วย `cargo doc --open`

```rust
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
```

**จำไว้นะ:**
- Doctests ช่วยให้เอกสารไม่ล้าสมัย — ถ้าตัวอย่างผิด `cargo test` จะ fail
- ใช้ markdown เต็มรูปแบบใน doc comments ได้
- `cargo doc --open` สร้าง HTML และเปิดในเบราว์เซอร์
- Crates บน [docs.rs](https://docs.rs/) ใช้ระบบเดียวกันเป๊ะ

---

## 26 - Common Crates

**เรื่องอะไร:** crates ที่เจอแน่นอนในงาน Rust จริง — รู้ไว้ก่อนเริ่มโปรเจค

**Crates ที่จะเจอบ่อย:**
- **serde + serde_json** — แปลง struct เป็น JSON และกลับ
- **anyhow** — error type ที่ใช้ง่ายสำหรับแอปพลิเคชัน
- **thiserror** — สร้าง error enum ที่สวยงามสำหรับ library

```rust
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]
struct User {
    name: String,
    age: u32,
}

#[derive(Debug, Error)]
enum AppError {
    #[error("ผู้ใช้อายุน้อยเกินไป: {0} ปี")]
    TooYoung(u32),
}

fn parse(json: &str) -> Result<User> {
    let user: User = serde_json::from_str(json).context("parse JSON ไม่สำเร็จ")?;
    if user.age < 18 {
        return Err(AppError::TooYoung(user.age).into());
    }
    Ok(user)
}
```

**จำไว้นะ:**
- ใช้ `anyhow::Result<T>` ใน binary, ใช้ `thiserror` ใน library
- `.context("...")` เพิ่มข้อความให้ error เพื่อ debug ง่าย
- `#[derive(Serialize, Deserialize)]` ทำให้ struct แปลงเป็น JSON ได้เลย
- ดู crates ยอดนิยมเพิ่มที่ [lib.rs](https://lib.rs/) หรือ [blessed.rs](https://blessed.rs/)

---

## 27 - CLI Project (Todo App)

**เรื่องอะไร:** รวมทุกบทที่เรียนมาเป็นโปรเจค CLI จริง — todo list ที่บันทึกลงไฟล์

ในบทนี้เราจะได้เรียนรู้:
- ใช้ **clap** parse command-line arguments
- เก็บ state ลงไฟล์ JSON ด้วย serde
- แยก logic ออกเป็น functions ที่ทดสอบได้
- รวม error handling ด้วย anyhow + context

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    #[arg(long, default_value = "todos.json")]
    file: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Add { text: String },
    List,
    Done { id: usize },
    Remove { id: usize },
}
```

**ลองใช้:**

```bash
cd 27-cli-project
cargo run -- add "เรียน Rust"
cargo run -- add "ฝึก ownership"
cargo run -- list
cargo run -- done 0
cargo run -- remove 1
cargo test
```

**จำไว้นะ:**
- `clap` derive มาพร้อมการสร้าง `--help` อัตโนมัติ
- แยก logic จาก I/O เพื่อทดสอบง่าย (เช่น method ใน `TodoList` ทดสอบได้โดยไม่ต้องเขียนไฟล์)
- ใช้ `with_context(|| ...)` เพื่อใส่ context แบบ lazy (เก็บ allocation ตอน error เท่านั้น)
- โปรเจคนี้รวมทุกบท: ownership, structs, enums, error handling, traits, testing, modules

---

## 28 - Reading Compiler Errors

**เรื่องอะไร:** ทักษะที่สำคัญที่สุดสำหรับมือใหม่ Rust — อ่าน error ของ compiler ให้เข้าใจ

ในบทนี้เราจะได้เรียนรู้:
- รูปแบบของ error message: `error[E0382]`, `^^^^` ชี้บรรทัด, `help:` แนะนำวิธีแก้
- 6 errors ที่เจอบ่อยที่สุด: borrow after move, cannot borrow as mutable, lifetime, type mismatch, missing trait, unwrap on None
- คำสั่ง `rustc --explain E0382` ดูคำอธิบายยาวของแต่ละ error code

**5 ขั้นตอนเวลาเจอ error ที่ไม่เคยเจอ:**
1. อ่านบรรทัดแรก (ระบุชื่อ error และ code เช่น E0382)
2. ดูที่ `^^^^` ที่ compiler ชี้
3. อ่าน `help:` — Rust มักแนะนำวิธีแก้พร้อมเลย
4. รัน `rustc --explain <code>` ถ้ายังไม่เข้าใจ
5. ค้น Google ด้วย error code ก่อน เจอคำตอบเร็วกว่า

**จำไว้นะ:**
- Rust compiler errors ละเอียดที่สุดในบรรดาภาษา programming — ใช้ให้เป็นประโยชน์
- `cargo check` เร็วกว่า `cargo build` มาก ใช้ดู error ระหว่างเขียน
- rust-analyzer ใน editor แสดง error ทันทีโดยไม่ต้อง save

---

## 29 - Common Patterns and Idioms

**เรื่องอะไร:** Patterns ที่เจอในโค้ด Rust จริงทุกที่ — ไม่ใช่ syntax ใหม่ แต่เป็น "วิธีคิดแบบ Rust"

ในบทนี้เราจะได้เรียนรู้:
- **From/Into** — implement `From` แล้ว `Into` มาฟรี
- **Newtype pattern** — ห่อ type ธรรมดาเพื่อเพิ่ม type safety
- **Builder pattern** — สำหรับ struct ที่มี field optional เยอะ ๆ
- **Display vs Debug** — `{}` สำหรับ user, `{:?}` สำหรับ developer
- **Default trait** — ค่าเริ่มต้นที่ใช้กับ `..Default::default()` ได้
- **`?` operator** — chain error handling ให้สวย
- **`if let` / `let else`** — ทางลัดที่อ่านง่ายกว่า match

```rust
// Newtype: ป้องกันสลับ argument โดยไม่ตั้งใจ
struct UserId(String);
struct Email(String);

fn send_welcome(user_id: &UserId, email: &Email) { /* ... */ }

// let else: early return ถ้าไม่ match
fn double_or_zero(opt: Option<i32>) -> i32 {
    let Some(x) = opt else { return 0; };
    x * 2
}
```

**จำไว้นะ:**
- รู้จัก patterns เหล่านี้ทำให้อ่าน code คนอื่นออก และเขียนแบบ idiomatic ได้
- ไม่ต้องใช้ทุกอันทุกที่ — เลือกใช้เมื่อเหมาะสม

---

## 30 - File I/O and Environment

**เรื่องอะไร:** อ่าน/เขียนไฟล์, รับ command-line arguments, อ่าน environment variables

ในบทนี้เราจะได้เรียนรู้:
- `std::env::args()` — รับ command-line arguments
- `std::env::var()` — อ่าน environment variables
- `std::fs::read_to_string` / `std::fs::write` — read/write ไฟล์ทั้งก้อน
- `BufReader` — อ่านไฟล์ทีละบรรทัด (เร็วและประหยัด memory)
- `OpenOptions` — append หรือเปิดไฟล์แบบ custom
- `std::io::stdin` — อ่านจาก stdin

```rust
use std::fs;
use std::io::{BufRead, BufReader};

// Whole-file
let content = fs::read_to_string("data.txt")?;
fs::write("out.txt", "hello")?;

// Line by line
let file = fs::File::open("big.txt")?;
for line in BufReader::new(file).lines() {
    println!("{}", line?);
}

// Env var with default
let level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string());
```

**จำไว้นะ:**
- ใช้ `read_to_string` กับไฟล์เล็ก, `BufReader` กับไฟล์ใหญ่
- env::args()[0] = ชื่อโปรแกรม, [1..] = arguments จากผู้ใช้
- `?` ใช้กับ I/O ได้ตรง ๆ เพราะคืน `io::Result`

---

## 31 - Logging with tracing

**เรื่องอะไร:** แทน `println!` ด้วย logging ที่ปิด/เปิดได้, มี level, และส่งเข้า monitoring system ได้

ในบทนี้เราจะได้เรียนรู้:
- 5 levels: `error`, `warn`, `info`, `debug`, `trace`
- ตั้งค่า level ผ่าน `RUST_LOG` env variable
- Structured logging — ใส่ field เป็น key-value ใน log
- `#[instrument]` — auto-log การเข้า/ออก function พร้อม arguments

```rust
use tracing::{info, instrument};
use tracing_subscriber::EnvFilter;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    info!(user_id = "u_001", "ลูกค้า login สำเร็จ");
    process_order("u_001", 3);
}

#[instrument]
fn process_order(user_id: &str, qty: u32) {
    info!("กำลังคำนวณราคา");
}
```

**คำสั่งที่ใช้บ่อย:**
- `cargo run` — default = info
- `RUST_LOG=debug cargo run` — เห็น debug ด้วย
- `RUST_LOG=my_crate=warn cargo run` — กรองตาม crate

**จำไว้นะ:**
- `tracing` คือ standard ของ ecosystem Rust สมัยใหม่ (เก่ากว่าคือ `log` + `env_logger`)
- ปิด `debug`/`trace` ใน production ได้โดยไม่ต้องลบ code
- Structured fields ส่งเข้า observability tools ได้ทันที

---

## Project Ideas

โปรเจคแนะนำหลังอ่านบทพื้นฐานครบ — เรียงจากง่ายไปยาก

### ระดับ 1 (หลังบท 1-12)
1. **Calculator CLI** — บวก ลบ คูณ หารผ่าน command line ([บท 04](#04---control-flow), [05](#05---function))
2. **Guessing game** — สุ่มเลข ผู้ใช้เดา (ใช้ `rand` crate)
3. **Temperature converter** — Celsius ⇄ Fahrenheit ⇄ Kelvin
4. **FizzBuzz** — แต่เขียนแบบ idiomatic Rust ใช้ match

### ระดับ 2 (หลังบท 13-21)
5. **Word counter** — นับคำในไฟล์ (ใช้ HashMap จาก [บท 15](#15---hash-maps))
6. **TODO CLI** — เก็บ todo ลง JSON (เหมือน [บท 27](#27---cli-project-todo-app) — ลองเขียนเอง!)
7. **Markdown to HTML converter** — parse Markdown เป็น HTML แบบง่าย
8. **HTTP client** — ดาวน์โหลด URL พิมพ์ status + size (ใช้ `reqwest`)
9. **File search** — เหมือน mini-grep หา pattern ในไฟล์

### ระดับ 3 (หลังเข้าใจ async + ทุกบท)
10. **HTTP server** — REST API ง่าย ๆ ด้วย `axum`
11. **Chat server** — multi-client TCP chat ด้วย tokio
12. **URL shortener** — เก็บลง SQLite ด้วย `sqlx` หรือ `rusqlite`
13. **RSS reader** — ดึง RSS feed หลายตัว แสดงรวมกัน (ใช้ async)
14. **Static site generator** — แปลง Markdown ทั้งโฟลเดอร์เป็น HTML

### ระดับ 4 (อยากท้าทาย)
15. **Mini interpreter** — language ตัวเอง: lexer → parser → evaluator
16. **Snake game** — terminal game ด้วย `crossterm` หรือ `ratatui`
17. **Mini Redis** — TCP server พูด protocol ของ Redis ได้บางส่วน
18. **WebAssembly app** — เขียน Rust → compile เป็น WASM รันในเบราว์เซอร์

ทำเสร็จแต่ละโปรเจคแล้ว push ขึ้น GitHub — เป็น portfolio Rust ของเราเอง

---

## วิธีรันโปรเจค

แต่ละโฟลเดอร์คือ Rust project ที่รันได้เลย:

```bash
cd 01-hello-world
cargo run
```

หรือจะ build ก่อนแล้วค่อยรันก็ได้:

```bash
cargo build
./target/debug/01-hello-world
```

## เครื่องมือที่ควรมี

- **Rust:** ติดตั้งผ่าน [rustup](https://rustup.rs/)
- **Cargo:** มาพร้อมกับ Rust อยู่แล้ว ใช้จัดการโปรเจค
- **rustfmt:** จัด format code (`cargo fmt`)
- **clippy:** ตรวจหาจุดที่ปรับปรุงได้ (`cargo clippy`)

## แหล่งเรียนรู้เพิ่มเติม

- [The Rust Programming Language Book](https://doc.rust-lang.org/book/) - หนังสือหลัก (เรียกว่า "The Book")
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - เรียนผ่านตัวอย่าง
- [Rustlings](https://github.com/rust-lang/rustlings) - แบบฝึกหัดแบบ interactive
- [Crates.io](https://crates.io/) - ที่เก็บ packages
- [Rust Standard Library Documentation](https://doc.rust-lang.org/std/) - เอกสาร std library

## เคล็ดลับสำหรับมือใหม่

1. **อย่าเครียดกับ ownership ตอนแรก** - ปล่อยให้ compiler บอกว่าผิดตรงไหน แล้วค่อยๆ เรียนรู้
2. **อ่าน error messages ให้ดีๆ** - Rust compiler อธิบายละเอียดมาก แถมบอกวิธีแก้ด้วย
3. **เริ่มจากโปรแกรมเล็กๆ** - ค่อยๆ เรียนไปทีละเรื่อง อย่าเพิ่งทำอะไรใหญ่เกินไป
4. **ใช้ `cargo clippy` บ่อยๆ** - จะช่วยให้เราเขียน Rust แบบ idiomatic
5. **อ่าน docs ของ std library** - เขียนได้ดีมาก อ่านแล้วเข้าใจง่าย
6. **อย่ากลัว compile errors** - มันช่วยจับ bugs ก่อนที่โปรแกรมจะรันจริง ดีกว่า runtime errors เยอะ

---

สนุกกับการเรียนรู้ Rust นะครับ! 🦀
