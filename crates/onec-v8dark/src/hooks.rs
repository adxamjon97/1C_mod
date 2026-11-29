//! Solid-colour hooks: every cairo call that takes `r, g, b` gets the themed colour.
//!
//! Each hook exists twice: an exported symbol that interposes the system libcairo
//! (wxWidgets/GTK import it directly) and a wrapper handed out by our `dlsym` for
//! 1C's own `libcairo-v8.so`, which `grphcs.so` loads with dlopen/dlsym.

use crate::colour::{JETBRAINS, Rgb, Source};
use crate::ffi::lookup;
use std::any::Any;
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

pub type Ptr = *mut c_void;

fn dark(r: f64, g: f64, b: f64) -> Rgb {
    let c = Rgb::new(r, g, b);
    if light() {
        c
    } else {
        JETBRAINS.map(c, Source::Drawn)
    }
}

/// Gradients that have a stop or corner in Taxi's default-button yellow, by pattern address.
static YELLOW_PATTERNS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

fn note_gradient(arg: &dyn Any, c: Rgb) {
    if let (Some(p), true) = (arg.downcast_ref::<Ptr>(), c.is_taxi_yellow_family())
        && let Ok(mut seen) = YELLOW_PATTERNS.lock()
    {
        // shortcut: a freed pattern's address may be reused; the list is small and recent
        if seen.len() >= 64 {
            seen.remove(0);
        }
        seen.push(*p as usize);
    }
}

/// A new gradient may reuse a freed one's address: forget what that address meant.
fn fresh_pattern(p: Ptr) -> Ptr {
    if let Ok(mut seen) = YELLOW_PATTERNS.lock() {
        seen.retain(|&a| a != p as usize);
    }
    p
}

type CreateLinear = unsafe extern "C" fn(f64, f64, f64, f64) -> Ptr;
type CreateMesh = unsafe extern "C" fn() -> Ptr;
static CREATE_LINEAR: OnceLock<CreateLinear> = OnceLock::new();
static CREATE_MESH: OnceLock<CreateMesh> = OnceLock::new();

unsafe extern "C" fn v8_create_linear(x0: f64, y0: f64, x1: f64, y1: f64) -> Ptr {
    fresh_pattern(unsafe { CREATE_LINEAR.get().expect("set by dlsym")(x0, y0, x1, y1) })
}

unsafe extern "C" fn v8_create_mesh() -> Ptr {
    fresh_pattern(unsafe { CREATE_MESH.get().expect("set by dlsym")() })
}

/// Safety: `real` must be the named cairo function. Gradient constructors of libcairo-v8.
pub unsafe fn swap_gradients(name: &[u8], real: Ptr) -> Option<Ptr> {
    match name {
        b"cairo_pattern_create_linear" => {
            let _ = CREATE_LINEAR.set(unsafe { std::mem::transmute::<Ptr, CreateLinear>(real) });
            Some(v8_create_linear as Ptr)
        }
        b"cairo_pattern_create_mesh" => {
            let _ = CREATE_MESH.set(unsafe { std::mem::transmute::<Ptr, CreateMesh>(real) });
            Some(v8_create_mesh as Ptr)
        }
        _ => None,
    }
}

/// Is `pattern` a gradient with the default button's yellow in it?
pub fn yellow_gradient(pattern: Ptr) -> bool {
    YELLOW_PATTERNS
        .lock()
        .is_ok_and(|seen| seen.contains(&(pattern as usize)))
}

/// `V8DARK_LIGHT=1`: keep 1C's own light colours (the launcher's light look), round corners only.
pub fn light() -> bool {
    static LIGHT: OnceLock<bool> = OnceLock::new();
    *LIGHT.get_or_init(|| std::env::var_os("V8DARK_LIGHT").is_some())
}

thread_local! {
    static LAST: Cell<Option<Rgb>> = const { Cell::new(None) };
}

thread_local! {
    static ON_PRIMARY: Cell<u8> = const { Cell::new(0) };
}

/// A primary (blue) button was just painted: its caption, the next dark solid colour 1C
/// sets within a few calls, is drawn white as on JetBrains' primary buttons.
pub fn caption_on_primary() {
    ON_PRIMARY.with(|n| n.set(4));
}

fn caption_colour(c: Rgb) -> Option<Rgb> {
    ON_PRIMARY.with(|n| {
        let left = n.get();
        if left == 0 {
            return None;
        }
        n.set(left - 1);
        (c.luma() < 0.35).then(|| {
            n.set(0);
            Rgb::new(1.0, 1.0, 1.0)
        })
    })
}

/// The solid colour 1C last set as the source on this thread, before theming.
pub fn last_source() -> Option<Rgb> {
    LAST.with(Cell::get)
}

/// A surface or pattern became the source: no solid colour is known.
pub fn forget_source() {
    LAST.with(|l| l.set(None));
}

/// `name(args before rgb; rgb; args after rgb) -> ret;` generates both hooks and the dlsym hand-off.
macro_rules! colour_hooks {
    ($( $name:ident ( $($pa:ident : $pt:ty),* ; rgb ; $($qa:ident : $qt:ty),* ) $(-> $ret:ty)? ; )*) => {
        $(
            #[allow(non_snake_case)]
            pub mod $name {
                use super::*;

                type F = unsafe extern "C" fn($($pt,)* f64, f64, f64 $(, $qt)*) $(-> $ret)?;

                /// The real function in libcairo-v8, captured when grphcs.so asks for it.
                pub static V8: OnceLock<F> = OnceLock::new();
                static SYSTEM: OnceLock<F> = OnceLock::new();

                fn system() -> F {
                    let name = concat!(stringify!($name), "\0").as_bytes();
                    *SYSTEM.get_or_init(|| unsafe {
                        let real = lookup(libc::RTLD_NEXT, std::ffi::CStr::from_bytes_with_nul_unchecked(name));
                        // a clear abort instead of a call through null (cannot happen when cairo called us)
                        assert!(!real.is_null(), concat!("v8dark: no system ", stringify!($name)));
                        std::mem::transmute::<Ptr, F>(real)
                    })
                }

                #[unsafe(no_mangle)]
                pub unsafe extern "C" fn $name($($pa: $pt,)* r: f64, g: f64, b: f64 $(, $qa: $qt)*) $(-> $ret)? {
                    let c = dark(r, g, b);
                    unsafe { system()($($pa,)* c.r, c.g, c.b $(, $qa)*) }
                }

                pub unsafe extern "C" fn v8($($pa: $pt,)* r: f64, g: f64, b: f64 $(, $qa: $qt)*) $(-> $ret)? {
                    if stringify!($name).starts_with("cairo_set_source") {
                        LAST.with(|l| l.set(Some(Rgb::new(r, g, b))));
                        if let Some(white) = caption_colour(Rgb::new(r, g, b)) {
                            return unsafe { V8.get().expect("set by dlsym")($($pa,)* white.r, white.g, white.b $(, $qa)*) };
                        }
                    }
                    if stringify!($name).contains("stop") || stringify!($name).contains("mesh") {
                        $( note_gradient(&$pa, Rgb::new(r, g, b)); )*
                    }
                    let c = dark(r, g, b);
                    unsafe { V8.get().expect("set by dlsym")($($pa,)* c.r, c.g, c.b $(, $qa)*) }
                }
            }
        )*

        /// Our wrapper for a libcairo-v8 symbol that `dlsym` just resolved to `real`.
        pub unsafe fn swap(name: &[u8], real: Ptr) -> Option<Ptr> {
            $(
                if name == stringify!($name).as_bytes() {
                    let _ = $name::V8.set(unsafe { std::mem::transmute::<Ptr, _>(real) });
                    return Some($name::v8 as Ptr);
                }
            )*
            None
        }
    };
}

colour_hooks! {
    cairo_set_source_rgb(cr: Ptr; rgb;);
    cairo_set_source_rgba(cr: Ptr; rgb; a: f64);
    cairo_pattern_add_color_stop_rgb(pattern: Ptr, offset: f64; rgb;);
    cairo_pattern_add_color_stop_rgba(pattern: Ptr, offset: f64; rgb; a: f64);
    cairo_pattern_create_rgb(; rgb;) -> Ptr;
    cairo_pattern_create_rgba(; rgb; a: f64) -> Ptr;
    cairo_mesh_pattern_set_corner_color_rgba(pattern: Ptr, corner: u32; rgb; a: f64); // header and button gradients
}
