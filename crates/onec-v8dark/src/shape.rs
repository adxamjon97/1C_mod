//! Rounder corners. 1C draws buttons, inputs and group frames as rounded rectangles with a
//! 2-3 px radius (four arcs) and frames as plain rectangles; just before such a path is
//! filled or stroked it is redrawn with a JetBrains-like radius. Ring paths (an outer and an
//! inner rectangle, the border of an input) keep their thickness and winding.
//! Only libcairo-v8 calls from `grphcs.so` are wrapped; plain filled rectangles (cells,
//! panels, backgrounds) and clips stay square.

use crate::colour::{JETBRAINS, Rgb, Source};
use crate::ffi::lookup;
use crate::hooks;
use crate::hooks::Ptr;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::OnceLock;

const MOVE_TO: i32 = 0;
const LINE_TO: i32 = 1;
const CURVE_TO: i32 = 2;
const CLOSE_PATH: i32 = 3;

/// Radius of buttons and inputs, as in JetBrains New UI.
const CONTROL_RADIUS: f64 = 6.0;
/// Radius of a group with its own background (a card), as in the 8.5 interface.
const CARD_RADIUS: f64 = 10.0;
/// Card outlines: JetBrains' border grey, and a light grey for 1C's own colours.
const CARD_EDGE_DARK: u32 = 0x393B40;
const CARD_EDGE_LIGHT: u32 = 0xD3D5DB;
/// JetBrains New UI primary button.
pub(crate) const PRIMARY: u32 = 0x3574F0;

#[derive(Clone, Copy, PartialEq)]
enum Paint {
    Stroke,
    Fill,
}

/// One closed subpath that is a rectangle, square or with rounded corners.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sub {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    radius: f64,
    clockwise: bool, // in cairo's y-down space
}

type Element = (i32, Vec<[f64; 2]>);

/// Closed rectangle-like subpaths: `M L L L Z` or `M (C.. L)x3 C.. Z`, every point on the
/// bounding box or inside its corner squares.
fn subpaths(elements: &[Element]) -> Option<Vec<Sub>> {
    let mut subs = Vec::new();
    let mut i = 0;
    while i < elements.len() {
        let (MOVE_TO, start) = &elements[i] else {
            return None;
        };
        let end = i + elements[i..].iter().position(|(k, _)| *k == CLOSE_PATH)?;
        let body = &elements[i + 1..end];
        if body.is_empty() || body.iter().any(|(k, _)| *k != LINE_TO && *k != CURVE_TO) {
            return None;
        }
        let points: Vec<[f64; 2]> = start
            .iter()
            .chain(body.iter().flat_map(|(_, p)| p))
            .copied()
            .collect();
        subs.push(sub(&points, body)?);
        i = end + 1;
        // the move cairo appends after a close, unless a new subpath starts there
        if matches!(elements.get(i), Some((MOVE_TO, _)))
            && elements.get(i + 1).is_none_or(|(k, _)| *k == MOVE_TO)
        {
            i += 1;
        }
    }
    (!subs.is_empty()).then_some(subs)
}

fn sub(points: &[[f64; 2]], body: &[Element]) -> Option<Sub> {
    let (x0, x1) = points
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    let (y0, y1) = points
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
    let lines = body.iter().filter(|(k, _)| *k == LINE_TO).count();
    let curved = body.len() > lines;
    // the first run of curves is one corner: its chord spans the radius on both axes
    let radius = if curved {
        let run = body.iter().position(|(k, _)| *k == CURVE_TO)?;
        let corner_end = run
            + body[run..]
                .iter()
                .position(|(k, _)| *k != CURVE_TO)
                .unwrap_or(body.len() - run);
        let from = if run == 0 {
            points[0]
        } else {
            *body[run - 1].1.last()?
        };
        let to = *body[corner_end - 1].1.last()?;
        ((to[0] - from[0]).abs() + (to[1] - from[1]).abs()) / 2.0
    } else {
        0.0
    };
    let on_edge = |p: &[f64; 2]| {
        let near = |v: f64, a: f64, b: f64| (v - a).abs() < 0.01 || (v - b).abs() < 0.01;
        let corner = (p[0] - x0).min(x1 - p[0]) <= radius + 0.01
            && (p[1] - y0).min(y1 - p[1]) <= radius + 0.01;
        near(p[0], x0, x1) || near(p[1], y0, y1) || corner
    };
    let plain = !curved && lines == 3;
    // straight edges are axis-aligned, including the closing one
    let ends = body.iter().filter_map(|(k, p)| Some((*k, *p.last()?)));
    let mut prev = points[0];
    for (kind, p) in ends.chain([(LINE_TO, points[0])]) {
        if kind == LINE_TO && p[0] != prev[0] && p[1] != prev[1] {
            return None;
        }
        prev = p;
    }
    if !(plain || curved && lines >= 3) || !points.iter().all(on_edge) {
        return None;
    }
    // shoelace over all points; positive is clockwise when y points down
    let area: f64 = points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum();
    Some(Sub {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
        radius,
        clockwise: area > 0.0,
    })
}

/// How much to grow every corner of the path, or `None` to leave it as 1C drew it.
fn growth(subs: &[Sub], paint: Paint) -> Option<f64> {
    let outer = subs
        .iter()
        .max_by(|a, b| (a.w * a.h).total_cmp(&(b.w * b.h)))?;
    let rounded_by_1c = outer.radius > 0.0;
    let frame = paint == Paint::Stroke && outer.w >= 24.0 && outer.h >= 16.0;
    if !(rounded_by_1c || frame) {
        return None; // plain filled rectangles: cells, cards, chart bars, panels
    }
    let target = (CONTROL_RADIUS * radius_scale())
        .min(outer.h / 4.0)
        .max(outer.radius);
    Some(target - outer.radius).filter(|g| *g > 0.25)
}

// --- libcairo-v8 calls ------------------------------------------------------------------

#[repr(C)]
struct CairoPath {
    status: i32,
    data: *const [f64; 2], // cairo_path_data_t: a {type, length} header or an {x, y} point
    num_data: i32,
}

type Unary = unsafe extern "C" fn(Ptr);
type Arc = unsafe extern "C" fn(Ptr, f64, f64, f64, f64, f64);

struct PathApi {
    copy_path: unsafe extern "C" fn(Ptr) -> *mut CairoPath,
    path_destroy: unsafe extern "C" fn(*mut CairoPath),
    new_path: Unary,
    new_sub_path: Unary,
    arc: Arc,
    arc_negative: Arc,
    close_path: Unary,
    rectangle: unsafe extern "C" fn(Ptr, f64, f64, f64, f64),
    get_source: unsafe extern "C" fn(Ptr) -> Ptr,
    set_line_width: unsafe extern "C" fn(Ptr, f64),
    save: Unary,
    restore: Unary,
}

static API: OnceLock<PathApi> = OnceLock::new();
static STROKE: OnceLock<Unary> = OnceLock::new();
static FILL: OnceLock<Unary> = OnceLock::new();
static FILL_PRESERVE: OnceLock<Unary> = OnceLock::new();

impl PathApi {
    fn bind(handle: Ptr) -> Self {
        let f = |name| lookup(handle, name);
        unsafe {
            PathApi {
                copy_path: std::mem::transmute(f(c"cairo_copy_path")),
                path_destroy: std::mem::transmute(f(c"cairo_path_destroy")),
                new_path: std::mem::transmute(f(c"cairo_new_path")),
                new_sub_path: std::mem::transmute(f(c"cairo_new_sub_path")),
                arc: std::mem::transmute(f(c"cairo_arc")),
                arc_negative: std::mem::transmute(f(c"cairo_arc_negative")),
                close_path: std::mem::transmute(f(c"cairo_close_path")),
                rectangle: std::mem::transmute(f(c"cairo_rectangle")),
                get_source: std::mem::transmute(f(c"cairo_get_source")),
                set_line_width: std::mem::transmute(f(c"cairo_set_line_width")),
                save: std::mem::transmute(f(c"cairo_save")),
                restore: std::mem::transmute(f(c"cairo_restore")),
            }
        }
    }

    fn elements(&self, cr: Ptr) -> Vec<Element> {
        let path = unsafe { (self.copy_path)(cr) };
        if path.is_null() {
            return Vec::new();
        }
        let p = unsafe { &*path };
        let mut out = Vec::new();
        let mut i = 0;
        while p.status == 0 && i < p.num_data && out.len() < 64 {
            let header = unsafe { p.data.add(i as usize) } as *const i32;
            let (kind, len) = unsafe { (*header, (*header.add(1)).max(1)) };
            out.push((
                kind,
                (1..len)
                    .map(|j| unsafe { *p.data.add((i + j) as usize) })
                    .collect(),
            ));
            i += len;
        }
        if i < p.num_data {
            out.clear(); // too long for a control: leave it alone
        }
        unsafe { (self.path_destroy)(path) };
        out
    }

    /// 1C only paints a card's own rectangle, so the corners a rounder card leaves open would
    /// show stale pixels: paint the form background there first.
    fn clear_corners(&self, cr: Ptr, s: &Sub) {
        let (Some(set_rgb), Some(fill)) = (hooks::cairo_set_source_rgb::V8.get(), FILL.get())
        else {
            return;
        };
        let bg = if hooks::light() {
            Rgb::new(1.0, 1.0, 1.0)
        } else {
            JETBRAINS.map(Rgb::new(1.0, 1.0, 1.0), Source::Drawn)
        };
        unsafe {
            (self.save)(cr);
            set_rgb(cr, bg.r, bg.g, bg.b);
            (self.new_path)(cr);
            (self.rectangle)(cr, s.x, s.y, s.w, s.h);
            fill(cr);
            (self.restore)(cr);
        }
    }

    /// Fills the card's rounded path, then draws its 1 px outline like an 8.5 card.
    fn fill_outlined(&self, cr: Ptr) {
        let (Some(fill_preserve), Some(stroke), Some(set_rgb)) = (
            FILL_PRESERVE.get(),
            STROKE.get(),
            hooks::cairo_set_source_rgb::V8.get(),
        ) else {
            return;
        };
        let edge = Rgb::from_hex(if hooks::light() {
            CARD_EDGE_LIGHT
        } else {
            CARD_EDGE_DARK
        });
        unsafe {
            fill_preserve(cr);
            (self.save)(cr);
            set_rgb(cr, edge.r, edge.g, edge.b);
            (self.set_line_width)(cr, 1.0);
            stroke(cr);
            (self.restore)(cr);
            (self.new_path)(cr);
        }
    }

    fn primary(&self, cr: Ptr) {
        if let Some(set_rgb) = hooks::cairo_set_source_rgb::V8.get() {
            let blue = Rgb::from_hex(PRIMARY);
            unsafe { set_rgb(cr, blue.r, blue.g, blue.b) };
            hooks::caption_on_primary();
        }
    }

    fn redraw(&self, cr: Ptr, subs: &[Sub], grow: f64) {
        unsafe { (self.new_path)(cr) };
        for s in subs {
            let k = (s.radius + grow).min(s.w / 2.0).min(s.h / 2.0).max(0.0);
            let (l, t, r, b) = (s.x + k, s.y + k, s.x + s.w - k, s.y + s.h - k);
            let corners = [
                (r, t, -FRAC_PI_2),
                (r, b, 0.0),
                (l, b, FRAC_PI_2),
                (l, t, PI),
            ];
            unsafe { (self.new_sub_path)(cr) };
            if s.clockwise {
                for (cx, cy, a) in corners {
                    unsafe { (self.arc)(cr, cx, cy, k, a, a + FRAC_PI_2) };
                }
            } else {
                for (cx, cy, a) in corners.into_iter().rev() {
                    unsafe { (self.arc_negative)(cr, cx, cy, k, a + FRAC_PI_2, a) };
                }
            }
            unsafe { (self.close_path)(cr) };
        }
    }
}

pub(crate) fn rounding_off() -> bool {
    static OFF: OnceLock<bool> = OnceLock::new();
    *OFF.get_or_init(|| std::env::var_os("V8DARK_NO_ROUND").is_some() || radius_scale() == 0.0)
}

/// `V8DARK_RADIUS=<percent>` (the launcher's slider): every radius scaled, 0 = square, 100 = default.
pub(crate) fn radius_scale() -> f64 {
    static SCALE: OnceLock<f64> = OnceLock::new();
    *SCALE.get_or_init(|| {
        let percent = std::env::var("V8DARK_RADIUS")
            .ok()
            .and_then(|v| v.trim().parse::<f64>().ok());
        percent.unwrap_or(100.0).clamp(0.0, 300.0) / 100.0
    })
}

/// `V8DARK_FRAMES=1`: show the frames of big fields (spreadsheet, HTML, calendar, lists), rounded.
/// Without it they are hidden, the borderless look of 8.5.
fn frames_shown() -> bool {
    static SHOWN: OnceLock<bool> = OnceLock::new();
    *SHOWN.get_or_init(|| std::env::var_os("V8DARK_FRAMES").is_some())
}

/// A frame around a big field (not an input or a button).
fn big_frame(outer: &Sub) -> bool {
    outer.w >= 120.0 && outer.h >= 60.0
}

/// Reshapes the path about to be painted. Returns the card that should get an outline after
/// its fill.
fn rounder(cr: Ptr, paint: Paint) -> Option<Sub> {
    let api = API.get()?;
    if rounding_off() && frames_shown() {
        return None;
    }
    let subs = subpaths(&api.elements(cr))?;
    if let Some(ring) = as_frame(&subs) {
        if big_frame(&ring[0]) && !frames_shown() {
            unsafe { (api.new_path)(cr) }; // the frame is not drawn at all
        } else if !rounding_off() {
            api.redraw(
                cr,
                &ring,
                (CONTROL_RADIUS * radius_scale()).min(ring[0].h / 4.0),
            );
        }
        return None;
    }
    if rounding_off() {
        return None;
    }
    if paint == Paint::Fill
        && let Some(card) = as_card(&subs, hooks::last_source())
    {
        api.clear_corners(cr, &card);
        api.redraw(
            cr,
            &[card],
            (CARD_RADIUS * radius_scale()).min(card.h / 4.0),
        );
        return Some(card);
    }
    if let Some(grow) = growth(&subs, paint) {
        let source = unsafe { (api.get_source)(cr) };
        if is_default_button(&subs, hooks::last_source(), hooks::yellow_gradient(source)) {
            api.primary(cr);
        }
        api.redraw(cr, &subs, grow);
    }
    None
}

/// Taxi's yellow default button ("Записать и закрыть", "Сформировать"): in the dark look it
/// becomes JetBrains' blue primary button, the way 8.5 and IDEs mark the main action.
fn is_default_button(subs: &[Sub], colour: Option<Rgb>, yellow_gradient: bool) -> bool {
    // the title bar's search field shares the yellow but is wider than any button
    let button = subs
        .iter()
        .all(|s| s.radius > 0.0 && (16.0..=40.0).contains(&s.h) && s.w <= 260.0);
    let yellow = yellow_gradient || colour.is_some_and(Rgb::is_taxi_yellow_family);
    button && !hooks::light() && yellow
}

/// A group filled with its own quiet background colour (grey or beige, not the white form):
/// bigger than a row, smaller than a panel. Saturated fills (chart bars) stay as drawn.
fn as_card(subs: &[Sub], colour: Option<Rgb>) -> Option<Sub> {
    let [s] = subs else { return None };
    let c = colour?;
    let quiet = c.chroma() < 0.25 && c.hex() != 0xFFFFFF;
    let size = (40.0..=240.0).contains(&s.h) && (120.0..=900.0).contains(&s.w);
    (s.radius == 0.0 && quiet && size).then_some(*s)
}

/// A border drawn as four thin filled edges (fields, pages, HTML and chart frames) becomes a
/// ring: the outer edge clockwise, the inner one counter-clockwise, `radius` set so the
/// inner corner stays concentric (it is negative by the thickness).
fn as_frame(subs: &[Sub]) -> Option<[Sub; 2]> {
    if subs.len() != 4 || subs.iter().any(|s| s.radius > 0.0) {
        return None;
    }
    let x0 = subs.iter().map(|s| s.x).fold(f64::MAX, f64::min);
    let y0 = subs.iter().map(|s| s.y).fold(f64::MAX, f64::min);
    let x1 = subs.iter().map(|s| s.x + s.w).fold(f64::MIN, f64::max);
    let y1 = subs.iter().map(|s| s.y + s.h).fold(f64::MIN, f64::max);
    let (w, h) = (x1 - x0, y1 - y0);
    let t = subs.iter().map(|s| s.w.min(s.h)).fold(f64::MAX, f64::min);
    let eq = |a: f64, b: f64| (a - b).abs() < 0.01;
    let edge = |s: &Sub| {
        let top_or_bottom =
            eq(s.h, t) && (eq(s.y, y0) || eq(s.y + s.h, y1)) && s.w >= w - 2.0 * t - 0.01;
        let left_or_right =
            eq(s.w, t) && (eq(s.x, x0) || eq(s.x + s.w, x1)) && s.h >= h - 2.0 * t - 0.01;
        top_or_bottom || left_or_right
    };
    if !(t > 0.0 && t <= 2.0 && w >= 24.0 && h >= 16.0 && subs.iter().all(edge)) {
        return None;
    }
    let outer = Sub {
        x: x0,
        y: y0,
        w,
        h,
        radius: 0.0,
        clockwise: true,
    };
    let inner = Sub {
        x: x0 + t,
        y: y0 + t,
        w: w - 2.0 * t,
        h: h - 2.0 * t,
        radius: -t,
        clockwise: false,
    };
    Some([outer, inner])
}

unsafe extern "C" fn v8_stroke(cr: Ptr) {
    let _ = rounder(cr, Paint::Stroke);
    unsafe { STROKE.get().expect("set by dlsym")(cr) }
}

unsafe extern "C" fn v8_fill(cr: Ptr) {
    match (rounder(cr, Paint::Fill), API.get()) {
        (Some(_card), Some(api)) => api.fill_outlined(cr),
        _ => unsafe { FILL.get().expect("set by dlsym")(cr) },
    }
}

unsafe extern "C" fn v8_fill_preserve(cr: Ptr) {
    let _ = rounder(cr, Paint::Fill);
    unsafe { FILL_PRESERVE.get().expect("set by dlsym")(cr) }
}

/// Safety: `real` must be the named cairo function. dlsym hand-off for libcairo-v8's paint calls.
pub unsafe fn swap(name: &[u8], handle: Ptr, real: Ptr) -> Option<Ptr> {
    let (cell, wrapper) = match name {
        b"cairo_stroke" => (&STROKE, v8_stroke as Unary),
        b"cairo_fill" => (&FILL, v8_fill as Unary),
        b"cairo_fill_preserve" => (&FILL_PRESERVE, v8_fill_preserve as Unary),
        _ => return None,
    };
    let _ = cell.set(unsafe { std::mem::transmute::<Ptr, Unary>(real) });
    API.get_or_init(|| PathApi::bind(handle));
    Some(wrapper as Ptr)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, w: f64, h: f64) -> Vec<Element> {
        vec![
            (MOVE_TO, vec![[x, y]]),
            (LINE_TO, vec![[x + w, y]]),
            (LINE_TO, vec![[x + w, y + h]]),
            (LINE_TO, vec![[x, y + h]]),
            (CLOSE_PATH, vec![]),
            (MOVE_TO, vec![[x, y]]),
        ]
    }

    /// What 1C draws for a button: a curve per corner, clockwise (cairo splits arcs further).
    fn rounded(x: f64, y: f64, w: f64, h: f64, r: f64) -> Vec<Element> {
        let c = |a: [f64; 2], b: [f64; 2]| (CURVE_TO, vec![a, a, b]);
        vec![
            (MOVE_TO, vec![[x, y + r]]),
            c([x, y], [x + r, y]),
            (LINE_TO, vec![[x + w - r, y]]),
            c([x + w, y], [x + w, y + r]),
            (LINE_TO, vec![[x + w, y + h - r]]),
            c([x + w, y + h], [x + w - r, y + h]),
            (LINE_TO, vec![[x + r, y + h]]),
            c([x, y + h], [x, y + h - r]),
            (CLOSE_PATH, vec![]),
        ]
    }

    #[test]
    fn cairo_rectangle_is_a_square_sub() {
        let subs = subpaths(&rect(10.5, 20.5, 100.0, 24.0)).unwrap();
        assert_eq!(
            subs,
            [Sub {
                x: 10.5,
                y: 20.5,
                w: 100.0,
                h: 24.0,
                radius: 0.0,
                clockwise: true
            }]
        );
    }

    #[test]
    fn button_radius_is_measured_and_grown() {
        let subs = subpaths(&rounded(0.0, 0.0, 78.0, 26.0, 2.0)).unwrap();
        assert_eq!(subs[0].radius, 2.0);
        assert_eq!(growth(&subs, Paint::Fill), Some(CONTROL_RADIUS - 2.0));
    }

    #[test]
    fn ring_keeps_its_thickness() {
        let mut ring = rounded(0.0, 0.0, 260.0, 23.0, 3.0);
        ring.extend(rounded(1.0, 1.0, 258.0, 21.0, 2.0));
        let subs = subpaths(&ring).unwrap();
        assert_eq!(subs.len(), 2);
        let grow = growth(&subs, Paint::Fill).unwrap();
        assert_eq!(
            (subs[0].radius + grow) - (subs[1].radius + grow),
            1.0,
            "border stays 1 px"
        );
    }

    #[test]
    fn cells_panels_and_odd_shapes_stay() {
        let cell = subpaths(&rect(0.0, 0.0, 120.0, 28.0)).unwrap();
        assert_eq!(growth(&cell, Paint::Fill), None, "filled cell");
        assert!(growth(&cell, Paint::Stroke).is_some(), "stroked frame");
        let mut slanted = rect(0.0, 0.0, 50.0, 20.0);
        slanted[1].1 = vec![[50.0, 3.0]];
        assert!(subpaths(&slanted).is_none());
        assert!(
            subpaths(&rect(0.0, 0.0, 50.0, 20.0)[..4]).is_none(),
            "open path"
        );
        let card = subpaths(&rect(0.0, 0.0, 280.0, 64.0)).unwrap();
        assert_eq!(
            growth(&card, Paint::Fill),
            None,
            "filled card: its corners would show what is below"
        );
        let panel = subpaths(&rect(0.0, 0.0, 1129.0, 623.0)).unwrap();
        assert_eq!(growth(&panel, Paint::Fill), None, "panel");
        let tick = subpaths(&rect(0.0, 0.0, 6.0, 6.0)).unwrap();
        assert!(as_frame(&tick).is_none());
        assert_eq!(growth(&tick, Paint::Stroke), None);
    }

    #[test]
    fn four_edges_become_a_ring() {
        let mut edges = rect(10.0, 10.0, 300.0, 1.0);
        edges.extend(rect(10.0, 38.0, 300.0, 1.0));
        edges.extend(rect(10.0, 11.0, 1.0, 27.0));
        edges.extend(rect(309.0, 11.0, 1.0, 27.0));
        let [outer, inner] = as_frame(&subpaths(&edges).unwrap()).unwrap();
        assert_eq!(
            (outer.x, outer.y, outer.w, outer.h),
            (10.0, 10.0, 300.0, 29.0)
        );
        assert_eq!(
            (inner.x, inner.w, inner.radius, inner.clockwise),
            (11.0, 298.0, -1.0, false)
        );
        let mut thick = rect(0.0, 0.0, 300.0, 5.0);
        thick.extend(rect(0.0, 0.0, 1.0, 5.0));
        thick.extend(rect(0.0, 0.0, 1.0, 5.0));
        thick.extend(rect(0.0, 0.0, 1.0, 5.0));
        assert!(
            as_frame(&subpaths(&thick).unwrap()).is_none(),
            "not a frame"
        );
    }

    #[test]
    fn quiet_groups_become_cards_bars_and_panels_do_not() {
        let group = subpaths(&rect(10.0, 10.0, 280.0, 64.0)).unwrap();
        let panel_beige = Some(Rgb::from_hex(0xFAF9F3));
        assert!(as_card(&group, panel_beige).is_some());
        assert!(
            as_card(&group, Some(Rgb::from_hex(0x1C6E8C))).is_none(),
            "a chart bar"
        );
        assert!(
            as_card(&group, Some(Rgb::from_hex(0xFFFFFF))).is_none(),
            "the form itself"
        );
        assert!(
            as_card(&group, None).is_none(),
            "a pattern or bitmap source"
        );
        let row = subpaths(&rect(0.0, 0.0, 600.0, 28.0)).unwrap();
        assert!(as_card(&row, panel_beige).is_none());
    }

    #[test]
    fn yellow_default_button_turns_primary() {
        let button = subpaths(&rounded(0.0, 0.0, 100.0, 26.0, 2.0)).unwrap();
        assert!(is_default_button(
            &button,
            Some(Rgb::from_hex(0xFFE680)),
            false
        ));
        assert!(
            is_default_button(&button, None, true),
            "yellow gradient face"
        );
        assert!(
            !is_default_button(&button, Some(Rgb::from_hex(0xEEEEEE)), false),
            "plain button"
        );
        let card = subpaths(&rect(0.0, 0.0, 300.0, 80.0)).unwrap();
        assert!(
            !is_default_button(&card, Some(Rgb::from_hex(0xFFE680)), true),
            "a yellow panel"
        );
        let search = subpaths(&rounded(0.0, 0.0, 300.0, 26.0, 3.0)).unwrap();
        assert!(
            !is_default_button(&search, None, true),
            "title bar search field"
        );
    }

    #[test]
    fn only_big_fields_lose_their_frame() {
        let field = |w, h| Sub {
            x: 0.0,
            y: 0.0,
            w,
            h,
            radius: 0.0,
            clockwise: true,
        };
        assert!(big_frame(&field(500.0, 220.0)), "spreadsheet or HTML");
        assert!(!big_frame(&field(300.0, 29.0)), "an input keeps its frame");
        assert!(!big_frame(&field(60.0, 200.0)), "a narrow strip");
    }
}
