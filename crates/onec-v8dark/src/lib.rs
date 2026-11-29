//! libv8dark.so: dark theme for the 1C Configurator and client on Linux, without touching 1C files.
//!
//! ```text
//! LD_PRELOAD=libv8dark.so /opt/1cv8/x86_64/<version>/1cv8 DESIGNER ...
//! ```
//!
//! Idea from v8-chroma (Windows, MIT): recolour at the drawing API instead of patching the
//! platform palette. 1C draws with cairo two ways: wxWidgets imports the system libcairo
//! (plain interposition, see [`hooks`] and [`bitmap`]); 1C's graphics layer `grphcs.so`
//! dlopen()s its own `libcairo-v8.so` and dlsym()s the functions, so we wrap [`dlsym`].

// C-ABI exports called only by cairo/1C; FFI types come from the declarative tables.
#![allow(clippy::missing_safety_doc, clippy::missing_transmute_annotations)]

pub mod bitmap;
pub mod colour;
mod ffi;
pub mod hooks;
pub mod shape;

use std::ffi::{CStr, c_char, c_void};

/// `dlsym` override: cairo functions resolved from 1C's own libcairo come back wrapped.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void {
    let real = unsafe { ffi::lookup_raw(handle, name) };
    let global = handle.is_null() || handle == libc::RTLD_NEXT; // RTLD_DEFAULT / RTLD_NEXT
    if real.is_null() || name.is_null() || global {
        return real;
    }
    let name = unsafe { CStr::from_ptr(name) }.to_bytes();
    if !name.starts_with(b"cairo_") {
        return real;
    }
    // real came from libcairo-v8 under this very name
    unsafe {
        hooks::swap(name, real)
            .or_else(|| bitmap::swap(name, handle, real))
            .or_else(|| shape::swap(name, handle, real))
            .or_else(|| hooks::swap_gradients(name, real))
    }
    .unwrap_or(real)
}

/// For tests and tools: the themed colour of `0xRRGGBB`.
#[unsafe(no_mangle)]
pub extern "C" fn v8dark_map(rgb: u32) -> u32 {
    colour::JETBRAINS
        .map(colour::Rgb::from_hex(rgb), colour::Source::Drawn)
        .hex()
}
