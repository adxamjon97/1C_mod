//! Bitmap hooks: small, mostly grey and light bitmaps (column headers, checkboxes, button
//! faces, scrollbars) get a recoloured copy. Colourful bitmaps (icons) and bitmaps that are
//! already dark (drawn with themed colours) are left alone, so nothing is mapped twice.

use crate::colour::{JETBRAINS, Rgb, Source};
use crate::ffi::lookup;
use crate::hooks::Ptr;
use std::collections::HashMap;
use std::ffi::CStr;
use std::sync::{Mutex, OnceLock};

const IMAGE: i32 = 0; // CAIRO_SURFACE_TYPE_IMAGE
const ARGB32: i32 = 0;
const RGB24: i32 = 1;
const MAX_PIXELS: i64 = 640 * 320; // per-paint hashing stays cheap; whole-window buffers are skipped
const CACHE_LIMIT: usize = 1024;

/// cairo image functions of one library: a surface must be handled by the library that made it.
pub struct ImageApi {
    kind: unsafe extern "C" fn(Ptr) -> i32,
    format: unsafe extern "C" fn(Ptr) -> i32,
    width: unsafe extern "C" fn(Ptr) -> i32,
    height: unsafe extern "C" fn(Ptr) -> i32,
    stride: unsafe extern "C" fn(Ptr) -> i32,
    data: unsafe extern "C" fn(Ptr) -> *mut u8,
    create: unsafe extern "C" fn(i32, i32, i32) -> Ptr,
    flush: unsafe extern "C" fn(Ptr),
    mark_dirty: unsafe extern "C" fn(Ptr),
    destroy: unsafe extern "C" fn(Ptr),
    cache: Mutex<HashMap<u64, usize>>, // pixel hash -> recoloured surface
}

macro_rules! bind {
    ($handle:expr; $( $field:ident = $sym:literal ),* $(,)?) => {
        ImageApi {
            $( $field: unsafe { std::mem::transmute::<Ptr, _>(lookup($handle, $sym)) }, )*
            cache: Mutex::new(HashMap::new()),
        }
    };
}

impl ImageApi {
    fn bind(handle: Ptr) -> Self {
        bind! { handle;
            kind = c"cairo_surface_get_type",
            format = c"cairo_image_surface_get_format",
            width = c"cairo_image_surface_get_width",
            height = c"cairo_image_surface_get_height",
            stride = c"cairo_image_surface_get_stride",
            data = c"cairo_image_surface_get_data",
            create = c"cairo_image_surface_create",
            flush = c"cairo_surface_flush",
            mark_dirty = c"cairo_surface_mark_dirty",
            destroy = c"cairo_surface_destroy",
        }
    }

    /// A recoloured copy of `src`, or `src` itself when it should stay as it is.
    pub fn themed(&self, src: Ptr) -> Ptr {
        if bitmaps_off() || src.is_null() {
            return src;
        }
        self.recolour(src).unwrap_or(src)
    }

    fn recolour(&self, src: Ptr) -> Option<Ptr> {
        let (format, w, h, stride) = unsafe {
            if (self.kind)(src) != IMAGE {
                return None;
            }
            (
                (self.format)(src),
                (self.width)(src),
                (self.height)(src),
                (self.stride)(src),
            )
        };
        let small = w > 0 && h > 0 && i64::from(w) * i64::from(h) <= MAX_PIXELS;
        if !(format == ARGB32 || format == RGB24) || !small {
            return None;
        }
        unsafe { (self.flush)(src) };
        let pixels = unsafe { (self.data)(src) };
        if pixels.is_null() {
            return None;
        }
        let row = |y: i32| unsafe {
            std::slice::from_raw_parts(pixels.add((y * stride) as usize) as *const u32, w as usize)
        };

        let stats = Stats::of((0..h).flat_map(|y| row(y).iter().copied()), format, w, h);
        if !stats.is_light_ui() {
            return None;
        }
        let mut cache = self.cache.lock().ok()?;
        if let Some(&copy) = cache.get(&stats.key) {
            return Some(copy as Ptr);
        }
        if cache.len() >= CACHE_LIMIT {
            // shortcut: drop everything when full; patterns keep their own references
            cache
                .drain()
                .for_each(|(_, s)| unsafe { (self.destroy)(s as Ptr) });
        }
        let copy = unsafe { (self.create)(format, w, h) };
        let (out, out_stride) = unsafe { ((self.data)(copy), (self.stride)(copy)) };
        if out.is_null() {
            unsafe { (self.destroy)(copy) };
            return None;
        }
        unsafe { (self.flush)(copy) };
        // button-sized faces (the form's back/forward arrows) get the controls' rounder corners
        let round = format == ARGB32
            && !crate::shape::rounding_off()
            && (30..=64).contains(&w)
            && (22..=32).contains(&h); // smaller faces sit on a grey strip their corners would expose
        for y in 0..h {
            let dst = unsafe {
                std::slice::from_raw_parts_mut(
                    out.add((y * out_stride) as usize) as *mut u32,
                    w as usize,
                )
            };
            for (x, (d, &px)) in dst.iter_mut().zip(row(y)).enumerate() {
                let p = recolour_pixel(px, format);
                *d = if round {
                    faded(
                        p,
                        corner_coverage(
                            x as i32,
                            y,
                            w,
                            h,
                            BUTTON_RADIUS * crate::shape::radius_scale(),
                        ),
                    )
                } else {
                    p
                };
            }
        }
        unsafe { (self.mark_dirty)(copy) };
        cache.insert(stats.key, copy as usize);
        Some(copy)
    }
}

/// Content hash plus how grey and how light the opaque pixels are.
struct Stats {
    key: u64,
    seen: u32,
    grey: u32,
    light: u32,
}

impl Stats {
    fn of(pixels: impl Iterator<Item = u32>, format: i32, w: i32, h: i32) -> Self {
        let mut s = Stats {
            key: 0xcbf2_9ce4_8422_2325 ^ ((w as u64) << 32 | (h as u64) << 8 | format as u64),
            seen: 0,
            grey: 0,
            light: 0,
        };
        for px in pixels {
            s.key = (s.key ^ u64::from(px)).wrapping_mul(0x0100_0000_01b3);
            let [b, g, r, a] = unpremultiply(px, format);
            if a < 32 {
                continue;
            }
            let (max, min) = (r.max(g).max(b), r.min(g).min(b));
            s.seen += 1;
            s.grey += u32::from(max - min < 64);
            s.light += u32::from(u32::from(max) + u32::from(min) > 300); // HSL lightness above ~0.6
        }
        s
    }

    /// Mostly grey (60%: a ticked checkbox is a grey box with a coloured mark) and mostly light.
    fn is_light_ui(&self) -> bool {
        self.seen > 0 && self.grey * 10 >= self.seen * 6 && self.light * 2 >= self.seen
    }
}

/// Native-endian premultiplied ARGB32 -> straight `[b, g, r, a]` bytes.
fn unpremultiply(px: u32, format: i32) -> [u8; 4] {
    let a = if format == ARGB32 { px >> 24 } else { 255 };
    let straight = |c: u32| ((c & 0xFF) * 255).checked_div(a).unwrap_or(0).min(255) as u8;
    [straight(px), straight(px >> 8), straight(px >> 16), a as u8]
}

const BUTTON_RADIUS: f64 = 6.0;

/// How much of pixel (x, y) lies inside a w x h rectangle with corners of radius r (antialiased).
fn corner_coverage(x: i32, y: i32, w: i32, h: i32, r: f64) -> f64 {
    let (px, py) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
    let cx = px.clamp(r, f64::from(w) - r);
    let cy = py.clamp(r, f64::from(h) - r);
    (r + 0.5 - (px - cx).hypot(py - cy)).clamp(0.0, 1.0)
}

/// A premultiplied pixel with its coverage scaled.
fn faded(px: u32, coverage: f64) -> u32 {
    if coverage >= 1.0 {
        return px;
    }
    let ch = |shift: u32| (((px >> shift) & 0xFF) as f64 * coverage).round() as u32;
    ch(24) << 24 | ch(16) << 16 | ch(8) << 8 | ch(0)
}

fn recolour_pixel(px: u32, format: i32) -> u32 {
    let [b, g, r, a] = unpremultiply(px, format);
    if a == 0 {
        return px;
    }
    let c = JETBRAINS.map(
        Rgb::new(
            f64::from(r) / 255.0,
            f64::from(g) / 255.0,
            f64::from(b) / 255.0,
        ),
        Source::Bitmap,
    );
    let a = f64::from(a);
    let pre = |c: f64| (c.clamp(0.0, 1.0) * a).round() as u32;
    (a as u32) << 24 | pre(c.r) << 16 | pre(c.g) << 8 | pre(c.b)
}

fn bitmaps_off() -> bool {
    static OFF: OnceLock<bool> = OnceLock::new();
    *OFF.get_or_init(|| std::env::var_os("V8DARK_NO_BITMAPS").is_some() || crate::hooks::light())
}

// --- the two libraries --------------------------------------------------------------

static SYSTEM: OnceLock<ImageApi> = OnceLock::new();
static V8: OnceLock<ImageApi> = OnceLock::new();

type SetSource = unsafe extern "C" fn(Ptr, Ptr, f64, f64);
type ForSurface = unsafe extern "C" fn(Ptr) -> Ptr;
static V8_SET_SOURCE: OnceLock<SetSource> = OnceLock::new();
static V8_FOR_SURFACE: OnceLock<ForSurface> = OnceLock::new();

fn system() -> &'static ImageApi {
    SYSTEM.get_or_init(|| ImageApi::bind(libc::RTLD_NEXT))
}

fn next<T: Copy>(cell: &'static OnceLock<T>, name: &CStr) -> T {
    *cell.get_or_init(|| unsafe {
        std::mem::transmute_copy::<Ptr, T>(&lookup(libc::RTLD_NEXT, name))
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cairo_set_source_surface(cr: Ptr, surface: Ptr, x: f64, y: f64) {
    static REAL: OnceLock<SetSource> = OnceLock::new();
    unsafe { next(&REAL, c"cairo_set_source_surface")(cr, system().themed(surface), x, y) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cairo_pattern_create_for_surface(surface: Ptr) -> Ptr {
    static REAL: OnceLock<ForSurface> = OnceLock::new();
    unsafe { next(&REAL, c"cairo_pattern_create_for_surface")(system().themed(surface)) }
}

unsafe extern "C" fn v8_set_source(cr: Ptr, surface: Ptr, x: f64, y: f64) {
    crate::hooks::forget_source();
    let api = V8.get().expect("bound by dlsym");
    unsafe { V8_SET_SOURCE.get().expect("set by dlsym")(cr, api.themed(surface), x, y) }
}

unsafe extern "C" fn v8_for_surface(surface: Ptr) -> Ptr {
    let api = V8.get().expect("bound by dlsym");
    unsafe { V8_FOR_SURFACE.get().expect("set by dlsym")(api.themed(surface)) }
}

/// Safety: `real` must be the named cairo function. dlsym hand-off for libcairo-v8's surface functions.
pub unsafe fn swap(name: &[u8], handle: Ptr, real: Ptr) -> Option<Ptr> {
    let wrapper = match name {
        b"cairo_set_source_surface" => {
            let _ = V8_SET_SOURCE.set(unsafe { std::mem::transmute::<Ptr, SetSource>(real) });
            v8_set_source as Ptr
        }
        b"cairo_pattern_create_for_surface" => {
            let _ = V8_FOR_SURFACE.set(unsafe { std::mem::transmute::<Ptr, ForSurface>(real) });
            v8_for_surface as Ptr
        }
        _ => return None,
    };
    V8.get_or_init(|| ImageApi::bind(handle));
    Some(wrapper)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiplied_round_trip() {
        let opaque_white = 0xFFFF_FFFF;
        let themed = recolour_pixel(opaque_white, ARGB32);
        assert_eq!(themed >> 24, 0xFF);
        assert_eq!(
            themed & 0x00FF_FFFF,
            JETBRAINS.map(Rgb::from_hex(0xFFFFFF), Source::Bitmap).hex()
        );
        assert_eq!(
            recolour_pixel(0, ARGB32),
            0,
            "transparent stays transparent"
        );
    }

    #[test]
    fn light_grey_box_is_ui_icon_is_not() {
        let box_ = std::iter::repeat_n(0xFFF0_F0F0, 90).chain(std::iter::repeat_n(0xFF20_A020, 10));
        assert!(Stats::of(box_, ARGB32, 10, 10).is_light_ui());
        let icon = std::iter::repeat_n(0xFFE0_4020, 100);
        assert!(!Stats::of(icon, ARGB32, 10, 10).is_light_ui());
        let dark = std::iter::repeat_n(0xFF20_2020, 100);
        assert!(
            !Stats::of(dark, ARGB32, 10, 10).is_light_ui(),
            "already dark: never map twice"
        );
    }

    #[test]
    fn button_corners_fade_out() {
        assert_eq!(
            corner_coverage(0, 0, 36, 25, 6.0),
            0.0,
            "outer corner pixel is cut"
        );
        assert_eq!(corner_coverage(18, 0, 36, 25, 6.0), 1.0, "top edge stays");
        assert_eq!(corner_coverage(18, 12, 36, 25, 6.0), 1.0, "middle stays");
        assert_eq!(faded(0xFF80_8080, 0.5), 0x8040_4040);
        assert_eq!(faded(0xFF80_8080, 1.0), 0xFF80_8080);
    }
}
