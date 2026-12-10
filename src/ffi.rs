//! # Safety Contract for Legacy FFI Functions
//! Callers passing raw pointers (`ptr`, `out_buf`, `out_len`) into `quat_buffer_*`
//! functions in this module must ensure they are non-null (where required), properly
//! aligned, valid for the expected lifetime/size, not aliased by conflicting mutable
//! references, and freed once via `quat_buffer_free`. The static string returned by
//! `qnetwork_version` must not be freed.

use crate::codec::quat::{Quat, QuatBuffer};
use std::convert::TryFrom;
use std::os::raw::c_char;
use crate::runtime::errors::NetworkError;
use std::panic::catch_unwind;

// Generiramo C-kompatibilne pokazivače/strukture
#[repr(C)]
pub struct CQuatBuffer {
    pub ptr: *mut u8,
    pub len: usize,
}

#[unsafe(no_mangle)]
pub extern "C" fn quat_buffer_create() -> *mut QuatBuffer {
    Box::into_raw(Box::new(QuatBuffer::new()))
}

#[unsafe(no_mangle)]
pub extern "C" fn quat_buffer_free(ptr: *mut QuatBuffer) {
    if !ptr.is_null() {
        unsafe {
            let _ = Box::from_raw(ptr);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn quat_buffer_push(ptr: *mut QuatBuffer, val: u8) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let buffer = unsafe { &mut *ptr };
    if let Ok(quat) = Quat::try_from(val) {
        buffer.push(quat);
        0 // Uspeh
    } else {
        -2 // Neispravan quat
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn quat_buffer_pack(
    ptr: *const QuatBuffer,
    out_buf: *mut u8,
    out_capacity: usize,
    out_len: *mut usize,
) -> i32 {
    if ptr.is_null() || out_buf.is_null() || out_len.is_null() {
        return -1;
    }

    let buffer = unsafe { &*ptr };
    let packed = buffer.pack();

    if packed.len() > out_capacity {
        return -3; // Premali izlazni međuspremnik
    }

    unsafe {
        std::ptr::copy_nonoverlapping(packed.as_ptr(), out_buf, packed.len());
        *out_len = packed.len();
    }

    0
}

/// Helper function to check library version or status from Python/C
#[unsafe(no_mangle)]
pub extern "C" fn qnetwork_version() -> *const c_char {
    // Vraća string ka verziji biblioteke bezbedan za C
    b"1.0.0\0".as_ptr() as *const c_char
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QNetStatus {
    Ok = 0,
    NullPointer = -1,
    InvalidQuat = -2,
    BufferTooSmall = -3,
    InvalidStream = -4,
    LengthOverflow = -5,
    InternalPanic = -99,
}

impl From<NetworkError> for QNetStatus {
    fn from(err: NetworkError) -> Self {
        match err {
            NetworkError::InsufficientQuats => Self::InvalidQuat,
            NetworkError::InvalidRleStream => Self::InvalidStream,
            NetworkError::OverflowPayloadCalculation
            | NetworkError::TotalLengthExceedsLimits => Self::LengthOverflow,
            NetworkError::PackageSmallerThanHeader => Self::BufferTooSmall,
            _ => Self::InvalidStream,
        }
    }
}

#[repr(C)]
pub struct QNetQuatHandle {
    inner: QuatBuffer,
}

/// Allocates a new quaternary buffer handle on the heap. Returns null on panic.
#[unsafe(no_mangle)]
pub extern "C" fn qnet_handle_new() -> *mut QNetQuatHandle {
    catch_unwind(|| {
        Box::into_raw(Box::new(QNetQuatHandle {
            inner: QuatBuffer::new(),
        }))
    })
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn qnet_handle_push_quat(
    handle: *mut QNetQuatHandle,
    val: u8,
) -> QNetStatus {
    if handle.is_null() {
        return QNetStatus::NullPointer;
    }

    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let quat = match Quat::try_from(val) {
            Ok(q) => q,
            Err(_) => return QNetStatus::InvalidQuat,
        };

        // SAFETY: `handle` was checked for null above and is guaranteed by the caller's
        // safety contract to point to a live, properly aligned `QNetQuatHandle` allocated
        // by `qnet_handle_new` with no concurrent mutable aliases.
        let h: &mut QNetQuatHandle = unsafe { &mut *handle };
        h.inner.push(quat);
        QNetStatus::Ok
    }))
    .unwrap_or(QNetStatus::InternalPanic)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn qnet_handle_pack(
    handle: *const QNetQuatHandle,
    out_buf: *mut u8,
    out_capacity: usize,
    out_written: *mut usize,
) -> QNetStatus {
    if handle.is_null() || out_buf.is_null() || out_written.is_null() {
        return QNetStatus::NullPointer;
    }

    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // SAFETY: `handle` is non-null and points to a valid initialized `QNetQuatHandle`
        // for the duration of this call; no mutable reference to it exists concurrently.
        let h: &QNetQuatHandle = unsafe { &*handle };
        let packed = h.inner.pack();

        if packed.len() > out_capacity {
            // SAFETY: `out_written` is non-null and properly aligned for `usize` per caller contract.
            unsafe { *out_written = packed.len() };
            return QNetStatus::BufferTooSmall;
        }

        // SAFETY: `packed.as_ptr()` is valid for `packed.len()` readable bytes; `out_buf` is
        // non-null, properly aligned, and has capacity `>= packed.len()` without overlapping `packed`.
        unsafe {
            std::ptr::copy_nonoverlapping(packed.as_ptr(), out_buf, packed.len());
            // SAFETY: `out_written` is non-null and aligned for writing `usize`.
            *out_written = packed.len();
        }
        QNetStatus::Ok
    }))
    .unwrap_or(QNetStatus::InternalPanic)
}

/// Frees a handle previously created by `qnet_handle_new`. Safe on null pointer.
///
/// # Safety
/// - `handle` must be either null or a non-null pointer originally returned by
///   `qnet_handle_new` that has not yet been freed.
/// - No other references or pointers to the pointee may be used after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qnet_handle_free(handle: *mut QNetQuatHandle) {
    if handle.is_null() {
        return;
    }

    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // SAFETY: `handle` is non-null and guaranteed by the caller's safety contract to have
        // been allocated via `Box::into_raw(Box::new(QNetQuatHandle { ... }))` and not yet freed.
        let boxed = unsafe { Box::from_raw(handle) };
        drop(boxed);
    }));
}

/// Unpacks `packed_len` wire bytes into `total_quats` quaternary values (`0..=3`).
///
/// # Safety
/// - `handle` must point to a live, properly aligned `QNetQuatHandle`.
/// - If `packed_len > 0`, `packed_ptr` must be non-null, properly aligned, and valid
///   for reads of `packed_len` bytes for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qnet_handle_unpack(
    handle: *mut QNetQuatHandle,
    packed_ptr: *const u8,
    packed_len: usize,
    total_quats: usize,
) -> QNetStatus {
    if handle.is_null() || (packed_len > 0 && packed_ptr.is_null()) {
        return QNetStatus::NullPointer;
    }

    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let slice: &[u8] = if packed_len == 0 {
            &[]
        } else {
            // SAFETY: When `packed_len > 0`, `packed_ptr` is non-null and valid for `packed_len`
            // readable bytes per caller contract, and is not mutated during this call.
            unsafe { std::slice::from_raw_parts(packed_ptr, packed_len) }
        };

        match QuatBuffer::unpack(slice, total_quats) {
            Ok(buf) => {
                // SAFETY: `handle` is non-null and points to a live `QNetQuatHandle` with no
                // conflicting mutable references during `catch_unwind`.
                let h: &mut QNetQuatHandle = unsafe { &mut *handle };
                h.inner = buf;
                QNetStatus::Ok
            }
            Err(e) => QNetStatus::from(e),
        }
    }))
    .unwrap_or(QNetStatus::InternalPanic)
}