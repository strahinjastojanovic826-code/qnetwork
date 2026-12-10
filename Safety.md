## `src/ffi.rs` — C ABI, Handles & Raw Byte Buffers (`qnetwork`)

- **`quat_buffer_free` (`unsafe` block & `Box::from_raw(ptr)`):**
  - **What it does:** Checks `if !ptr.is_null()` and reconstructs a `Box<QuatBuffer>` via `Box::from_raw(ptr)` so it is dropped and deallocated.
  - **Safety invariants:**
    - `ptr` must be a valid pointer previously returned by `quat_buffer_create` (`Box::into_raw(Box::new(QuatBuffer::new()))`).
    - Must be called at most once per allocation (no double free), with no active aliases to `*ptr` and no further use of `ptr` after freeing.

- **`quat_buffer_push` (`unsafe` block & `&mut *ptr`):**
  - **What it does:** Returns `-1` if `ptr.is_null()`, otherwise creates `let buffer = &mut *ptr;`, validates `Quat::try_from(val)`, pushes the state into `buffer`, and returns `0` on success or `-2` on an invalid `Quat` value.
  - **Safety invariants:**
    - `ptr` must be non-null, properly aligned for `QuatBuffer`, and point to a valid, initialized `QuatBuffer` instance.
    - No other code or thread may read, write, or alias `*ptr` while `&mut *ptr` is alive during the call.

- **`quat_buffer_pack` (`unsafe` blocks, `&*ptr`, `std::ptr::copy_nonoverlapping` & `*out_len = ...`):**
  - **What it does:** Returns `-1` if `ptr.is_null() || out_buf.is_null() || out_len.is_null()`. Inside the first `unsafe` block, it forms `let buffer = &*ptr;` and packs states via `buffer.pack()`. If `packed.len() > out_capacity`, it returns `-3`. Otherwise, inside the second `unsafe` block, it copies `packed.len()` bytes via `std::ptr::copy_nonoverlapping(packed.as_ptr(), out_buf, packed.len())`, writes `*out_len = packed.len()`, and returns `0`.
  - **Safety invariants:**
    - `ptr` must point to a valid, initialized `QuatBuffer` with no conflicting mutable aliases during `buffer.pack()`.
    - `out_buf` must be non-null and valid for writing `packed.len()` bytes whenever `packed.len() <= out_capacity`; `packed.as_ptr()` and `out_buf` must not overlap.
    - `out_len` must be non-null, properly aligned, and point to valid writable `usize` memory.

- **`qnetwork_version` (`b"1.0.0\0".as_ptr() as *const c_char`):**
  - **What it does:** Returns a raw pointer to a static NUL-terminated byte string literal (`b"1.0.0\0"`).
  - **Safety invariants:**
    - The returned pointer has `'static` lifetime and points to valid immutable static memory; callers must treat it as read-only and must never write to or free it.

- **`qnet_handle_free` (`unsafe` block & `Box::from_raw(handle)`):**
  - **What it does:** Returns early if `handle.is_null()`, otherwise wraps `drop(Box::from_raw(handle))` inside `catch_unwind(AssertUnwindSafe(...))`.
  - **Safety invariants:**
    - `handle` must either be null or a valid, non-aliased pointer previously created by `qnet_handle_new` that has not already been freed.
    - `handle` must not be accessed or freed again after this call.

- **`qnet_handle_push_quat` (`unsafe` block & `&mut *handle`):**
  - **What it does:** Returns `QNetStatus::NullPointer` if `handle.is_null()`, validates `Quat::try_from(val)` (returning `QNetStatus::InvalidQuat` on error), and inside `catch_unwind(AssertUnwindSafe(...))` creates `let h = &mut *handle;` and pushes `quat` into `h.inner`. Returns `QNetStatus::Ok` or `QNetStatus::InternalPanic` on panic.
  - **Safety invariants:**
    - `handle` must point to a live, initialized `QNetQuathHandle` allocated by `qnet_handle_new` with exclusive mutable access for the duration of the call and no concurrent aliasing.

- **`qnet_handle_pack` (`unsafe` blocks, `&*handle`, `*out_written = ...` & `std::ptr::copy_nonoverlapping`):**
  - **What it does:** Returns `QNetStatus::NullPointer` if `handle.is_null() || out_buf.is_null() || out_written.is_null()`. Inside `catch_unwind(AssertUnwindSafe(...))`, it reads `let h = &*handle;`, calls `h.inner.pack()`, writes `packed.len()` to `*out_written` and returns `QNetStatus::BufferTooSmall` if `packed.len() > out_capacity`, or otherwise copies `packed.len()` bytes to `out_buf` via `std::ptr::copy_nonoverlapping` and sets `*out_written = packed.len()`.
  - **Safety invariants:**
    - `handle`, `out_buf`, and `out_written` must be non-null and properly aligned for valid reads/writes.
    - When `packed.len() <= out_capacity`, `out_buf` must be valid for writing `packed.len()` bytes and must not overlap `packed.as_ptr()`; `out_written` must point to valid writable `usize` storage.

- **`qnet_handle_unpack` (`unsafe` blocks, `std::slice::from_raw_parts` & `&mut *handle`):**
  - **What it does:** Returns `QNetStatus::NullPointer` if `handle.is_null() || (packed_len > 0 && packed_ptr.is_null())`. Inside `catch_unwind(AssertUnwindSafe(...))`, it forms a `&[u8]` slice (`&[]` when `packed_len == 0`, or `slice::from_raw_parts(packed_ptr, packed_len)` when `packed_len > 0`), calls `QuatBuffer::unpack(slice, total_quats)`, and on `Ok(buf)` creates `let h = &mut *handle;` and assigns `h.inner = buf;`.
  - **Safety invariants:**
    - `handle` must point to a live, initialized `QNetQuathHandle` with exclusive mutable access when updating `h.inner`.
    - When `packed_len > 0`, `packed_ptr` must be non-null, properly aligned, and point to `packed_len` initialized readable bytes with no conflicting mutable aliases during the call.

    

## `src/runtime/pool.rs` — Buffer Pooling & `Drop` Guard Recovery

* **`PooledBuffer::drop` (`unsafe` / mutex guard recovery on `self.pool.lock()`)**:
  * **What it does**: Takes the inner `Vec<u8>` out of `self.buf`, clears it, locks `Arc<Mutex<Vec<Vec<u8>>>>` (recovering the inner guard via `unwrap_or_else(|e| e.into_inner())` if a previous lock holder panicked), and returns the buffer to the pool if `pool.len() < 128`.
  * **Safety invariants**:
    * `self.pool` must keep the `Arc` alive for the lifetime of `PooledBuffer` so the mutex never dangles.
    * Recovering a poisoned mutex guard (`into_inner()`) is only safe because `Vec<Vec<u8>>` maintains basic structural invariants even if a panic occurred during a prior push/pop; callers must not rely on a panicked thread's interrupted operation having completed.
    * `Drop` must never hold the mutex lock across `.await` points or acquire another lock that could deadlock with `BufferPool::acquire` / `acquire_with_telemetry`.

## Additional `src/ffi.rs` Notes (Updated Safety Contracts)

* **`qnet_handle_push_quat` (`&mut *handle` inside `catch_unwind`)**:
  * **Safety invariants**:
    * `handle` must be non-null, properly aligned, and point to a live `QNetQuatHandle` allocated by `qnet_handle_new` that has not been freed.
    * No other Rust reference or C pointer may alias `*handle` while `qnet_handle_push_quat` executes.
    * `val` is validated via `Quat::try_from(val)` (`0..=3` map to `Quat::Q0..=Quat::Q3`; any other value returns `QNetStatus::InvalidQuat` without mutating the buffer).

* **`qnet_handle_pack` (`&*handle`, `*out_written = ...`, `std::ptr::copy_nonoverlapping`)**:
  * **Safety invariants**:
    * `handle`, `out_buf`, and `out_written` must all be non-null and properly aligned for their respective types.
    * `out_buf` must point to writable memory of at least `out_capacity` bytes and must not overlap with the temporary `Vec<u8>` buffer returned by `h.inner.pack()`.
    * When `packed.len() > out_capacity`, `*out_written` is set to the required byte length (`packed.len()`) and `QNetStatus::BufferTooSmall` is returned without writing to `out_buf`.

* **`qnet_handle_unpack` (`std::slice::from_raw_parts` & `&mut *handle`)**:
  * **Safety invariants**:
    * `handle` must be non-null and point to a live `QNetQuatHandle` with exclusive access during the call.
    * When `packed_len > 0`, `packed_ptr` must be non-null, properly aligned, and valid for reading `packed_len` initialized `u8` bytes without concurrent mutation.