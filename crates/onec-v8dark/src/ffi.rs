//! Symbol lookup that bypasses our own `dlsym` override.

use std::ffi::{CStr, c_char, c_void};
use std::sync::OnceLock;

pub type Dlsym = unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void;

/// glibc's real `dlsym` (2.34 moved it into libc; older systems still have 2.2.5).
fn real_dlsym() -> Dlsym {
    static REAL: OnceLock<usize> = OnceLock::new();
    let addr = *REAL.get_or_init(|| unsafe {
        ["GLIBC_2.34", "GLIBC_2.2.5"]
            .iter()
            .map(|v| {
                let v = std::ffi::CString::new(*v).unwrap();
                libc::dlvsym(libc::RTLD_NEXT, c"dlsym".as_ptr(), v.as_ptr())
            })
            .find(|p| !p.is_null())
            .expect("glibc dlsym") as usize
    });
    unsafe { std::mem::transmute::<usize, Dlsym>(addr) }
}

/// Look `name` up in `handle` (a library handle or `RTLD_NEXT`).
pub fn lookup(handle: *mut c_void, name: &CStr) -> *mut c_void {
    unsafe { real_dlsym()(handle, name.as_ptr()) }
}

/// Same as [`lookup`] but for a raw C string, used by the `dlsym` override itself.
pub unsafe fn lookup_raw(handle: *mut c_void, name: *const c_char) -> *mut c_void {
    unsafe { real_dlsym()(handle, name) }
}
