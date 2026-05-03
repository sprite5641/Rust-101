use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]
struct User {
    name: String,
    age: u32,
    email: String,
}

#[derive(Debug, Error)]
enum AppError {
    #[error("ผู้ใช้อายุน้อยเกินไป: {0} ปี")]
    TooYoung(u32),

    #[error("รูปแบบ email ไม่ถูกต้อง: {0}")]
    InvalidEmail(String),
}

fn validate_user(user: &User) -> Result<(), AppError> {
    if user.age < 18 {
        return Err(AppError::TooYoung(user.age));
    }
    if !user.email.contains('@') {
        return Err(AppError::InvalidEmail(user.email.clone()));
    }
    Ok(())
}

fn parse_and_validate(json: &str) -> Result<User> {
    let user: User = serde_json::from_str(json).context("parse JSON ไม่สำเร็จ")?;
    validate_user(&user).context("user ไม่ผ่านการตรวจสอบ")?;
    Ok(user)
}

fn main() -> Result<()> {
    println!("=== serde: serialize User to JSON ===");
    let alice = User {
        name: "Alice".to_string(),
        age: 30,
        email: "alice@example.com".to_string(),
    };
    let json = serde_json::to_string_pretty(&alice)?;
    println!("{}", json);

    println!("\n=== serde: deserialize JSON back to User ===");
    let parsed: User = serde_json::from_str(&json)?;
    println!("{:?}", parsed);

    println!("\n=== anyhow + thiserror: validation ที่ผ่าน ===");
    match parse_and_validate(&json) {
        Ok(u) => println!("user ใช้งานได้: {:?}", u),
        Err(e) => println!("error: {:#}", e),
    }

    println!("\n=== thiserror: TooYoung error ===");
    let young_json = r#"{"name":"Bob","age":15,"email":"bob@example.com"}"#;
    if let Err(e) = parse_and_validate(young_json) {
        println!("error: {:#}", e);
    }

    println!("\n=== thiserror: InvalidEmail error ===");
    let bad_email_json = r#"{"name":"Eve","age":25,"email":"not-an-email"}"#;
    if let Err(e) = parse_and_validate(bad_email_json) {
        println!("error: {:#}", e);
    }

    println!("\n=== anyhow: chain context จาก JSON ที่ผิดรูปแบบ ===");
    let bad_json = "{ this is not json }";
    if let Err(e) = parse_and_validate(bad_json) {
        println!("error: {:#}", e);
    }

    Ok(())
}
