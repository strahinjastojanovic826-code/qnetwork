use qnetwork::codec::packet::QuatPacket;
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::codec::stream::StreamDecoder;

fn main() {
    println!("=== qnetwork Example 3: Fragmented Byte Stream & StreamDecoder ===");

    // 1. Prepare three distinct quaternary packets.
    let payloads: Vec<Vec<Quat>> = vec![
        vec![Quat::Q0, Quat::Q1, Quat::Q2, Quat::Q3],
        vec![Quat::Q3, Quat::Q3, Quat::Q0, Quat::Q1, Quat::Q2, Quat::Q2],
        vec![Quat::Q1, Quat::Q0, Quat::Q1, Quat::Q0, Quat::Q3, Quat::Q3, Quat::Q2, Quat::Q1],
    ];

    let mut wire_stream: Vec<u8> = Vec::new();
    for (idx, quats) in payloads.iter().enumerate() {
        let mut buf = QuatBuffer::new();
        for &q in quats {
            buf.push(q);
        }
        let pkt = QuatPacket::new(buf);
        let encoded = pkt.serialize();
        println!(
            "[STEP 1] Packet #{} prepared: {} quats -> {} serialized wire bytes",
            idx + 1,
            quats.len(),
            encoded.len()
        );
        wire_stream.extend_from_slice(&encoded);
    }

    // 2. Add leading noise bytes before the first 'Q4' magic header to test resynchronization.
    let mut noisy_stream: Vec<u8> = vec![0xFF, 0x00, 0xAA, 0x55];
    let noise_len = noisy_stream.len();
    noisy_stream.extend_from_slice(&wire_stream);
    println!(
        "[STEP 2] Prepended {} noise bytes before valid frames; total stream size = {} bytes",
        noise_len,
        noisy_stream.len()
    );

    // 3. Feed the stream in small 3-byte chunks to simulate partial TCP/UDP reads.
    let mut decoder = StreamDecoder::new();
    let mut decoded_packets: Vec<QuatPacket> = Vec::new();
    let chunk_size = 3;

    for (chunk_num, chunk) in noisy_stream.chunks(chunk_size).enumerate() {
        let newly_decoded = decoder.feed(chunk);
        if !newly_decoded.is_empty() {
            println!(
                "[STEP 3] Chunk #{} ({} bytes) completed {} packet(s) [total decoded so far: {}]",
                chunk_num + 1,
                chunk.len(),
                newly_decoded.len(),
                decoded_packets.len() + newly_decoded.len()
            );
            decoded_packets.extend(newly_decoded);
        } else {
            println!(
                "[STEP 3] Chunk #{} ({} bytes) buffered; waiting for more bytes...",
                chunk_num + 1,
                chunk.len()
            );
        }
    }

    // 4. Verify every decoded packet matches its original quaternary sequence.
    assert_eq!(decoded_packets.len(), payloads.len());
    for (i, (got, expected)) in decoded_packets.iter().zip(payloads.iter()).enumerate() {
        assert_eq!(got.as_ref().as_ref(), expected.as_slice());
        println!(
            "[VERIFY] Packet #{} matched {} quats: {:?}",
            i + 1,
            expected.len(),
            expected
        );
    }

    println!(
        "[DONE] Reassembled all {} packets cleanly from fragmented stream.",
        decoded_packets.len()
    );
}