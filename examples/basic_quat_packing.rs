use qnetwork::codec::packet::QuatPacket;
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::codec::serde::QuatSerde;
use qnetwork::runtime::hardening::parse_frame_safe;

fn main() {
    println!("=== qnetwork Example 1: Quaternary Packing & Q4 Wire Frame ===");

    // 1. Build a quaternary buffer from a u32 value (16 quats = 32 bits).
    let sample_value: u32 = 0x1B27_A40C;
    let quat_buf: QuatBuffer = sample_value.to_quats();
    println!(
        "[STEP 1] Converted u32 value 0x{:08X} into {} quats (00=Q0, 01=Q1, 10=Q2, 11=Q3)",
        sample_value,
        quat_buf.len()
    );
    println!(
        "[STEP 1] First 8 quats: {:?}",
        &quat_buf.as_ref()[..8]
    );

    // 2. Pack quats into bytes (4 quats per byte -> up to 75% size reduction vs 1 byte/quat).
    let naive_unpacked_bytes = quat_buf.len();
    let packed_bytes: Vec<u8> = quat_buf.pack();
    let savings_pct = if naive_unpacked_bytes > 0 {
        100.0 * (1.0 - (packed_bytes.len() as f64 / naive_unpacked_bytes as f64))
    } else {
        0.0
    };
    println!(
        "[STEP 2] Packed {} quats into {} bytes (naive 1B/quat: {} bytes, savings: {:.1}%)",
        quat_buf.len(),
        packed_bytes.len(),
        naive_unpacked_bytes,
        savings_pct
    );

    // 3. Wrap into a QuatPacket and serialize to Q4 wire format with CRC32.
    let packet = QuatPacket::new(quat_buf.clone());
    let wire_frame: Vec<u8> = packet.serialize();
    println!(
        "[STEP 3] Serialized Q4 frame: total length = {} bytes (header 'Q4' + len + payload + CRC32)",
        wire_frame.len()
    );
    println!("[STEP 3] Wire bytes (hex): {:02X?}", wire_frame);

    // 4. Safely parse & verify header/CRC before full deserialization.
    let checked = parse_frame_safe(&wire_frame).expect("Q4 frame should pass safe validation");
    println!(
        "[STEP 4] Safe frame check passed: quat_count={}, payload_bytes={}, crc32=0x{:08X}",
        checked.quat_count,
        checked.payload_bytes.len(),
        checked.crc32
    );

    // 5. Deserialize packet and reconstruct the original u32.
    let restored_packet = QuatPacket::deserialize(&wire_frame).expect("Packet should deserialize");
    let restored_value = u32::from_quats(restored_packet.as_ref())
        .expect("Restored quats should decode back to u32");
    assert_eq!(restored_value, sample_value);

    println!(
        "[DONE] Round-trip verified: original=0x{:08X}, restored=0x{:08X}, quats_count={}",
        sample_value,
        restored_value,
        restored_packet.as_ref().len()
    );
}