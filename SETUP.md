# Setup Guide - เริ่มต้นใช้งาน Rust

คู่มือนี้จะพาคุณติดตั้ง Rust และเริ่มเขียนโปรเจคแรกได้ภายใน 10 นาที

## 1. ติดตั้ง Rust

วิธีที่แนะนำคือใช้ **rustup** (ติดตั้ง toolchain manager เพื่อจัดการ Rust หลายเวอร์ชัน)

### macOS / Linux

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Windows

ดาวน์โหลด `rustup-init.exe` จาก [rustup.rs](https://rustup.rs/) แล้วรัน

### หลังติดตั้ง

ปิดและเปิด terminal ใหม่ แล้วตรวจสอบว่าได้ทุกตัว:

```bash
rustc --version    # compiler
cargo --version    # package manager และ build tool
rustup --version   # toolchain manager
```

ถ้าเจอคำสั่งแล้วได้เวอร์ชันออกมา = พร้อมใช้งาน

## 2. ตั้งค่า editor

แนะนำ **VS Code + rust-analyzer** (ฟรีและดีที่สุดในตอนนี้)

1. ติดตั้ง [VS Code](https://code.visualstudio.com/)
2. เปิด VS Code แล้วติดตั้ง extension **rust-analyzer** (อย่าใช้ตัวเก่าชื่อ "Rust" — ตัวนั้นเลิกพัฒนาแล้ว)
3. แนะนำให้ติดตั้งเพิ่ม:
   - **Even Better TOML** - syntax highlighting สำหรับ `Cargo.toml`
   - **CodeLLDB** - สำหรับ debug

ถ้าใช้ JetBrains: **RustRover** เป็น IDE เฉพาะของ Rust (ฟรีสำหรับใช้ส่วนตัว)

## 3. โปรเจคแรก

```bash
# สร้างโปรเจคใหม่
cargo new hello-rust
cd hello-rust

# ดูโครงสร้าง
# hello-rust/
# ├── Cargo.toml      ← config และ dependencies
# └── src/
#     └── main.rs     ← entry point

# รัน
cargo run

# ผลลัพธ์: Hello, world!
```

## 4. คำสั่ง Cargo ที่ใช้บ่อย

```bash
cargo new <name>          # สร้าง binary project
cargo new --lib <name>    # สร้าง library project
cargo init                # init โปรเจคในโฟลเดอร์ปัจจุบัน

cargo build               # compile (debug mode)
cargo build --release     # compile แบบ optimize (ช้ากว่าแต่ binary เร็ว)
cargo run                 # build + run
cargo run -- arg1 arg2    # ส่ง arguments ให้โปรแกรม

cargo test                # รัน tests
cargo check               # check ว่า compile ผ่านไหม (เร็วกว่า build)
cargo clippy              # linter หา bug และจุดปรับปรุง
cargo fmt                 # จัด format code อัตโนมัติ
cargo doc --open          # สร้างและเปิดเอกสารในเบราว์เซอร์

cargo add <crate>         # เพิ่ม dependency เช่น cargo add serde
cargo remove <crate>      # ลบ dependency
cargo update              # update dependencies ตาม Cargo.lock
```

## 5. โครงสร้างโปรเจคทั่วไป

```
my-project/
├── Cargo.toml         # manifest (ชื่อ, version, dependencies)
├── Cargo.lock         # lock file (อย่าแก้มือ ให้ cargo จัดการ)
├── src/
│   ├── main.rs        # binary entry point
│   ├── lib.rs         # library root (ถ้ามี)
│   └── bin/           # binary เพิ่มเติม
│       └── tool.rs
├── tests/             # integration tests
├── benches/           # benchmarks
├── examples/          # ตัวอย่าง code
└── target/            # build output (gitignore)
```

## 6. Workflow แนะนำตอนเขียน Rust

1. เขียน code → กด save
2. ดู rust-analyzer แสดง error ใน editor ทันที
3. รัน `cargo check` (เร็วกว่า build) เพื่อยืนยันว่า compile ผ่าน
4. รัน `cargo clippy` เพื่อดู warning และคำแนะนำ
5. รัน `cargo test` เพื่อรัน test
6. รัน `cargo fmt` ก่อน commit เพื่อให้ code format สม่ำเสมอ

## 7. ตั้ง Rust toolchain ในโปรเจค (optional)

ถ้าอยากให้โปรเจคใช้ Rust เวอร์ชันเฉพาะ สร้างไฟล์ `rust-toolchain.toml`:

```toml
[toolchain]
channel = "stable"  # หรือ "1.75.0", "nightly"
```

## 8. หลังติดตั้งเสร็จลองอะไรต่อ

1. อ่านบท [01 - Hello World](README.md#01---hello-world) ใน repo นี้แล้วไล่ไปเรื่อย ๆ
2. ลองทำ exercises ในโฟลเดอร์ [`exercises/`](exercises/)
3. อ่าน [The Rust Book](https://doc.rust-lang.org/book/) ฉบับเต็ม
4. ลอง [Rustlings](https://github.com/rust-lang/rustlings) ฝึกแบบ official

## ปัญหาที่เจอบ่อย

**"command not found: cargo"**
ปิดและเปิด terminal ใหม่ หรือ source `~/.cargo/env`

**rust-analyzer ใช้ memory เยอะ**
เป็นเรื่องปกติของโปรเจคใหญ่ ปิด features ที่ไม่ใช้ใน VS Code settings

**`cargo build` ช้ามากครั้งแรก**
ครั้งแรกต้อง compile dependencies ทั้งหมด ครั้งต่อไปจะเร็วขึ้นมาก เพราะใช้ cache

**linker error บน Linux**
ติดตั้ง build tools: `sudo apt install build-essential` (Debian/Ubuntu) หรือ `sudo dnf groupinstall "Development Tools"` (Fedora)
