use qnetwork::codec::gf4::{encode_gf4_block, gf4_parity, Gf4};
use qnetwork::codec::mux::{PacketMode, QuatChannel, QuatMuxFrame};
use qnetwork::codec::quat::{Quat, QuatBuffer};

fn main() {
    println!("=== qnetwork Example 2: Mux Channels, RLE Compression & GF(4) FEC ===");

    // 1. Create a repetitive quaternary payload (great for RLE) + mixed quats.
    let mut repetitive_buf = QuatBuffer::new();
    for _ in 0..24 {
        repetitive_buf.push(Quat::Q0); // 00
    }
    for _ in 0..16 {
        repetitive_buf.push(Quat::Q3); // 11
    }
    for q in [Quat::Q1, Quat::Q2, Quat::Q1, Quat::Q3] {
        repetitive_buf.push(q);
    }
    println!(
        "[STEP 1] Created raw QuatBuffer with {} quats",
        repetitive_buf.len()
    );

    // 2. Test RLE compression & decompression directly.
    let rle_bytes = repetitive_buf.compress_rle();
    let rle_restored = QuatBuffer::decompress_rle(&rle_bytes)
        .expect("RLE decompression should succeed on valid stream");
    assert_eq!(rle_restored.as_ref(), repetitive_buf.as_ref());
    println!(
        "[STEP 2] RLE compressed {} quats into {} [quat, count] pairs ({} bytes), decompressed {} quats",
        repetitive_buf.len(),
        rle_bytes.len() / 2,
        rle_bytes.len(),
        rle_restored.len()
    );

    // 3. Compute GF(4) parity quat and block encoding.
    let parity_quat = gf4_parity(repetitive_buf.as_ref());
    let gf4_encoded = encode_gf4_block(&repetitive_buf);
    let sample_mul = Gf4::new(Quat::Q2).mul(Gf4::new(Quat::Q3));
    println!(
        "[STEP 3] GF(4) check: Q2 * Q3 = {:?}, block parity quat = {:?}, encoded len = {} (orig + 1 parity quat)",
        sample_mul.0,
        parity_quat,
        gf4_encoded.len()
    );

    // 4. Multiplex frames in Raw, RleCompressed, and Fec modes across channels.
    for (channel, mode) in [
        (QuatChannel::Control, PacketMode::Raw),
        (QuatChannel::Priority, PacketMode::RleCompressed),
        (QuatChannel::Data, PacketMode::Fec),
    ] {
        let mux_frame = QuatMuxFrame::create(channel, mode, &repetitive_buf);
        let wire_len = mux_frame.packet.serialize().len();
        let (out_ch, out_mode, out_buf) = mux_frame
            .unpack()
            .expect("Mux frame should unpack cleanly");

        assert_eq!(out_ch, channel);
        assert_eq!(out_mode, mode);
        assert_eq!(out_buf.as_ref(), repetitive_buf.as_ref());

        println!(
            "[STEP 4] Mux frame -> channel={:?}, mode={:?}, wire_bytes={}, unpacked_quats={}",
            out_ch,
            out_mode,
            wire_len,
            out_buf.len()
        );
    }

    println!("[DONE] All multiplexed modes (Raw, RleCompressed, Fec) verified.");
}