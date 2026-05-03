// Patterns และ idioms ที่เจอบ่อยในโค้ด Rust จริง
// (ไม่ใช่ syntax ใหม่ — แต่เป็น "วิธีคิดแบบ Rust")

use std::fmt;

fn main() {
    println!("=== 1. From / Into ===");
    from_into_demo();

    println!("\n=== 2. Newtype pattern ===");
    newtype_demo();

    println!("\n=== 3. Builder pattern ===");
    builder_demo();

    println!("\n=== 4. Display vs Debug ===");
    display_debug_demo();

    println!("\n=== 5. Default trait ===");
    default_demo();

    println!("\n=== 6. ? operator chain ===");
    question_mark_demo();

    println!("\n=== 7. if let / let else ===");
    if_let_demo();
}

// ----------------------------------------
// 1. From / Into
// ----------------------------------------
// Implement `From` แล้ว `Into` มาฟรี — ใช้ `.into()` ได้ทุกที่ที่ rust รู้ type ปลายทาง

struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn from_into_demo() {
    let c = Celsius(100.0);
    let f: Fahrenheit = c.into(); // Into มาฟรี
    println!("100°C = {}°F", f.0);

    let f2 = Fahrenheit::from(Celsius(0.0));
    println!("0°C = {}°F", f2.0);
}

// ----------------------------------------
// 2. Newtype pattern
// ----------------------------------------
// ห่อ type พื้นฐานด้วย struct ใหม่ เพื่อเพิ่ม type safety
// ถ้าใช้ String เปล่า ๆ เป็น user_id อาจสับสนกับ email ได้
// แต่ถ้าใช้ UserId(String) จะแยกชัดเจน — compiler ป้องกันให้

struct UserId(String);
struct Email(String);

fn send_welcome(user_id: &UserId, email: &Email) {
    println!("ส่ง email ถึง {} (user {})", email.0, user_id.0);
}

fn newtype_demo() {
    let uid = UserId("u_001".to_string());
    let email = Email("alice@example.com".to_string());
    send_welcome(&uid, &email);
    // send_welcome(&email, &uid);  // compile error — type ไม่ตรง = ป้องกันสลับ argument
}

// ----------------------------------------
// 3. Builder pattern
// ----------------------------------------
// เหมาะกับ struct ที่มี field เยอะ ๆ และส่วนใหญ่เป็น optional

struct HttpRequest {
    url: String,
    method: String,
    timeout_ms: u64,
    retries: u32,
}

struct HttpRequestBuilder {
    url: String,
    method: String,
    timeout_ms: u64,
    retries: u32,
}

impl HttpRequestBuilder {
    fn new(url: &str) -> Self {
        Self {
            url: url.to_string(),
            method: "GET".to_string(),
            timeout_ms: 5000,
            retries: 0,
        }
    }

    fn method(mut self, m: &str) -> Self {
        self.method = m.to_string();
        self
    }

    fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }

    fn retries(mut self, r: u32) -> Self {
        self.retries = r;
        self
    }

    fn build(self) -> HttpRequest {
        HttpRequest {
            url: self.url,
            method: self.method,
            timeout_ms: self.timeout_ms,
            retries: self.retries,
        }
    }
}

fn builder_demo() {
    let req = HttpRequestBuilder::new("https://api.example.com/users")
        .method("POST")
        .timeout_ms(10_000)
        .retries(3)
        .build();
    println!(
        "{} {} (timeout={}ms, retries={})",
        req.method, req.url, req.timeout_ms, req.retries
    );
}

// ----------------------------------------
// 4. Display vs Debug
// ----------------------------------------
// Debug = "{:?}" — สำหรับ developer (derive ได้)
// Display = "{}" — สำหรับ user (implement เอง)

#[derive(Debug)]
struct Money {
    amount: f64,
    currency: String,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.2} {}", self.amount, self.currency)
    }
}

fn display_debug_demo() {
    let m = Money {
        amount: 1234.5,
        currency: "THB".to_string(),
    };
    println!("Display: {}", m); // 1234.50 THB
    println!("Debug:   {:?}", m); // Money { amount: 1234.5, currency: "THB" }
}

// ----------------------------------------
// 5. Default trait
// ----------------------------------------
// ไม่ต้องเขียน constructor ทุกทีเมื่อค่าเริ่มต้นพอใช้

#[derive(Debug, Default)]
#[allow(dead_code)]
struct ServerConfig {
    host: String,
    port: u16,
    debug: bool,
}

fn default_demo() {
    let config = ServerConfig::default();
    println!("ค่า default: {:?}", config);

    // ใช้ struct update syntax กับ default
    let custom = ServerConfig {
        port: 8080,
        debug: true,
        ..Default::default()
    };
    println!("custom: {:?}", custom);
}

// ----------------------------------------
// 6. ? operator chain
// ----------------------------------------
// `?` คือเครื่องมือ early return เมื่อเจอ Err หรือ None
// ใช้ chain ได้สวยมาก

fn parse_and_double(s: &str) -> Result<i32, std::num::ParseIntError> {
    let n: i32 = s.parse()?;
    Ok(n * 2)
}

fn first_word_uppercase(s: &str) -> Option<String> {
    let word = s.split_whitespace().next()?;
    Some(word.to_uppercase())
}

fn question_mark_demo() {
    println!("parse('21') * 2 = {:?}", parse_and_double("21"));
    println!("parse('abc') * 2 = {:?}", parse_and_double("abc"));

    println!("first_word('hello world') = {:?}", first_word_uppercase("hello world"));
    println!("first_word('') = {:?}", first_word_uppercase(""));
}

// ----------------------------------------
// 7. if let / let else
// ----------------------------------------
// ทางลัดที่อ่านง่ายกว่า match ในเคสเดียว

fn if_let_demo() {
    let some_value: Option<i32> = Some(42);

    // if let — เมื่อสนใจ case เดียว
    if let Some(x) = some_value {
        println!("ได้ค่า: {}", x);
    }

    // let else — early return ถ้าไม่ match (ตั้งแต่ Rust 1.65)
    fn double_or_zero(opt: Option<i32>) -> i32 {
        let Some(x) = opt else {
            return 0;
        };
        x * 2
    }

    println!("double_or_zero(Some(5)) = {}", double_or_zero(Some(5)));
    println!("double_or_zero(None) = {}", double_or_zero(None));
}
