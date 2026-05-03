// File I/O และ Environment
// ของพื้นฐานที่ทุกโปรเจค Rust จริงต้องใช้

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

fn main() -> io::Result<()> {
    println!("=== 1. Command-line arguments ===");
    args_demo();

    println!("\n=== 2. Environment variables ===");
    env_var_demo();

    println!("\n=== 3. Write file (whole-file) ===");
    let path = temp_path("rust101_demo.txt");
    write_file_demo(&path)?;

    println!("\n=== 4. Read file (whole-file) ===");
    read_file_demo(&path)?;

    println!("\n=== 5. Read file line by line (BufReader) ===");
    read_lines_demo(&path)?;

    println!("\n=== 6. Append to file ===");
    append_demo(&path)?;

    println!("\n=== 7. Cleanup ===");
    fs::remove_file(&path)?;
    println!("ลบ {} แล้ว", path.display());

    println!("\n=== 8. stdin (อ่านได้เมื่อรันแบบ interactive) ===");
    stdin_demo_note();

    Ok(())
}

fn temp_path(name: &str) -> PathBuf {
    env::temp_dir().join(name)
}

// ----------------------------------------
fn args_demo() {
    let args: Vec<String> = env::args().collect();
    println!("จำนวน args: {}", args.len());
    for (i, a) in args.iter().enumerate() {
        println!("  [{}] {}", i, a);
    }
    // [0] คือชื่อโปรแกรม, [1..] คือ argument ที่ผู้ใช้ส่งมา
    // ลองรันด้วย: cargo run -- foo bar baz
}

// ----------------------------------------
fn env_var_demo() {
    // env::var คืน Result<String, VarError>
    match env::var("HOME") {
        Ok(home) => println!("HOME = {}", home),
        Err(_) => println!("HOME ไม่ถูกตั้ง"),
    }

    // ใส่ default ด้วย unwrap_or
    let log_level = env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string());
    println!("LOG_LEVEL = {} (ใช้ค่า default ถ้าไม่ตั้ง)", log_level);

    // วน env vars ทั้งหมด (โชว์แค่ 3 ตัวแรก)
    println!("env vars (3 ตัวแรก):");
    for (k, v) in env::vars().take(3) {
        println!("  {}={}", k, truncate(&v, 40));
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...", &s[..max])
    }
}

// ----------------------------------------
fn write_file_demo(path: &PathBuf) -> io::Result<()> {
    let content = "บรรทัดที่ 1\nบรรทัดที่ 2\nบรรทัดที่ 3\n";
    fs::write(path, content)?;
    println!("เขียน {} bytes ลง {}", content.len(), path.display());
    Ok(())
}

// ----------------------------------------
fn read_file_demo(path: &PathBuf) -> io::Result<()> {
    let content = fs::read_to_string(path)?;
    println!("อ่านได้ {} bytes:", content.len());
    print!("{}", content);
    Ok(())
}

// ----------------------------------------
// BufReader เร็วและใช้ memory น้อยสำหรับไฟล์ขนาดใหญ่
fn read_lines_demo(path: &PathBuf) -> io::Result<()> {
    let file = fs::File::open(path)?;
    let reader = BufReader::new(file);

    for (i, line) in reader.lines().enumerate() {
        let line = line?;
        println!("  [{}] {}", i + 1, line);
    }
    Ok(())
}

// ----------------------------------------
fn append_demo(path: &PathBuf) -> io::Result<()> {
    let mut file = fs::OpenOptions::new().append(true).open(path)?;
    writeln!(file, "บรรทัดต่อท้าย")?;

    let updated = fs::read_to_string(path)?;
    println!("หลัง append:");
    print!("{}", updated);
    Ok(())
}

// ----------------------------------------
fn stdin_demo_note() {
    println!("ตัวอย่าง code อ่าน stdin:");
    println!(
        r#"
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let input = input.trim();
    println!("ผู้ใช้พิมพ์: {{}}", input);
"#
    );
    println!("ลองเอา code นี้ไปรันใน main แล้วใช้ `cargo run` แบบ interactive");
}
