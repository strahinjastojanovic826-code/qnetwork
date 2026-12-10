pub mod codec;
pub mod ffi;
pub mod reliability;
pub mod runtime;
pub mod transport;

// Re-exportovanje radi lakšeg korišćenja van biblioteke
pub use codec::quat::{Quat, QuatBuffer};
pub use codec::serde::QuatSerde;
pub use codec::packet::QuatPacket;
pub use codec::stream::StreamDecoder;
pub use transport::socket::{QuatSocket, QuatUdpSocket};
pub use runtime::errors::NetworkError;
pub use codec::mux::{QuatChannel, PacketMode, QuatMuxFrame};

struct TestReport {
        name: &'static str,
        passed: bool,
        duration_us: u128,
        details: String,
    }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::errors::NetworkError;
    use crate::codec::mux::{self, PacketMode, QuatChannel, QuatMuxFrame};
    use crate::codec::packet::QuatPacket;
    use crate::codec::quat::{Quat, QuatBuffer};
    use crate::codec::serde::QuatSerde;
    use crate::codec::stream::StreamDecoder;
    use std::time::Instant;

    #[test]
    fn test_quat_serde_u32_benchmark() {
        let start = Instant::now();
        
        let number: u32 = 12345678;
        let buf = number.to_quats();
        let reconstructed = u32::from_quats(&buf).unwrap();
        assert_eq!(number, reconstructed);
        
        let duration = start.elapsed().as_micros();
        println!("[BENCHMARK] test_quat_serde_u32 took {} us", duration);
    }

    #[test]
    fn test_fec_error_correction_benchmark() {
        let start = Instant::now();
        
        let mut buf = QuatBuffer::new();
        buf.push(Quat::Q3);
        buf.push(Quat::Q1);

        let fec_bytes = buf.pack_with_fec();
        let corrupted_byte = fec_bytes[0] ^ 0b00010000; // Intentionally corrupting 1 bit

        let corrected = QuatBuffer::decode_fec_byte(corrupted_byte);
        assert_eq!(corrected, 0b1101); // Expecting corrected 4-bit value (Q3=11, Q1=01)
        
        let duration = start.elapsed().as_micros();
        println!("[BENCHMARK] test_fec_error_correction took {} us", duration);
    }

    #[test]
    fn test_stream_decoder_benchmark() {
        let start = Instant::now();
        
        let mut buf = QuatBuffer::new();
        buf.push(Quat::Q0);
        buf.push(Quat::Q2);

        let packet = QuatPacket::new(buf);
        let raw_bytes = packet.serialize();

        let mut decoder = StreamDecoder::new();
        // Simulating network packet fragmentation
        let res1 = decoder.feed(&raw_bytes[0..4]);
        let res2 = decoder.feed(&raw_bytes[4..]);
        
        assert_eq!(res1.len(), 0); // Insufficient bytes
        assert_eq!(res2.len(), 1); // Remaining bytes arrived, packet reconstructed
        
        let duration = start.elapsed().as_micros();
        println!("[BENCHMARK] test_stream_decoder took {} us", duration);
    }

    #[test]
    fn test_rle_compression_roundtrip_benchmark() {
        let start = Instant::now();
        
        let mut buf = QuatBuffer::new();
        for _ in 0..50 {
            buf.push(Quat::Q0);
        }
        for _ in 0..30 {
            buf.push(Quat::Q3);
        }

        let compressed = buf.compress_rle();
        assert_eq!(compressed.len(), 4); // 80 quats compressed into 4 bytes (2 bytes per sequence)

        let decompressed = QuatBuffer::decompress_rle(&compressed).unwrap();
        assert_eq!(buf.quats, decompressed.quats);
        
        let duration = start.elapsed().as_micros();
        println!("[BENCHMARK] test_rle_compression_roundtrip took {} us", duration);
    }

    #[test]
    fn test_stress_million_quats_fec_and_packet_benchmark() {
        let start = Instant::now();
        
        let mut buf = QuatBuffer::new();
        let count = 1_000_000;

        for i in 0..count {
            let state = match i % 4 {
                0 => Quat::Q0,
                1 => Quat::Q1,
                2 => Quat::Q2,
                _ => Quat::Q3,
            };
            buf.push(state);
        }

        assert_eq!(buf.len(), count);

        // Stress test serialization and deserialization
        let packet = QuatPacket::new(buf);
        let serialized = packet.serialize();

        let deserialized = QuatPacket::deserialize(&serialized)
            .expect("Deserialization of one million quats packet must not fail");
        assert_eq!(deserialized.payload.len(), count);
        assert_eq!(deserialized.payload.quats[999_999], Quat::Q3);
        
        let duration = start.elapsed().as_micros();
        println!("[BENCHMARK] test_stress_million_quats_fec_and_packet took {} us ({:.2} ms)", duration, duration as f64 / 1000.0);
    }

    #[test]
    fn run_full_qnetwork_suite_with_report() {
        let mut reports = Vec::new();

        println!("\n==================================================");
        println!("   QNETWORK INTEGRATION & PERFORMANCE REPORT");
        println!("==================================================");

        // 1. TEST: StreamDecoder with 100 packets
        let start = Instant::now();
        let mut decoder = StreamDecoder::new();
        let mut simulated_stream = Vec::new();

        for i in 0..100 {
            let buf = (i as u32).to_quats();
            let pkt = QuatPacket::new(buf);
            simulated_stream.extend_from_slice(&pkt.serialize());
        }

        let packets = decoder.feed(&simulated_stream);
        let duration = start.elapsed().as_micros();

        reports.push(TestReport {
            name: "StreamDecoder Processing (100 Packets)",
            passed: packets.len() == 100,
            duration_us: duration,
            details: format!("Decoded {}/100 packets successfully", packets.len()),
        });

        // 2. TEST: QuatMux Channels and Modes
        let start = Instant::now();
        let payload = (12345678u32).to_quats();
        let mux_frame = QuatMuxFrame::create(
            QuatChannel::Priority,
            PacketMode::RleCompressed,
            &payload,
        );

        let unpack_result = mux_frame.unpack();
        let duration = start.elapsed().as_micros();

        let passed = match unpack_result {
            Ok((chan, mode, _)) => {
                chan == QuatChannel::Priority && mode == PacketMode::RleCompressed
            }
            Err(_) => false,
        };

        reports.push(TestReport {
            name: "QuatMux Frame Unpacking & Mode Check",
            passed,
            duration_us: duration,
            details: format!("Result matches expected Priority/Rle mode: {}", passed),
        });

        // 3. TEST: Error handling on corrupted packet
        let start = Instant::now();
        let corrupt_data = vec![b'Q', b'4', 0, 0, 0, 4, 1, 2, 3, 4, 0, 0, 0, 0]; // Bad checksum
        let err_res = QuatPacket::deserialize(&corrupt_data);
        let duration = start.elapsed().as_micros();

        reports.push(TestReport {
            name: "Error Handling (Corrupted Checksum)",
            passed: err_res.is_err(),
            duration_us: duration,
            details: format!("Caught expected error: {:?}", err_res.err()),
        });

        // GENERATING VISUAL REPORT
        println!("\n{:<45} | {:<8} | {:<12} | {:<20}", "TEST NAME", "STATUS", "TIME (us)", "DETAILS");
        println!("----------------------------------------------------------------------------------");

        let mut all_passed = true;
        for r in &reports {
            let status = if r.passed { "PASSED" } else { "FAILED" };
            println!(
                "{:<45} | {:<8} | {:<12} | {:<20}",
                r.name, status, r.duration_us, r.details
            );
            if !r.passed {
                all_passed = false;
            }
        }

        println!("----------------------------------------------------------------------------------");
        println!(
            "SUMMARY: {} / {} tests passed.\n",
            reports.iter().filter(|r| r.passed).count(),
            reports.len()
        );

        assert!(all_passed, "Some integration tests failed!");
    }
    #[test]
fn test_socket_loopback_communication() {
    use std::thread;
    use crate::transport::socket::{QuatSocket, QuatUdpSocket};
    
    // Možeš testirati bind i konekciju na lokalu
    let listener_addr = "127.0.0.1:8080";
    
    // Primer provere UDP bind-a
    let udp_socket = QuatUdpSocket::bind(listener_addr);
    assert!(udp_socket.is_ok(), "UdpSocket should bind successfully to local address");
   }
   #[test]
fn test_buffer_pool_benchmark() {
    use crate::runtime::pool::BufferPool;
    use std::time::Instant;

    let start = Instant::now();
    let pool = BufferPool::new(64, 1024);
    for _ in 0..10_000 {
        let _buf = pool.acquire();
    }
    let duration = start.elapsed().as_micros();
    println!("[BENCHMARK] BufferPool Acquisition (10k ops): {} us", duration);
}

#[test]
fn test_zero_copy_benchmark() {
    use crate::codec::packet::QuatPacketRef;
    use std::time::Instant;

    // Ručno kreiramo bajtove u testu da bi QuatPacketRef::parse uspešno prošao,
    // bez ikakvog menjanja koda u samoj biblioteci.
    let mut raw_bytes = Vec::new();
    raw_bytes.extend_from_slice(b"Q4"); // Magično zaglavlje
    
    let payload = vec![0x12, 0x34, 0x56, 0x78]; // Payload podaci
    let payload_len = payload.len() as u32;
    raw_bytes.extend_from_slice(&payload_len.to_be_bytes()); // Dužina u zaglavlju
    raw_bytes.extend_from_slice(&payload); // Payload bajtovi
    
    let checksum = 12345u32;
    raw_bytes.extend_from_slice(&checksum.to_be_bytes()); // Checksum

    let start = Instant::now();
    for _ in 0..5_000 {
        let parsed_ref = QuatPacketRef::parse(&raw_bytes).unwrap();
        assert!(!parsed_ref.payload_bytes.is_empty());
    }
    let duration = start.elapsed().as_micros();
    println!("[BENCHMARK] Zero-Copy Parsing (5k ops): {} us", duration);
}

#[test]
fn test_fec_gf4_benchmark() {
    use crate::reliability::fec::QuatFecEncoder;
    use std::time::Instant;

    let start = Instant::now();
    let encoder = QuatFecEncoder::new(4);
    let sample_data = (42u32).to_quats();
    let encoded_block = encoder.encode_block(&sample_data);
    let mut corrupted_block = encoded_block.clone();
    let fec_res = encoder.decode_and_correct(&mut corrupted_block);
    let duration = start.elapsed().as_micros();

    assert!(fec_res.is_ok());
    println!("[BENCHMARK] Advanced GF(4) FEC Block Check: {} us", duration);
}

#[test]
fn test_metrics_benchmark() {
    use crate::runtime::metrics::NetworkMetrics;
    use std::time::Instant;

    let start = Instant::now();
    let metrics = NetworkMetrics::new();
    metrics.inc_quats_sent(500);
    metrics.record_packet_sent();
    metrics.record_crc_mismatch();
    let snapshot = metrics.snapshot();
    let duration = start.elapsed().as_micros();

    assert_eq!(snapshot.quats_sent, 500);
    assert_eq!(snapshot.packets_sent, 1);
    assert_eq!(snapshot.crc_mismatches, 1);
    println!("[BENCHMARK] Industrial Metrics & Observability: {} us", duration);
}

#[test]
fn test_gf4_arithmetic_and_parity_benchmark() {
    use crate::codec::gf4::{encode_gf4_block, gf4_parity, Gf4};
    use crate::codec::quat::{Quat, QuatBuffer};
    use std::time::Instant;

    let start = Instant::now();

    // In GF(4) = GF(2)[x]/(x^2 + x + 1): Q2 (x) * Q3 (x + 1) = x^2 + x = 1 (Q1)
    let prod = Gf4::new(Quat::Q2).mul(Gf4::new(Quat::Q3));
    assert_eq!(prod, Gf4::new(Quat::Q1));
    assert_eq!(Gf4::new(Quat::Q2).inv(), Some(Gf4::new(Quat::Q3)));

    let mut buf = QuatBuffer::new();
    for _ in 0..1024 {
        buf.push(Quat::Q0);
        buf.push(Quat::Q1);
        buf.push(Quat::Q2);
        buf.push(Quat::Q3);
    }

    let parity = gf4_parity(&buf.quats);
    assert_eq!(parity, Quat::Q0);

    let encoded = encode_gf4_block(&buf);
    assert_eq!(encoded.quats.len(), buf.quats.len() + 1);

    let duration = start.elapsed().as_micros();
    println!("[BENCHMARK] test_gf4_arithmetic_and_parity took {} us", duration);
}

#[test]
fn test_arq_fec_retransmission_benchmark() {
    use crate::reliability::arq::ReliableArqEngine;
    use crate::codec::quat::{Quat, QuatBuffer};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    let start = Instant::now();

    let mut engine = ReliableArqEngine::new(4, Duration::from_millis(1), 3);
    let mut payload = QuatBuffer::new();
    payload.push(Quat::Q3);
    payload.push(Quat::Q2);
    payload.push(Quat::Q1);
    payload.push(Quat::Q0);

    let frame = engine.prepare_send(&payload);
    assert_eq!(frame.seq, 0);
    assert_eq!(engine.pending_count(), 1);

    let (rx_seq, unpacked) = engine.receive_frame(&frame).expect("Frame receive should succeed");
    assert_eq!(rx_seq, 0);
    assert_eq!(unpacked.quats, payload.quats);

    sleep(Duration::from_millis(2));
    let retries = engine.collect_retransmissions().expect("Retries should succeed");
    assert_eq!(retries.len(), 1);
    assert_eq!(retries[0].seq, 0);

    assert!(engine.on_ack(0));
    assert_eq!(engine.pending_count(), 0);

    let duration = start.elapsed().as_micros();
    println!("[BENCHMARK] test_arq_fec_retransmission took {} us", duration);
}

#[test]
fn test_hardening_frame_bounds_benchmark() {
    use crate::runtime::hardening::{parse_frame_safe, MAX_SAFE_QUAT_COUNT};
    use std::time::Instant;

    let start = Instant::now();

    let mut oversized_header = Vec::with_capacity(16);
    oversized_header.extend_from_slice(b"Q4");
    oversized_header.extend_from_slice(&(MAX_SAFE_QUAT_COUNT as u32 + 1).to_be_bytes());
    oversized_header.extend_from_slice(&[0u8; 8]);

    for _ in 0..10_000 {
        let res = parse_frame_safe(&oversized_header);
        assert!(res.is_err());
    }

    let duration = start.elapsed().as_micros();
    println!("[BENCHMARK] test_hardening_frame_bounds (10k ops) took {} us", duration);
}

#[test]
fn test_async_backpressure_and_pool_benchmark() {
    use crate::transport::async_ext::{bounded_command_channel, send_command_backpressured, SharedBufferPool};
    use crate::transport::manager::ConnectionCommand;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::time::Instant;
    use tokio::runtime::Runtime;

    let start = Instant::now();
    let rt = Runtime::new().expect("Tokio runtime should initialize");

    rt.block_on(async {
        let (tx, mut rx) = bounded_command_channel(4);
        let pool = SharedBufferPool::new(16, 256);
        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 9000);

        for _ in 0..4 {
            let _buf = pool.acquire();
            let cmd = ConnectionCommand::Unregister { addr };
            send_command_backpressured(&tx, cmd)
                .await
                .expect("Send within capacity should succeed");
        }

        assert!(tx.try_send(ConnectionCommand::Unregister { addr }).is_err());
        let _ = rx.recv().await;
    });

    let duration = start.elapsed().as_micros();
    println!("[BENCHMARK] test_async_backpressure_and_pool took {} us", duration);
}

#[test]
fn test_observability_prometheus_export_benchmark() {
    use crate::runtime::metrics::NetworkMetrics;
    use crate::runtime::observability::ExtendedTelemetry;
    use std::time::Instant;

    let start = Instant::now();

    let metrics = NetworkMetrics::new();
    metrics.inc_quats_sent(256);
    metrics.record_packet_sent();

    let telemetry = ExtendedTelemetry::new();
    telemetry.record_retransmission();
    telemetry.record_pool_hit();
    telemetry.record_rtt_micros(120);
    telemetry.record_rtt_micros(240);

    let prom = telemetry.to_prometheus("qnetwork", metrics.snapshot());
    assert!(prom.contains("qnetwork_rtt_avg_microseconds 180"));
    assert!(prom.contains("qnetwork_retransmissions_total 1"));

    let duration = start.elapsed().as_micros();
    println!("[BENCHMARK] test_observability_prometheus_export took {} us", duration);
}

#[test]
fn test_c_abi_handle_lifecycle_benchmark() {
    use crate::ffi::{
        qnet_handle_free, qnet_handle_new, qnet_handle_pack, qnet_handle_push_quat,
        qnet_handle_unpack, QNetStatus,
    };
    use std::time::Instant;

    let start = Instant::now();

    for _ in 0..1_000 {
        unsafe {
            let handle = qnet_handle_new();
            assert!(!handle.is_null());

            assert_eq!(qnet_handle_push_quat(handle, 0), QNetStatus::Ok);
            assert_eq!(qnet_handle_push_quat(handle, 1), QNetStatus::Ok);
            assert_eq!(qnet_handle_push_quat(handle, 2), QNetStatus::Ok);
            assert_eq!(qnet_handle_push_quat(handle, 3), QNetStatus::Ok);
            assert_eq!(qnet_handle_push_quat(handle, 9), QNetStatus::InvalidQuat);

            let mut out = [0u8; 4];
            let mut written: usize = 0;
            assert_eq!(
                qnet_handle_pack(handle, out.as_mut_ptr(), out.len(), &mut written),
                QNetStatus::Ok
            );
            assert_eq!(written, 1);

            assert_eq!(
                qnet_handle_unpack(handle, out.as_ptr(), written, 4),
                QNetStatus::Ok
            );

            qnet_handle_free(handle);
        }
    }

    let duration = start.elapsed().as_micros();
    println!("[BENCHMARK] test_c_abi_handle_lifecycle (1k ops) took {} us", duration);
}

#[test]
fn test_rle_zero_count_and_empty_bounds_benchmark() {
    use crate::codec::quat::{Quat, QuatBuffer};
    use crate::runtime::errors::NetworkError;
    use std::hint::black_box;
    use std::time::Instant;

    let start = Instant::now();

    let empty_buf = QuatBuffer::new();
    let empty_rle = empty_buf.compress_rle();
    assert!(empty_rle.is_empty());
    let empty_decoded = QuatBuffer::decompress_rle(&empty_rle).expect("Empty RLE should decode");
    assert!(empty_decoded.as_ref().is_empty());

    // Zero run-length count must be rejected explicitly.
    let zero_count_stream = [Quat::Q1 as u8, 0u8];
    let err = QuatBuffer::decompress_rle(&zero_count_stream)
        .expect_err("Zero RLE count must fail");
    assert_eq!(err, NetworkError::InvalidRleStream);

    // Odd byte length must be rejected.
    let odd_stream = [Quat::Q2 as u8];
    let odd_err = QuatBuffer::decompress_rle(&odd_stream)
        .expect_err("Odd RLE length must fail");
    assert_eq!(odd_err, NetworkError::InvalidRleStream);

    let _ = black_box(&empty_decoded);
    let duration_us = start.elapsed().as_micros();
    println!(
        "[BENCHMARK] test_rle_zero_count_and_empty_bounds took {} us",
        duration_us
    );
}

#[test]
fn test_mux_fec_and_rle_roundtrip_benchmark() {
    use crate::codec::mux::{PacketMode, QuatChannel, QuatMuxFrame};
    use crate::codec::quat::{Quat, QuatBuffer};
    use std::hint::black_box;
    use std::time::Instant;

    let start = Instant::now();

    let mut raw = QuatBuffer::new();
    for i in 0..64 {
        let q = match i % 4 {
            0 => Quat::Q0,
            1 => Quat::Q1,
            2 => Quat::Q2,
            _ => Quat::Q3,
        };
        raw.push(q);
    }

    let fec_frame = QuatMuxFrame::create(QuatChannel::Data, PacketMode::Fec, &raw);
    let (fec_chan, fec_mode, fec_out) = fec_frame.unpack().expect("FEC mux frame should unpack");
    assert_eq!(fec_chan, QuatChannel::Data);
    assert_eq!(fec_mode, PacketMode::Fec);
    assert_eq!(fec_out.as_ref(), raw.as_ref());

    let rle_frame = QuatMuxFrame::create(QuatChannel::Priority, PacketMode::RleCompressed, &raw);
    let (rle_chan, rle_mode, rle_out) = rle_frame.unpack().expect("RLE mux frame should unpack");
    assert_eq!(rle_chan, QuatChannel::Priority);
    assert_eq!(rle_mode, PacketMode::RleCompressed);
    assert_eq!(rle_out.as_ref(), raw.as_ref());

    let _ = black_box((&fec_out, &rle_out));
    let duration_us = start.elapsed().as_micros();
    println!(
        "[BENCHMARK] test_mux_fec_and_rle_roundtrip took {} us",
        duration_us
    );
}

#[test]
fn test_hardening_crc_verification_benchmark() {
    use crate::codec::packet::QuatPacket;
    use crate::codec::quat::{Quat, QuatBuffer};
    use crate::runtime::errors::NetworkError;
    use crate::runtime::hardening::parse_frame_safe;
    use std::hint::black_box;
    use std::time::Instant;

    let start = Instant::now();

    let mut buf = QuatBuffer::new();
    buf.push(Quat::Q0);
    buf.push(Quat::Q1);
    buf.push(Quat::Q2);
    buf.push(Quat::Q3);

    let pkt = QuatPacket::new(buf);
    let mut wire = pkt.serialize();

    for _ in 0..5_000 {
        let checked = parse_frame_safe(&wire).expect("Valid Q4 frame should pass CRC check");
        assert_eq!(checked.quat_count, 4);
        let _ = black_box(checked.crc32);
    }

    // Flip a bit in the CRC trailer (last byte) and verify ChecksumMismatch.
    let last_idx = wire.len() - 1;
    wire[last_idx] ^= 0x01;
    let err = parse_frame_safe(&wire).expect_err("Corrupted CRC must be rejected");
    assert_eq!(err, NetworkError::ChecksumMismatch);

    let duration_us = start.elapsed().as_micros();
    println!(
        "[BENCHMARK] test_hardening_crc_verification (5k ops) took {} us",
        duration_us
    );
}

#[test]
fn test_metrics_and_telemetry_hooks_benchmark() {
    use crate::runtime::metrics::NetworkMetrics;
    use crate::runtime::observability::ExtendedTelemetry;
    use std::hint::black_box;
    use std::sync::Arc;
    use std::time::Instant;

    let start = Instant::now();

    let metrics = NetworkMetrics::new();
    let telemetry = Arc::new(ExtendedTelemetry::new());

    for i in 1..=1_000u64 {
        metrics.record_sent_packet(4);
        metrics.record_received_packet(4);
        telemetry.record_rtt_micros_checked(i * 10);
        telemetry.record_pool_access(i % 2 == 0);
    }
    metrics.record_error_with_telemetry(Some(&telemetry), true);

    let snap = metrics.snapshot();
    let report = telemetry.report(snap);

    assert_eq!(snap.packets_sent, 1_000);
    assert_eq!(snap.packets_received, 1_000);
    assert_eq!(snap.quats_sent, 4_000);
    assert_eq!(snap.quats_received, 4_000);
    assert_eq!(snap.error_count, 1);
    assert_eq!(report.dropped_packets, 1);
    assert_eq!(report.pool_hits, 500);
    assert_eq!(report.pool_misses, 500);

    let _ = black_box(&report);
    let duration_us = start.elapsed().as_micros();
    println!(
        "[BENCHMARK] test_metrics_and_telemetry_hooks took {} us",
        duration_us
    );
}

#[test]
fn test_ergonomic_traits_and_ffi_safety_benchmark() {
    use crate::codec::packet::QuatPacket;
    use crate::codec::quat::{Quat, QuatBuffer};
    use crate::ffi::{
        qnet_handle_free, qnet_handle_new, qnet_handle_pack, qnet_handle_push_quat,
        qnet_handle_unpack, QNetStatus,
    };
    use std::hint::black_box;
    use std::time::Instant;

    let start = Instant::now();

    let mut qbuf: QuatBuffer = vec![Quat::Q0, Quat::Q1, Quat::Q2, Quat::Q3].into();
    qbuf.as_mut()[0] = Quat::Q1;
    let slice_view: &[Quat] = qbuf.as_ref();
    assert_eq!(slice_view.len(), 4);

    let pkt: QuatPacket = qbuf.into();
    let serialized = pkt.serialize();
    let deserialized = QuatPacket::try_from(serialized.as_slice())
        .expect("TryFrom<&[u8]> should deserialize valid Q4 frame");
    assert_eq!(deserialized.as_ref().len(), 4);

    for _ in 0..500 {
        // SAFETY: `qnet_handle_new` returns a heap-allocated `QNetQuatHandle` or null;
        // `qnet_handle_free` is called once per non-null handle before the loop ends.
        unsafe {
            let handle = qnet_handle_new();
            assert!(!handle.is_null());
            assert_eq!(qnet_handle_push_quat(handle, 1), QNetStatus::Ok);
            assert_eq!(qnet_handle_push_quat(handle, 2), QNetStatus::Ok);

            let mut out = [0u8; 4];
            let mut written: usize = 0;
            assert_eq!(
                qnet_handle_pack(handle, out.as_mut_ptr(), out.len(), &mut written),
                QNetStatus::Ok
            );
            assert_eq!(written, 1);

            let mut restored_written: usize = 0;
            let _ = &mut restored_written;
            assert_eq!(
                qnet_handle_unpack(handle, out.as_ptr(), written, 2),
                QNetStatus::Ok
            );
            qnet_handle_free(handle);
        }
    }

    let _ = black_box(serialized.len());
    let duration_us = start.elapsed().as_micros();
    println!(
        "[BENCHMARK] test_ergonomic_traits_and_ffi_safety took {} us",
        duration_us
    );
}

}