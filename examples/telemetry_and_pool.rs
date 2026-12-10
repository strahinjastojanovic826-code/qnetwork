use qnetwork::runtime::metrics::NetworkMetrics;
use qnetwork::runtime::observability::ExtendedTelemetry;
use qnetwork::runtime::pool::BufferPool;
use std::sync::Arc;

fn main() {
    println!("=== qnetwork Example 4: BufferPool, Metrics & Prometheus Telemetry ===");

    let metrics = NetworkMetrics::new();
    let telemetry = Arc::new(ExtendedTelemetry::new());
    let pool = BufferPool::new(4, 256);

    println!(
        "[INIT] Created BufferPool (initial capacity=4, buffer_size=256), NetworkMetrics, and ExtendedTelemetry"
    );

    // 1. Acquire buffers (first 4 hit preallocated pool, 5th misses and allocates a fresh buffer).
    for i in 0..5 {
        let hit = i < 4;
        let mut pooled = pool.acquire_with_telemetry(Some(&telemetry));
        if let Some(inner_vec) = pooled.buf.as_mut() {
            inner_vec.extend_from_slice(b"Q4-SAMPLE-CHUNK");
        }
        metrics.record_sent_packet(16);
        metrics.record_received_packet(16);
        telemetry.record_rtt_micros_checked((i as u64 + 1) * 150);
        telemetry.record_pool_access(hit);

        println!(
            "[STEP 1] Iteration #{}: pool_hit_expected={}, rtt_us={}, total_quats_sent={}",
            i + 1,
            hit,
            (i as u64 + 1) * 150,
            metrics.snapshot().quats_sent
        );
        // `pooled` drops at the end of each loop iteration and returns its Vec<u8> to the pool.
    }

    // 2. Simulate a CRC mismatch / dropped packet event.
    metrics.record_crc_mismatch();
    metrics.record_error_with_telemetry(Some(&telemetry), true);
    println!("[STEP 2] Recorded 1 CRC mismatch and 1 dropped packet event.");

    // 3. Build snapshot & structured telemetry report.
    let snap = metrics.snapshot();
    let report = telemetry.report(snap);
    println!(
        "[STEP 3] Snapshot -> packets_sent={}, packets_received={}, quats_sent={}, crc_mismatches={}, errors={}",
        report.base.packets_sent,
        report.base.packets_received,
        report.base.quats_sent,
        report.base.crc_mismatches,
        report.base.error_count
    );
    println!(
        "[STEP 3] Telemetry report -> pool_hits={}, pool_misses={}, dropped_packets={}, last_rtt_us={}, avg_rtt_us={}",
        report.pool_hits,
        report.pool_misses,
        report.dropped_packets,
        report.last_rtt_us,
        report.avg_rtt_us
    );

    // 4. Export Prometheus / OpenMetrics text format.
    let prom_output = telemetry.to_prometheus("qnetwork", snap);
    println!("[STEP 4] Prometheus exposition output:\n{}", prom_output);
}