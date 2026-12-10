use std::sync::{Arc, Mutex};

pub struct BufferPool {
    pool: Arc<Mutex<Vec<Vec<u8>>>>,
    buffer_size: usize,
}

impl BufferPool {
    pub fn new(capacity: usize, buffer_size: usize) -> Self {
        let mut pool_vec = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            pool_vec.push(Vec::with_capacity(buffer_size));
        }
        Self {
            pool: Arc::new(Mutex::new(pool_vec)),
            buffer_size,
        }
    }

    pub fn acquire(&self) -> PooledBuffer {
        let mut pool = self.pool.lock().unwrap();
        let mut buf = pool.pop().unwrap_or_else(|| Vec::with_capacity(self.buffer_size));
        buf.clear();
        PooledBuffer {
            buf: Some(buf),
            pool: self.pool.clone(), // Sada radi jer je Arc!
        }
    }

    // Inside BufferPool::acquire_with_telemetry
pub fn acquire_with_telemetry(
    &self,
    telemetry: Option<&crate::runtime::observability::ExtendedTelemetry>,
) -> PooledBuffer {
    // SAFETY: `self.pool` is an `Arc<Mutex<...>>`. If a previous owner panicked while
    // holding the lock, `into_inner()` recovers the inner buffer vector safely without panicking.
    let mut pool = self.pool.lock().unwrap_or_else(|e| e.into_inner());
    let (buf, hit) = match pool.pop() {
        Some(existing) => (existing, true),
        None => (Vec::with_capacity(self.buffer_size), false),
    };
    drop(pool);

    if let Some(ext) = telemetry {
        ext.record_pool_access(hit);
    }

    let mut clean_buf = buf;
    clean_buf.clear();
    PooledBuffer {
        buf: Some(clean_buf),
        pool: Arc::clone(&self.pool),
    }
}

}

pub struct PooledBuffer {
    pub buf: Option<Vec<u8>>,
    pool: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Drop for PooledBuffer {
    fn drop(&mut self) {
        if let Some(mut buf) = self.buf.take() {
            buf.clear();
            // SAFETY: Locking an `Arc<Mutex<Vec<Vec<u8>>>>` cannot dangle; if a thread panicked
            // while holding the mutex, `unwrap_or_else(|e| e.into_inner())` recovers the guard
            // so pooled buffers are still returned instead of lost.
            let mut pool = self.pool.lock().unwrap_or_else(|e| e.into_inner());
            if pool.len() < 128 {
                pool.push(buf);
            }
        }
    }
}