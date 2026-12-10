# qnetwork

`qnetwork` is a lightweight, custom networking library written in Rust. It enables packet serialization, stream parsing, and Forward Error Correction (FEC) designed around **Quats** (2-bit quaternary values: `Q0`, `Q1`, `Q2`, `Q3`).

---

## Key Features

* **Quat Data Representation**: Custom 2-bit values packed efficiently into bytes (4 quats per byte).
* **Forward Error Correction (FEC)**: Built-in Hamming(7,4) encoding and single-bit auto-correction (`pack_with_fec` / `decode_fec_byte`).
* **Run-Length Encoding (RLE)**: Lossless compression stream for repeating Quat sequences (`compress_rle` / `decompress_rle`).
* **Packet Framing (`QuatPacket`)**: Structured binary packets with a `"Q4"` magic header, payload length, and checksum validation.
* **Stream Decoder (`StreamDecoder`)**: Handles incoming network buffer streams over TCP/IP sockets, auto-detecting framing boundaries and extracting valid packets.
* **Multiplexing & Channels (`QuatMuxFrame`)**: Supports multi-channel routing (Control, Data, Priority, Custom) and packet execution modes (Raw, FEC, RLE).
* **C / C++ / C# Interoperability**: Native C-FFI bindings (`cdylib`) allowing seamless integration with C, C++, and .NET applications.
* **Custom Serialization Trait (`QuatSerde`)**: Built-in implementations for data types like `u32`.
* **`Async I/O Support`**: Tokio-powered asynchronous networking support (`AsyncQuatSocket`) for non-blocking high-concurrency stream operations.
* **`Reliable UDP (ARQ)`**: Built-in reliability layer over standard UDP for sequence tracking and packet transmission management.
* **`Advanced FEC Parity`**: Extended block-level XOR parity generation (`generate_parity_packet`) for recovering lost data packages.
* **`Standard CRC32 Support`**: Alternative standard polynomial checksum calculations (`calculate_crc32`) alongside custom checksum algorithms for robust integrity verification.
* **Buffer Pooling**: High-performance buffer recycling mechanism (`BufferPool`) designed to eliminate heap allocations and reduce memory fragmentation.
* **Zero-Copy Deserialization**: Ultra-fast packet parsing (`QuatPacketRef`) operating directly over raw network byte slices without unnecessary data copying.
* **Observability & Metrics**: Thread-safe atomic metrics collection (`NetworkMetrics`) for real-time tracking of transferred quats, packets, errors, and CRC mismatches.
* **GF(4) Quaternary Algebra (`Gf4`)**: True Galois field arithmetic (`GF(2)[x]/(x^2 + x + 1)`) with addition, multiplication, multiplicative inverse, parity calculation, and linear combinations over 2-bit quaternary states.
* **ARQ + FEC Reliable Transport (`ReliableArqEngine`)**: Sequence-numbered frame tracking, ACK handling, exponential backoff retransmissions, and FEC-protected payload encoding/decoding.
* **Protocol Hardening & Bounds Checking (`parse_frame_safe`)**: Safe wire-frame validation with strict frame/quat size limits and overflow-checked length calculations without panicking on malformed input.
* **Backpressure & Async Pool Helpers (`bounded_command_channel`, `SharedBufferPool`)**: Bounded Tokio command channels to prevent unbounded memory growth under load alongside reusable pooled buffers.
* **Extended Telemetry & Prometheus Export (`ExtendedTelemetry`)**: Atomic tracking of retransmissions, dropped packets, buffer pool hits/misses, and RTT microseconds with Prometheus/OpenMetrics text export.
* **Hardened C ABI (`QNetStatus`, `qnet_handle_*`)**: Panic-safe `extern "C"` handle lifecycle with explicit status codes, null/capacity checks, and C/C++/Python (`ctypes`) interoperability.
* **Ergonomic Standard Traits**: Idiomatic `Default`, `AsRef`/`AsMut`, `From`/`TryFrom`, and `FromIterator` implementations on core quaternary buffers, packets, channels, and modes.
* **Property-Based & Practical Examples**: `proptest` invariants covering round-trips, stream chunking, GF(4) identities, and malformed inputs, paired with standalone runnable examples in `examples/`.
* **Strict Bounds & CRC Enforcement**: Explicit checks against zero-length RLE runs, integer overflow, and corrupted CRC32 trailers during safe frame parsing.

---

## Safety & FFI Usage

`qnetwork` exposes `extern "C"` functions (`src/ffi.rs`) for managing quaternary buffers (`QuatBuffer`) and handles (`QNetQuathHandle`) across language boundaries (such as C or Python) and packing/unpacking byte streams.

### Caller Responsibilities
- **Pointers & lifetimes:** Pass valid, non-null, properly aligned pointers to initialized buffers/handles, avoid dangling pointers or double frees, and respect borrow/lifetime rules while handles or buffers are in use.
- **Output buffers & lengths:** Ensure `out_buf` is non-null and has at least `out_capacity` writable bytes when packing, and that `packed_ptr` is non-null and valid for `packed_len` readable bytes when `packed_len > 0` during unpacking.
- **Unwinding & status codes:** FFI entry points wrap panic-prone work in `catch_unwind` and return status codes (`QNetStatus` or legacy integer codes), but callers must still uphold pointer validity and ownership invariants.

For module-level `unsafe` contracts and invariants, see [SAFETY.md](SAFETY.md).

---

## Licensing

This project is dual-licensed:

* **Open Source (AGPLv3):** Free to use for open-source projects. If you use or modify this library in your software or network service, your source code must also be open-source under AGPLv3.
* **Commercial License:** Required if you want to use `qnetwork` in closed-source or proprietary commercial software without AGPLv3 restrictions.

For commercial licensing, contact: **strahinjastojanovic826@gmail.com**

---

## Benchmark

| Benchmark / Test | Time | Operations / Notes | Status |
| :--- | :--- | :--- | :--- |
| Advanced GF(4) FEC Block Check | `22 us` | Benchmark | `ok` |
| `test_fec_error_correction` | `2 us` | Benchmark | `ok` |
| `test_ergonomic_traits_and_ffi_safety` | `746 us` | Benchmark | `ok` |
| `test_metrics_and_telemetry_hooks` | `73 us` | Benchmark | `ok` |
| `test_hardening_frame_bounds` | `709 us` | `10k ops` | `ok` |
| `test_gf4_arithmetic_and_parity` | `324 us` | Benchmark | `ok` |
| `test_async_backpressure_and_pool` | `1034 us` | Benchmark | `ok` |
| StreamDecoder Processing | `676 us` | `100 packets` — Decoded 100/100 packets successfully | `PASSED` |
| QuatMux Frame Unpacking & Mode Check | `17 us` | Result matches expected Priority/Rle mode: true | `PASSED` |
| Error Handling (Corrupted Checksum) | `1 us` | Caught expected error: Some(ChecksumMismatch) | `PASSED` |
| `test_c_abi_handle_lifecycle` | `1683 us` | `1k ops` | `ok` |
| BufferPool Acquisition | `1673 us` | `10k ops` | `ok` |
| `test_arq_fec_retransmission` | `2203 us` | Benchmark | `ok` |
| Industrial Metrics & Observability | `0 us` | Benchmark | `ok` |
| `test_mux_fec_and_rle_roundtrip` | `64 us` | Benchmark | `ok` |
| `test_hardening_crc_verification` | `3010 us` | `5k ops` | `ok` |
| `test_observability_prometheus_export` | `18 us` | Benchmark | `ok` |
| `test_quat_serde_u32` | `2 us` | Benchmark | `ok` |
| `test_rle_compression_roundtrip` | `15 us` | Benchmark | `ok` |
| `test_rle_zero_count_and_empty_bounds` | `1 us` | Benchmark | `ok` |
| `test_stream_decoder` | `16 us` | Benchmark | `ok` |
| Zero-Copy Parsing | `601 us` | `5k ops` | `ok` |
| `test_stress_million_quats_fec_and_packet` | `92958 us` (`92.96 ms`) | Stress benchmark | `ok` |

### Integration Suite Report (`run_full_qnetwork_suite_with_report`)

| Integration Test Name | Status | Time (us) | Details |
| :--- | :---: | :---: | :--- |
| `StreamDecoder Processing (100 Packets)` | `PASSED` | `486` | Decoded 100/100 packets successfully |
| `QuatMux Frame Unpacking & Mode Check` | `PASSED`| `9` | Result matches expected Priority/Rle mode: `true` |
| `Error Handling (Corrupted Checksum)` | `PASSED` | `0` | Caught expected error: `Some(ChecksumMismatch)` |

# With release:

| Benchmark / Test | Time (`us`) | Status / Notes |
| :--- | :---: | :--- |
| `test_fec_error_correction` | `6` | `[BENCHMARK]` / `ok` (`test_fec_error_correction_benchmark`) |
| Advanced GF(4) FEC Block Check | `0` | `[BENCHMARK]` |
| BufferPool Acquisition (10k ops) | `231` | `[BENCHMARK]` / `ok` (`test_buffer_pool_benchmark`) |
| StreamDecoder Processing (100 Packets) | `92` | `PASSED` — Decoded 100/100 packets successfully |
| QuatMux Frame Unpacking & Mode Check | `1` | `PASSED` — Result matches expected Priority/Rle mode: true |
| Error Handling (Corrupted Checksum) | `0` | `PASSED` — Caught expected error: Some(ChecksumMismatch) |
| `test_async_backpressure_and_pool` | `561` | `[BENCHMARK]` / `ok` (`test_async_backpressure_and_pool_benchmark`) |
| `test_gf4_arithmetic_and_parity` | `35` | `[BENCHMARK]` / `ok` (`test_gf4_arithmetic_and_parity_benchmark`) |
| `test_ergonomic_traits_and_ffi_safety` | `201` | `[BENCHMARK]` / `ok` (`test_ergonomic_traits_and_ffi_safety_benchmark`) |
| `test_hardening_crc_verification` (5k ops) | `34` | `[BENCHMARK]` / `ok` (`test_hardening_crc_verification_benchmark`) |
| `test_hardening_frame_bounds` (10k ops) | `0` | `[BENCHMARK]` / `ok` (`test_hardening_frame_bounds_benchmark`) |
| `test_metrics_and_telemetry_hooks` | `13` | `[BENCHMARK]` / `ok` (`test_metrics_and_telemetry_hooks_benchmark`) |
| `test_c_abi_handle_lifecycle` (1k ops) | `316` | `[BENCHMARK]` / `ok` (`test_c_abi_handle_lifecycle_benchmark`) |
| `test_fec_gf4_benchmark` | — | `ok` (`test_fec_gf4_benchmark`) |
| Industrial Metrics & Observability | `0` | `[BENCHMARK]` / `ok` (`test_metrics_benchmark`) |
| `test_arq_fec_retransmission` | `2040` | `[BENCHMARK]` / `ok` (`test_arq_fec_retransmission_benchmark`) |
| `test_mux_fec_and_rle_roundtrip` | `8` | `[BENCHMARK]` / `ok` (`test_mux_fec_and_rle_roundtrip_benchmark`) |
| `run_full_qnetwork_suite_with_report` | — | `ok` (`test_run_full_qnetwork_suite_with_report`) |
| `test_observability_prometheus_export` | `3` | `[BENCHMARK]` / `ok` (`test_observability_prometheus_export_benchmark`) |
| `test_quat_serde_u32` | `0` | `[BENCHMARK]` / `ok` (`test_quat_serde_u32_benchmark`) |
| `test_rle_compression_roundtrip` | `2` | `[BENCHMARK]` / `ok` (`test_rle_compression_roundtrip_benchmark`) |
| `test_rle_zero_count_and_empty_bounds` | `0` | `[BENCHMARK]` / `ok` (`test_rle_zero_count_and_empty_bounds_benchmark`) |
| `test_stream_decoder` | `1` | `[BENCHMARK]` / `ok` (`test_stream_decoder_benchmark`) |
| Zero-Copy Parsing (5k ops) | `0` | `[BENCHMARK]` / `ok` (`test_zero_copy_benchmark`) |
| `test_socket_loopback_communication` | — | `ok` (`test_socket_loopback_communication`) |
| `test_stress_million_quats_fec_and_packet` | `7749` (`7.75 ms`) | `[BENCHMARK]` / `ok` (`test_stress_million_quats_fec_and_packet_benchmark`) |

---

## Feedback & Contributing

Feedback, bug reports, and feature requests are very welcome!

* **Bug reports & Feature suggestions**: Please open an issue on the GitHub Issues tab.
* **Code contributions**: Feel free to fork the repository and submit a Pull Request.

---

## Examples

Run any of the examples below using Cargo:

```bash
cargo run --example <example_name>
```

### 1. Quaternary Packing & Q4 Wire Frame (`basic_quat_packing`)

Demonstrates converting a `u32` value into quaternary (`Q0`–`Q3`) values, packing quats into bytes, serializing a `Q4` wire frame with CRC, and verifying safe frame bounds and round-trip integrity.

```bash
cargo run --example basic_quat_packing
```

**Key highlights from output:**
- Converts `0x1B27A40C` (`u32`) into 16 quats (`00=Q0`, `01=Q1`, `10=Q2`, `11=Q3`) and displays the first 8 quats (`[Q0, Q1, Q2, Q3, Q0, Q2, Q1, Q3]`).
- Packs 16 quats into 4 bytes (75.0% savings compared to 1 byte/quat = 16 bytes).
- Serializes a 14-byte `Q4` frame (`'Q4'` header + length + payload + CRC32) and verifies frame check (`quat_count=16`, `payload_bytes=4`, `crc32=0xDFA63661`) and round-trip restoration (`0x1B27A40C`).

### 2. Mux Channels, RLE Compression & GF(4) FEC (`mux_rle_fec`)

Demonstrates creating a `QuatBuffer`, compressing with RLE, checking GF(4) parity, and multiplexing frames across channels with different modes.

```bash
cargo run --example mux_rle_fec
```

**Key highlights from output:**
- Creates a `QuatBuffer` with 44 quats and RLE-compresses them into 6 `[quat, count]` pairs (12 bytes), decompressing back to 44 quats.
- Runs GF(4) check (`Q2 * Q3 = Q1`, block parity quat `Q1`, encoded length `45`).
- Verifies multiplexed frames across `Control` (`Raw`, 22 wire bytes), `Priority` (`RleCompressed`, 23 wire bytes), and `Data` (`Fec`, 22 wire bytes), each unpacking 44 quats.

### 3. Fragmented Byte Stream & StreamDecoder (`stream_framing`)

Demonstrates serializing multiple packets into a byte stream with leading noise bytes, feeding it in small 3-byte chunks into `StreamDecoder`, and reassembling packets cleanly.

```bash
cargo run --example stream_framing
```

**Key highlights from output:**
- Prepares 3 packets (4, 6, and 8 quats -> 11, 12, and 12 serialized wire bytes) and prepends 4 noise bytes (total stream size: 39 bytes).
- Feeds 3-byte chunks into the decoder, buffering partial data until complete packets are decoded (at chunks #5, #9, and #13).
- Verifies all 3 reassembled packets match their expected quat sequences.

### 4. BufferPool, Metrics & Prometheus Telemetry (`telemetry_and_pool`)

Demonstrates `BufferPool` allocation/hit-miss behavior, `NetworkMetrics` and `ExtendedTelemetry` tracking, error/packet counters, and exporting metrics in Prometheus exposition format.

```bash
cargo run --example telemetry_and_pool
```

**Key highlights from output:**
- Initializes `BufferPool` (`initial capacity=4`, `buffer_size=256`), `NetworkMetrics`, and `ExtendedTelemetry`, running 5 iterations (`rtt_us` from `150` to `750`, `total_quats_sent` up to `80`, with `pool_hit_expected=false` on iteration #5).
- Records 1 CRC mismatch and 1 dropped packet event (`packets_sent=5`, `packets_received=5`, `errors=2`, `pool_hits=9`, `pool_misses=1`, `last_rtt_us=750`, `avg_rtt_us=450`).
- Outputs Prometheus counter and gauge metrics (`qnetwork_quats_sent_total`, `qnetwork_quats_received_total`, `qnetwork_packets_sent_total`, `qnetwork_packets_received_total`, `qnetwork_errors_total`, `qnetwork_crc_mismatches_total`, `qnetwork_retransmissions_total`, `qnetwork_dropped_packets_total`, `qnetwork_pool_hits_total`, `qnetwork_pool_misses_total`, `qnetwork_rtt_last_microseconds`, `qnetwork_rtt_avg_microseconds`).

---

## Frame Structure

Each serialized packet follows a strict frame format:

| Offset (Bytes) | Field | Description |
| :--- | :--- | :--- |
| `0..2` | **Magic Header** | Always ASCII `b"Q4"` |
| `2..6` | **Quat Count** | Big-endian `u32` representing total quats |
| `6..N` | **Packed Payload** | Data payload packed into bytes |
| `N..N+4` | **Checksum** | 32-bit integrity verification checksum |

---

# Project Structure

```text
qnetwork/
├── Cargo.toml
├── README.md
├── SAFETY.md
├── src/
│   ├── lib.rs
│   ├── ffi.rs
│   ├── codec/
│   │   ├── quat.rs
│   │   ├── serde.rs
│   │   ├── packet.rs
│   │   ├── stream.rs
│   │   ├── gf4.rs
│   │   └── mux.rs
│   ├── reliability/
│   │   ├── fec.rs
│   │   ├── arq.rs
│   │   └── reliable.rs
│   ├── transport/
│   │   ├── socket.rs
│   │   ├── manager.rs
│   │   └── async_ext.rs
│   └── runtime/
│       ├── errors.rs
│       ├── pool.rs
│       ├── hardening.rs
│       ├── metrics.rs
│       └── observability.rs
├── tests/
│   └── prop.rs
└── examples/
    ├── basic_quat_packing.rs
    ├── mux_rle_fec.rs
    ├── stream_framing.rs
    └── telemetry_and_pool.rs
```

## What Each File Does

* **`Cargo.toml`**: Defines the Rust crate manifest, dependencies (`tokio`), dev-dependencies (`proptest`), and test/example targets.
* **`README.md`**: Provides the main `qnetwork` documentation, feature overview, usage snippets, FFI notes, and licensing info.
* **`SAFETY.md`**: Documents safety requirements, contracts, and invariants for `unsafe` blocks, raw pointers, and the C ABI (`ffi.rs` and `pool.rs`).
* **`src/lib.rs`**: Serves as the crate root wiring submodules together, along with integration tests and timing benchmarks (`#[test]` + `Instant`).
* **`src/ffi.rs`**: Exposes the C/Python-compatible FFI layer (`extern "C"`), `QNetStatus` codes, `catch_unwind` panic guards, and handle functions (`qnet_handle_*`) for quaternary buffers.
* **`src/codec/quat.rs`**: Defines the quaternary `Quat` type (`Q0..=Q3` as 2-bit values), `QuatBuffer`, byte packing/unpacking (`pack`/`unpack`), RLE compression/decompression, and `Deref`/`DerefMut` traits.
* **`src/codec/serde.rs`**: Defines the `QuatSerde` trait for converting values to and from quaternary buffers (such as `u32` to 16 quats and back).
* **`src/codec/packet.rs`**: Defines `QuatPacket` (`Q4` frame serialization with length and CRC32/checksum, deserialization, and parity packets) and zero-copy `QuatPacketRef`.
* **`src/codec/stream.rs`**: Implements `StreamDecoder` backed by a `VecDeque<u8>` buffer to reassemble `Q4` packets from fragmented byte streams and skip non-header bytes.
* **`src/codec/gf4.rs`**: Implements `GF(4)` finite-field arithmetic (`Gf4` addition, multiplication, and inverse), parity calculation (`gf4_parity`), linear combinations, and `encode_gf4_block`.
* **`src/codec/mux.rs`**: Defines channels (`QuatChannel`), packet modes (`PacketMode`: `Raw`, `Fec`, `RleCompressed`), and `QuatMuxFrame` for multiplexing and unpacking frames.
* **`src/reliability/fec.rs`**: Defines `QuatFecEncoder` for generating parity quats and checking/correcting errors across quaternary blocks.
* **`src/reliability/arq.rs`**: Defines `ArqFrame`, `PendingEntry`, and `ReliableArqEngine` for sequence numbering, pending frame tracking, `ACK` handling, backoff, and retransmissions.
* **`src/reliability/reliable.rs`**: Implements `ReliableUdpSocket` combining UDP transport with ARQ sequences, `ACK` handling, and retransmissions.
* **`src/transport/socket.rs`**: Provides synchronous `QuatSocket` (TCP stream + `StreamDecoder`) and `QuatUdpSocket` (UDP send/receive of `QuatPacket` frames), plus async `AsyncQuatSocket` over `tokio` TCP streams.
* **`src/transport/manager.rs`**: Defines `ConnectionCommand` and the async `ConnectionManager` actor managing connections (`Register`, `Unregister`, `SendTo`, `Broadcast`) over `tokio::sync::mpsc`.
* **`src/transport/async_ext.rs`**: Provides async backpressure helpers (`bounded_command_channel`, `send_command_backpressured`) and `SharedBufferPool`.
* **`src/runtime/errors.rs`**: Defines `NetworkError`, `Display` formatting, `std::error::Error`, and `From<std::io::Error>`.
* **`src/runtime/pool.rs`**: Defines `BufferPool` and `PooledBuffer` with automatic pool return on `Drop` to reduce heap allocations.
* **`src/runtime/hardening.rs`**: Defines safety limits (`MAX_SAFE_QUAT_COUNT`, `MAX_SAFE_FRAME_BYTES`), `CheckedFrameHeader`, and `parse_frame_safe` for panic-free header, bounds, and CRC32 checks.
* **`src/runtime/metrics.rs`**: Defines `NetworkMetrics` with `AtomicU64` counters and `MetricsSnapshot` for thread-safe metrics collection.
* **`src/runtime/observability.rs`**: Defines `ExtendedTelemetry` (retransmissions, dropped packets, pool hits/misses, RTT stats), `TelemetryReport`, and Prometheus / OpenMetrics export (`to_prometheus`).
* **`tests/prop.rs`**: Contains property-based tests (`proptest`) for round-trip invariants (`pack`/`unpack`, RLE, `u32` serde, `Q4` packets, `StreamDecoder` chunks, `QuatMuxFrame`, `GF(4)` identities, and arbitrary bytes).
* **`examples/*.rs`**: Contains standalone runnable examples with `println!` output (`basic_quat_packing.rs`, `mux_rle_fec.rs`, `stream_framing.rs`, `telemetry_and_pool.rs`) demonstrating practical usage.

---

## Quickstart & Usage

### 1. Cargo.toml
Add `qnetwork` to your project dependencies:

```toml
[dependencies]
qnetwork = "0.8.0"
```

### 2. Serialization and Packet Building

```rust
use qnetwork::codec::packet::QuatPacket;
use qnetwork::codec::quat::QuatBuffer;
use qnetwork::codec::serde::QuatSerde;
use qnetwork::runtime::errors::NetworkError;

fn main() -> Result<(), NetworkError> {
    // Convert a u32 number into a QuatBuffer
    let number: u32 = 42;
    let quat_buf = number.to_quats();

    // Wrap in a QuatPacket and serialize to raw bytes
    let packet = QuatPacket::new(quat_buf);
    let raw_bytes: Vec<u8> = packet.serialize();

    // Deserialize back from raw bytes
    let deserialized_packet = QuatPacket::deserialize(&raw_bytes)?;

    // Read value back using QuatSerde
    let restored_number = u32::from_quats(&deserialized_packet.payload)?;
    assert_eq!(number, restored_number);

    Ok(())
}
```

### 3. Stream Parsing over TCP Sockets

```rust
use qnetwork::codec::packet::QuatPacket;
use qnetwork::codec::stream::StreamDecoder;

fn process_incoming_data(decoder: &mut StreamDecoder, chunk: &[u8]) {
    // Feed raw socket chunks into the stream decoder
    let packets: Vec<QuatPacket> = decoder.feed(chunk);

    for packet in packets {
        println!("Received valid QuatPacket with {} quats", packet.payload.len());
    }
}
```

### 4. Error Correction via FEC (Hamming 7,4)

```rust
use qnetwork::codec::quat::{Quat, QuatBuffer};

fn main() {
    let mut buffer = QuatBuffer::new();
    buffer.push(Quat::Q3);
    buffer.push(Quat::Q1);

    // Encode payload with Hamming(7,4) parity bits
    let encoded_bytes = buffer.pack_with_fec();

    // Auto-correct single-bit flip on receiver side
    let raw_received_byte = encoded_bytes[0] ^ 0b00000010; // Corrupt 1 bit
    let corrected_nibble = QuatBuffer::decode_fec_byte(raw_received_byte);

    println!("Successfully corrected error! Decoded nibble: {:b}", corrected_nibble);
}

```

### 5. RLE Data Compression

```rust
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::runtime::errors::NetworkError;

fn main() -> Result<(), NetworkError> {
    let mut buffer = QuatBuffer::new();
    for _ in 0..100 {
        buffer.push(Quat::Q0);
    }

    // Compress repetitive quats
    let compressed = buffer.compress_rle();
    println!("Compressed 100 quats to {} bytes!", compressed.len());

    // Decompress back
    let restored = QuatBuffer::decompress_rle(&compressed)?;
    assert_eq!(buffer.quats, restored.quats);

    Ok(())
}

```
### 6. Fast UDP Communication

```rust
use qnetwork::codec::packet::QuatPacket;
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::runtime::errors::NetworkError;
use qnetwork::transport::socket::QuatUdpSocket;

fn main() -> Result<(), NetworkError> {
    // Bind UDP socket
    let socket = QuatUdpSocket::bind("127.0.0.1:8080")?;

    // Prepare packet
    let mut buffer = QuatBuffer::new();
    buffer.push(Quat::Q2);
    let packet = QuatPacket::new(buffer);

    // Send packet to remote endpoint
    socket.send_to(&packet, "127.0.0.1:8081")?;

    Ok(())
}

```

### 7. Mutex channel

```rust
use qnetwork::codec::mux::{PacketMode, QuatChannel, QuatMuxFrame};
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::runtime::errors::NetworkError;

fn main() -> Result<(), NetworkError> {
    // 1. Data preparation
    let mut buffer = QuatBuffer::new();
    buffer.push(Quat::Q3);
    buffer.push(Quat::Q1);
    buffer.push(Quat::Q0);

    // 2. Creating a multiplexed frame (Channel + Mode)
    let mux_frame = QuatMuxFrame::create(
        QuatChannel::Priority,
        PacketMode::RleCompressed,
        &buffer,
    );

    // 3. Serialization to bytes for network transmission
    let raw_bytes = mux_frame.packet.serialize();

    // --- (Network transmission) ---

    // 4. Reception and deserialization on the other side
    let received_packet = QuatPacket::deserialize(&raw_bytes)?;

    // Wrap the received packet back into a Mux frame for unpacking
    let reconstructed_frame = QuatMuxFrame {
        channel: QuatChannel::Control, // Temporary, will be overwritten
        mode: PacketMode::Raw,
        packet: received_packet,
    };

    // 5. Unpacking the frame and reading channel and mode
    let (channel, mode, payload) = reconstructed_frame.unpack()?;

    println!("Successfully received!");
    println!("- Channel: {:?}", channel);
    println!("- Mode: {:?}", mode);
    println!("- Number of quats in payload: {}", payload.len());

    Ok(())
}

```

### 8. High-Performance Buffer Pooling

```rust
use qnetwork::codec::mux::{PacketMode, QuatChannel, QuatMuxFrame};
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::runtime::errors::NetworkError;
use qnetwork::runtime::pool::BufferPool;

fn main() {
    // Create a buffer pool with capacity for 64 buffers of 1024 bytes each
    let pool = BufferPool::new(64, 1024);

    // Acquire a reusable buffer from the pool (avoids heap allocations)
    let mut pooled_buf = pool.acquire();
    
    if let Some(buf) = &mut pooled_buf.buf {
        buf.extend_from_slice(b"Quaternary network payload");
        println!("Buffer acquired and used, length: {}", buf.len());
    }
    // Automatically recycled back to the pool when 'pooled_buf' goes out of scope
}
```

### 9. Zero-Copy Packet Parsing

```rust
use qnetwork::codec::packet::{QuatPacket, QuatPacketRef};
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::runtime::errors::NetworkError;

fn main() -> Result<(), NetworkError> {
    let mut q_buf = QuatBuffer::new();
    q_buf.push(qnetwork::quat::Quat::Q1);
    
    let packet = QuatPacket::new(q_buf);
    let wire_bytes = packet.serialize();

    // Parse the incoming stream using zero-copy (borrowing slice data directly)
    let packet_ref = QuatPacketRef::parse(&wire_bytes)?;
    println!("Zero-copy parsed payload bytes len: {}", packet_ref.payload_bytes.len());
    println!("Checksum: {}", packet_ref.checksum);

    Ok(())
}
```

### 10. Observability & Network Metrics

```rust
use qnetwork::codec::packet::{QuatPacket, QuatPacketRef};
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::runtime::errors::NetworkError;
use qnetwork::runtime::metrics::NetworkMetrics;

fn main() {
    let metrics = NetworkMetrics::new();

    // Simulate sending network traffic
    metrics.inc_quats_sent(100);
    metrics.record_packet_sent();

    // Fetch snapshot for monitoring
    let snapshot = metrics.snapshot();
    println!("Total quats sent: {}", snapshot.quats_sent);
    println!("Total packets sent: {}", snapshot.packets_sent);
    println!("Current error count: {}", snapshot.error_count);
}
```

### 11. GF(4) Quaternary Algebra
```rust
use qnetwork::codec::gf4::{encode_gf4_block, gf4_parity, Gf4};
use qnetwork::codec::quat::{Quat, QuatBuffer};

fn main() {
    let prod = Gf4::new(Quat::Q2).mul(Gf4::new(Quat::Q3));
    assert_eq!(prod, Gf4::new(Quat::Q1));

    let mut buf = QuatBuffer::new();
    buf.push(Quat::Q1);
    buf.push(Quat::Q2);

    let parity = gf4_parity(&buf.quats);
    let encoded = encode_gf4_block(&buf);
    println!("GF(4) parity: {:?}, encoded len: {}", parity, encoded.quats.len());
}
```

### 12. ARQ + FEC Reliable Transport
```rust
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::reliability::arq::ReliableArqEngine;
use qnetwork::runtime::errors::NetworkError;
use std::time::Duration;

fn main() -> Result<(), NetworkError> {
    let mut engine = qnetwork::arq::ReliableArqEngine::new(4, Duration::from_millis(200), 3);
    let mut payload = QuatBuffer::new();
    payload.push(Quat::Q0);
    payload.push(Quat::Q3);

    let frame = engine.prepare_send(&payload);
    let (seq, unpacked) = engine.receive_frame(&frame)?;
    assert!(engine.on_ack(seq));
    println!("ACKed seq {} with {} quats", seq, unpacked.quats.len());
    Ok(())
}
```

### 13. Hardened Frame Parsing & Async Backpressure
```rust
use qnetwork::runtime::errors::NetworkError;
use qnetwork::runtime::hardening::parse_frame_safe;
use qnetwork::transport::async_ext::{
    bounded_command_channel, send_command_backpressured, SharedBufferPool,
};
use qnetwork::transport::manager::ConnectionCommand;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

#[tokio::main]
async fn main() -> Result<(), NetworkError> {
    let bad = b"Q4\x00\x00\x00\x01\x00";
    assert!(parse_frame_safe(bad).is_err());

    let (tx, mut rx) = bounded_command_channel(8);
    let _pool = SharedBufferPool::new(16, 512);
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080);

    send_command_backpressured(&tx, ConnectionCommand::Unregister { addr }).await?;
    let _ = rx.recv().await;
    Ok(())
}
```

### 14. Extended Telemetry & Prometheus Export
```rust
use qnetwork::runtime::metrics::NetworkMetrics;
use qnetwork::runtime::observability::ExtendedTelemetry;


fn main() {
    let metrics = NetworkMetrics::new();
    metrics.inc_quats_sent(64);
    metrics.record_packet_sent();

    let telemetry = ExtendedTelemetry::new();
    telemetry.record_pool_hit();
    telemetry.record_rtt_micros(150);

    let prom = telemetry.to_prometheus("qnetwork", metrics.snapshot());
    println!("{}", prom);
}
```

## C / C++ / C# Interoperability (FFI)

`qnetwork` can be compiled into a native C-compatible dynamic library (`.dll` on Windows, `.so` on Linux, `.dylib` on macOS), enabling seamless usage from C, C++, and C#.

---

### 1. C Integration

Include the generated C header file (`qnetwork.h`) and link against the compiled dynamic library.

**`qnetwork.h` (Header File):**
```c
#ifndef QNETWORK_H
#define QNETWORK_H

#include <stdint.h>
#include <stddef.h>

typedef struct QuatBuffer QuatBuffer;

QuatBuffer* quat_buffer_create();
void quat_buffer_free(QuatBuffer* ptr);
int32_t quat_buffer_push(QuatBuffer* ptr, uint8_t val);
int32_t quat_buffer_pack(const QuatBuffer* ptr, uint8_t* out_buf, size_t out_capacity, size_t* out_len);

#endif
```

**`main.c` Example:**
```c
#include <stdio.h>
#include "qnetwork.h"

int main() {
    QuatBuffer* buf = quat_buffer_create();

    quat_buffer_push(buf, 0); // Q0
    quat_buffer_push(buf, 1); // Q1
    quat_buffer_push(buf, 2); // Q2
    quat_buffer_push(buf, 3); // Q3

    uint8_t output[16];
    size_t out_len = 0;

    if (quat_buffer_pack(buf, output, sizeof(output), &out_len) == 0) {
        printf("Packed %zu byte(s) successfully!\n", out_len);
    }

    quat_buffer_free(buf);
    return 0;
}
```

---

### C extended C ABI

```c
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>

typedef enum {
    QNET_STATUS_OK = 0,
    QNET_STATUS_NULL_POINTER = -1,
    QNET_STATUS_INVALID_QUAT = -2,
    QNET_STATUS_BUFFER_TOO_SMALL = -3,
    QNET_STATUS_INVALID_STREAM = -4,
    QNET_STATUS_LENGTH_OVERFLOW = -5,
    QNET_STATUS_INTERNAL_PANIC = -99
} QNetStatus;

typedef struct QNetQuatHandle QNetQuatHandle;

QNetQuatHandle* qnet_handle_new(void);
void qnet_handle_free(QNetQuatHandle* handle);
QNetStatus qnet_handle_push_quat(QNetQuatHandle* handle, uint8_t val);
QNetStatus qnet_handle_pack(
    const QNetQuatHandle* handle,
    uint8_t* out_buf,
    size_t out_capacity,
    size_t* out_written
);
QNetStatus qnet_handle_unpack(
    QNetQuatHandle* handle,
    const uint8_t* packed_ptr,
    size_t packed_len,
    size_t total_quats
);

int main(void) {
    QNetQuatHandle* handle = qnet_handle_new();
    if (!handle) {
        fprintf(stderr, "Failed to allocate QNetQuatHandle\n");
        return 1;
    }

    if (qnet_handle_push_quat(handle, 0) != QNET_STATUS_OK ||
        qnet_handle_push_quat(handle, 1) != QNET_STATUS_OK ||
        qnet_handle_push_quat(handle, 2) != QNET_STATUS_OK ||
        qnet_handle_push_quat(handle, 3) != QNET_STATUS_OK) {
        fprintf(stderr, "Failed to push quaternary values\n");
        qnet_handle_free(handle);
        return 1;
    }

    /* Invalid quat check (must be 0..=3) */
    if (qnet_handle_push_quat(handle, 9) == QNET_STATUS_INVALID_QUAT) {
        printf("Rejected invalid quat value as expected\n");
    }

    uint8_t packed[8] = {0};
    size_t written = 0;
    QNetStatus st = qnet_handle_pack(handle, packed, sizeof(packed), &written);
    if (st != QNET_STATUS_OK) {
        fprintf(stderr, "Pack failed with status %d\n", (int)st);
        qnet_handle_free(handle);
        return 1;
    }
    printf("Packed 4 quats into %zu byte(s)\n", written);

    st = qnet_handle_unpack(handle, packed, written, 4);
    if (st != QNET_STATUS_OK) {
        fprintf(stderr, "Unpack failed with status %d\n", (int)st);
        qnet_handle_free(handle);
        return 1;
    }
    printf("Unpacked %zu byte(s) back into 4 quats\n", written);

    qnet_handle_free(handle);
    return 0;
}
```

---

```c
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>

typedef enum {
    QNET_STATUS_OK = 0,
    QNET_STATUS_NULL_POINTER = -1,
    QNET_STATUS_INVALID_QUAT = -2,
    QNET_STATUS_BUFFER_TOO_SMALL = -3,
    QNET_STATUS_INVALID_STREAM = -4,
    QNET_STATUS_LENGTH_OVERFLOW = -5,
    QNET_STATUS_INTERNAL_PANIC = -99
} QNetStatus;

typedef struct QNetQuatHandle QNetQuatHandle;

extern QNetQuatHandle* qnet_handle_new(void);
extern void qnet_handle_free(QNetQuatHandle* handle);
extern QNetStatus qnet_handle_push_quat(QNetQuatHandle* handle, uint8_t val);
extern QNetStatus qnet_handle_pack(
    const QNetQuatHandle* handle,
    uint8_t* out_buf,
    size_t out_capacity,
    size_t* out_written
);
extern QNetStatus qnet_handle_unpack(
    QNetQuatHandle* handle,
    const uint8_t* packed_ptr,
    size_t packed_len,
    size_t total_quats
);

int main(void) {
    printf("=== qnetwork C FFI Example ===\n");

    QNetQuatHandle* handle = qnet_handle_new();
    if (!handle) {
        fprintf(stderr, "[ERROR] Failed to create QNetQuatHandle\n");
        return 1;
    }

    const uint8_t sample_quats[4] = {0, 1, 2, 3};
    for (size_t i = 0; i < 4; ++i) {
        QNetStatus st = qnet_handle_push_quat(handle, sample_quats[i]);
        if (st != QNET_STATUS_OK) {
            fprintf(stderr, "[ERROR] Push failed at index %zu with status %d\n", i, (int)st);
            qnet_handle_free(handle);
            return 1;
        }
    }
    printf("[STEP 1] Pushed 4 quats (0, 1, 2, 3) into handle\n");

    QNetStatus invalid_st = qnet_handle_push_quat(handle, 4);
    printf("[STEP 2] Invalid quat test (val=4) returned status %d (expected %d)\n",
           (int)invalid_st, (int)QNET_STATUS_INVALID_QUAT);

    uint8_t packed[8] = {0};
    size_t written = 0;
    QNetStatus pack_st = qnet_handle_pack(handle, packed, sizeof(packed), &written);
    if (pack_st != QNET_STATUS_OK) {
        fprintf(stderr, "[ERROR] Pack failed with status %d\n", (int)pack_st);
        qnet_handle_free(handle);
        return 1;
    }
    printf("[STEP 3] Packed 4 quats into %zu byte(s): 0x%02X\n", written, packed[0]);

    QNetStatus unpack_st = qnet_handle_unpack(handle, packed, written, 4);
    if (unpack_st != QNET_STATUS_OK) {
        fprintf(stderr, "[ERROR] Unpack failed with status %d\n", (int)unpack_st);
        qnet_handle_free(handle);
        return 1;
    }
    printf("[STEP 4] Unpacked %zu byte(s) back into 4 quats with status OK\n", written);

    qnet_handle_free(handle);
    printf("[DONE] Handle freed cleanly.\n");
    return 0;
}
```

---

**Compilation Command:**
```bash
gcc main.c -L. -lqnetwork -o c_app
```

---

### 2. C++ Integration

In C++, you can directly include `qnetwork.h` inside an `extern "C"` block, or wrap it in a class using RAII for automated memory management.

**`main.cpp` Example:**
```cpp
#include <iostream>
#include <vector>

extern "C" {
    #include "qnetwork.h"
}

class QuatBufferWrapper {
private:
    QuatBuffer* handle;

public:
    QuatBufferWrapper() {
        handle = quat_buffer_create();
    }

    ~QuatBufferWrapper() {
        quat_buffer_free(handle);
    }

    void push(uint8_t val) {
        quat_buffer_push(handle, val);
    }

    QuatBuffer* get() const { return handle; }
};

int main() {
    QuatBufferWrapper buf;
    buf.push(0);
    buf.push(1);
    buf.push(2);
    buf.push(3);

    std::cout << "Successfully pushed quats from C++!" << std::endl;
    return 0;
}
```

**Compilation Command:**
```bash
g++ main.cpp -L. -lqnetwork -o cpp_app
```

---

### 3. C# (.NET) Integration

In C#, you do not need header files. Import the native functions using **P/Invoke** (`[DllImport]`) and place `qnetwork.dll` (or `.so`) in your build output directory.

**`Program.cs` Example:**
```csharp
using System;
using System.Runtime.InteropServices;

class Program
{
    [DllImport("qnetwork.dll", CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr quat_buffer_create();

    [DllImport("qnetwork.dll", CallingConvention = CallingConvention.Cdecl)]
    private static extern void quat_buffer_free(IntPtr ptr);

    [DllImport("qnetwork.dll", CallingConvention = CallingConvention.Cdecl)]
    private static extern int quat_buffer_push(IntPtr ptr, byte val);

    static void Main()
    {
        IntPtr buf = quat_buffer_create();

        quat_buffer_push(buf, 0);
        quat_buffer_push(buf, 1);
        quat_buffer_push(buf, 2);
        quat_buffer_push(buf, 3);

        Console.WriteLine("Successfully executed Rust FFI from C#!");

        quat_buffer_free(buf);
    }
}
```