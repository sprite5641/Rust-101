// Logging ด้วย `tracing` (มาตรฐานของ ecosystem Rust ในปัจจุบัน)
//
// ทำไมต้อง log แทน println!?
//   - ปิด/เปิดได้ตาม level โดยไม่ต้องลบ code
//   - ใส่ context (request_id, user_id) ได้สวย
//   - ส่งเข้า monitoring system ได้ (Datadog, Honeycomb, ฯลฯ)
//
// ลองรัน:
//   cargo run                            # default = info
//   RUST_LOG=debug cargo run             # เห็น debug ด้วย
//   RUST_LOG=trace cargo run             # เห็นทุก level
//   RUST_LOG=logging=warn cargo run      # เห็นแค่ warn ขึ้นไป

use tracing::{debug, error, info, instrument, trace, warn};
use tracing_subscriber::EnvFilter;

fn main() {
    // ตั้งค่า subscriber: อ่าน level จาก env RUST_LOG ถ้าไม่มีก็ default = info
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    info!("เริ่มโปรแกรม");

    // Levels เรียงจากเงียบสุดไปดังสุด:
    // error > warn > info > debug > trace
    trace!("trace: ข้อมูลละเอียดมาก ๆ — มักไม่เปิดในโปรดักชัน");
    debug!("debug: ข้อมูลช่วย debug — เปิดเฉพาะตอนพัฒนา");
    info!("info: เหตุการณ์ปกติของแอพ");
    warn!("warn: เหตุการณ์ผิดปกติแต่ยังพอใช้งานได้");
    error!("error: เหตุการณ์ผิดพลาดที่ต้องสนใจ");

    // ใส่ structured data ใน log
    let user_id = "u_001";
    let order_total = 1499.0;
    info!(user_id, order_total, "ลูกค้าสั่งซื้อสำเร็จ");

    // ใช้ #[instrument] เพื่อ auto-log การเข้า/ออก function พร้อม arguments
    let result = process_order(user_id, 3);
    info!(?result, "ผลลัพธ์การประมวลผล");

    // ถ้า error
    if let Err(e) = risky_operation(0) {
        error!(error = ?e, "operation พัง");
    }

    info!("จบโปรแกรม");
}

#[instrument]
fn process_order(user_id: &str, qty: u32) -> Result<f64, String> {
    debug!("กำลังคำนวณราคา");
    if qty == 0 {
        warn!("qty = 0 ไม่สามารถสั่งได้");
        return Err("qty ต้องมากกว่า 0".to_string());
    }
    let price = qty as f64 * 100.0;
    info!(price, "คำนวณราคาเสร็จ");
    Ok(price)
}

fn risky_operation(divisor: i32) -> Result<i32, String> {
    if divisor == 0 {
        return Err("หารด้วยศูนย์".to_string());
    }
    Ok(100 / divisor)
}
