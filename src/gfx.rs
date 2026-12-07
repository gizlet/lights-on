//! Drawing on a 640×480 canvas scaled to the window, and text from atlases
//! that hold only the characters each size has drawn, each rasterized once.
//! Adapted from gizlet/overeaten (MIT), following kb raylib-perf: every shape
//! is a textured quad from one 128×128 ShapeAtlas, so a whole frame is a few
//! RL_QUADS batches on one texture plus the glyph atlases.

use raylib_sys::{self as ffi, Camera2D, Color, Font, GlyphInfo, Image, Rectangle, Texture2D, Vector2};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::path::PathBuf;
use std::sync::OnceLock;

thread_local! {
    static VERTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn count(n: usize) {
    VERTS.with(|v| v.set(v.get() + n));
}

/// Vertices drawn through gfx since the frame began (kb raylib-perf: keep a frame under ~3,500).
pub fn vertices() -> usize {
    VERTS.with(|v| v.get())
}

pub const W: f32 = 640.0;
pub const H: f32 = 480.0;

/// Noto Sans SC Bold, subset to the game's text (SIL Open Font License).
static BODY: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Bold-subset.otf");
/// ZCOOL KuaiLe, subset to the titles and stamps (SIL Open Font License).
static FUN: &[u8] = include_bytes!("../assets/fonts/ZCOOLKuaiLe-subset.ttf");
/// DSEG7 Classic Bold, for meters and the clock (SIL Open Font License).
static SEG: &[u8] = include_bytes!("../assets/fonts/DSEG7Classic-Bold.ttf");

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Face {
    Body,
    Fun,
    Seg,
}

fn face_data(face: Face) -> &'static [u8] {
    static SHARED: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    match face {
        // Gizlet Sans from the Runtime when it is there; the bundled subset otherwise.
        Face::Body => SHARED
            .get_or_init(|| {
                let directory = PathBuf::from(std::env::var_os("GIZLET_FONT_DIR")?);
                std::fs::read(directory.join("GizletSans-Bold.ttf")).ok()
            })
            .as_deref()
            .unwrap_or(BODY),
        Face::Fun => FUN,
        Face::Seg => SEG,
    }
}

pub const fn rgb(hex: u32) -> Color {
    Color { r: (hex >> 16) as u8, g: (hex >> 8) as u8, b: hex as u8, a: 255 }
}

pub fn fade(c: Color, a: f32) -> Color {
    Color { a: (c.a as f32 * a.clamp(0.0, 1.0)) as u8, ..c }
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color { r: l(a.r, b.r), g: l(a.g, b.g), b: l(a.b, b.b), a: l(a.a, b.a) }
}

pub fn v(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}

pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Overshoots a little and settles: for things that pop in.
pub fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + t * t * (2.7 * t + 1.7)
}

// ---- The view ----------------------------------------------------------

#[derive(Clone, Copy)]
pub struct View {
    pub zoom: f32,
    pub ox: f32,
    pub oy: f32,
    /// Window pixels per canvas pixel, for text atlases.
    pub px: f32,
}

thread_local! {
    static FONTS: RefCell<Fonts> = RefCell::new(Fonts::default());
    static EDGES: std::cell::Cell<(f32, f32, f32, f32)> = const { std::cell::Cell::new((0.0, 0.0, W, H)) };
    static SHAPES: RefCell<Option<Texture2D>> = const { RefCell::new(None) };
    static BIG_DISC: RefCell<Option<Texture2D>> = const { RefCell::new(None) };
}

/// The window's edges in canvas pixels this frame, as (left, top, right,
/// bottom): wider than the canvas when the window is wider than 4:3.
pub fn edges() -> (f32, f32, f32, f32) {
    EDGES.with(|e| e.get())
}

/// The drawing area and window pixels per drawing unit. On macOS a high-DPI
/// window draws in framebuffer pixels; elsewhere raylib scales points itself.
fn surface() -> (f32, f32, f32) {
    unsafe {
        if cfg!(target_os = "macos") {
            (ffi::GetRenderWidth() as f32, ffi::GetRenderHeight() as f32, 1.0)
        } else {
            (ffi::GetScreenWidth() as f32, ffi::GetScreenHeight() as f32, ffi::GetWindowScaleDPI().x.max(1.0))
        }
    }
}

/// Computes this frame's view and releases text textures from the previous frame.
pub fn begin_frame() -> View {
    VERTS.with(|v| v.set(0));
    let (sw, sh, dpi) = surface();
    let zoom = (sw / W).min(sh / H).max(0.05);
    let view = View { zoom, ox: ((sw - W * zoom) / 2.0).floor(), oy: ((sh - H * zoom) / 2.0).floor(), px: zoom * dpi };
    EDGES.with(|e| e.set((-view.ox / zoom, -view.oy / zoom, (sw - view.ox) / zoom, (sh - view.oy) / zoom)));
    FONTS.with(|f| f.borrow_mut().frame(view.px));
    view
}

/// Releases cached 2D textures and font atlases; call before the window closes.
pub fn unload() {
    for slot in [&SHAPES, &BIG_DISC] {
        slot.with(|s| {
            if let Some(t) = s.borrow_mut().take() {
                unsafe { ffi::UnloadTexture(t) };
            }
        });
    }
    FONTS.with(|f| {
        let mut f = f.borrow_mut();
        for t in f.retired.drain(..) {
            unsafe { ffi::UnloadTexture(t) };
        }
        for (_, a) in f.atlases.drain() {
            if let Some(t) = a.texture {
                unsafe { ffi::UnloadTexture(t) };
            }
        }
    });
}

pub fn camera(view: View, shake: (f32, f32)) -> Camera2D {
    Camera2D {
        offset: v(view.ox + shake.0 * view.zoom, view.oy + shake.1 * view.zoom),
        target: v(0.0, 0.0),
        rotation: 0.0,
        zoom: view.zoom,
    }
}

/// Covers whatever lies outside the canvas. Drawn in canvas pixels inside the
/// view's camera: outside a 2D mode raylib scales by the window's DPI on
/// macOS, which would widen the bars over the canvas.
pub fn letterbox(c: Color) {
    let m = 1.0e5;
    rect(-m, -m, m, H + 2.0 * m, c);
    rect(W, -m, m, H + 2.0 * m, c);
    rect(0.0, -m, W, m, c);
    rect(0.0, H, W, m, c);
}

// ---- Shapes (batched through a single 128×128 procedural ShapeAtlas) ------

const ATLAS_SZ: usize = 128;
const TILE_SZ: usize = 64;
const WHITE_UV: (f32, f32) = (32.0 / 128.0, 32.0 / 128.0);
const DISC_R: f32 = 28.5;

fn shape_atlas_pixels() -> Vec<u8> {
    let mut px = vec![0u8; ATLAS_SZ * ATLAS_SZ * 4];
    let mut put = |x: usize, y: usize, a: f32| {
        let i = (y * ATLAS_SZ + x) * 4;
        px[i] = 255;
        px[i + 1] = 255;
        px[i + 2] = 255;
        px[i + 3] = (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    };
    // 5-pointed star vertices matching ui::star (top point at -PI/2, inner ratio 0.45).
    let mut star_pts = [(0.0f32, 0.0f32); 10];
    for (i, pt) in star_pts.iter_mut().enumerate() {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { DISC_R } else { DISC_R * 0.45 };
        *pt = (a.cos() * r, a.sin() * r);
    }
    for ty in 0..TILE_SZ {
        for tx in 0..TILE_SZ {
            let fx = tx as f32 + 0.5 - 32.0;
            let fy = ty as f32 + 0.5 - 32.0;
            let d = fx.hypot(fy);
            // Tile (0, 0): crisp antialiased disc; center (32, 32) is opaque white.
            let disc_a = if tx >= 2 && tx < TILE_SZ - 2 && ty >= 2 && ty < TILE_SZ - 2 {
                (DISC_R + 0.5 - d).clamp(0.0, 1.0)
            } else {
                0.0
            };
            put(tx, ty, disc_a);
            // Tile (1, 0): linear radial glow matching DrawCircleGradient.
            let glow_a = if tx >= 1 && tx < TILE_SZ - 1 && ty >= 1 && ty < TILE_SZ - 1 {
                (1.0 - d / 30.0).clamp(0.0, 1.0)
            } else {
                0.0
            };
            put(TILE_SZ + tx, ty, glow_a);
            // Tile (1, 1): 5-pointed star SDF.
            let star_a = if tx >= 2 && tx < TILE_SZ - 2 && ty >= 2 && ty < TILE_SZ - 2 {
                let mut inside = false;
                let mut min_d2 = f32::MAX;
                for i in 0..10 {
                    let (ax, ay) = star_pts[i];
                    let (bx, by) = star_pts[(i + 1) % 10];
                    if (ay > fy) != (by > fy) && fx < (bx - ax) * (fy - ay) / (by - ay) + ax {
                        inside = !inside;
                    }
                    let (ex, ey) = (bx - ax, by - ay);
                    let t = (((fx - ax) * ex + (fy - ay) * ey) / (ex * ex + ey * ey).max(1e-6)).clamp(0.0, 1.0);
                    let (dx, dy) = (fx - (ax + ex * t), fy - (ay + ey * t));
                    min_d2 = min_d2.min(dx * dx + dy * dy);
                }
                let sd = if inside { -min_d2.sqrt() } else { min_d2.sqrt() };
                (0.5 - sd).clamp(0.0, 1.0)
            } else {
                0.0
            };
            put(TILE_SZ + tx, TILE_SZ + ty, star_a);
        }
    }
    px
}

fn shape_atlas() -> Option<Texture2D> {
    SHAPES.with(|slot| {
        if let Some(t) = *slot.borrow() {
            return Some(t);
        }
        if !unsafe { ffi::IsWindowReady() } {
            return None;
        }
        let mut px = shape_atlas_pixels();
        let t = unsafe {
            let img = ffi::Image {
                data: px.as_mut_ptr().cast(),
                width: ATLAS_SZ as i32,
                height: ATLAS_SZ as i32,
                mipmaps: 1,
                format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
            };
            let t = ffi::LoadTextureFromImage(img);
            ffi::SetTextureFilter(t, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            ffi::SetTextureWrap(t, ffi::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
            t
        };
        *slot.borrow_mut() = Some(t);
        Some(t)
    })
}

#[inline]
unsafe fn emit_quad(x0: f32, y0: f32, x1: f32, y1: f32, u0: f32, v0: f32, u1: f32, v1: f32) {
    count(4);
    ffi::rlTexCoord2f(u0, v0);
    ffi::rlVertex2f(x0, y0);
    ffi::rlTexCoord2f(u0, v1);
    ffi::rlVertex2f(x0, y1);
    ffi::rlTexCoord2f(u1, v1);
    ffi::rlVertex2f(x1, y1);
    ffi::rlTexCoord2f(u1, v0);
    ffi::rlVertex2f(x1, y0);
}

#[inline]
unsafe fn emit_solid_quad(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32)) {
    count(4);
    ffi::rlTexCoord2f(WHITE_UV.0, WHITE_UV.1);
    ffi::rlVertex2f(p0.0, p0.1);
    ffi::rlVertex2f(p1.0, p1.1);
    ffi::rlVertex2f(p2.0, p2.1);
    ffi::rlVertex2f(p3.0, p3.1);
}

pub fn rect(x: f32, y: f32, w: f32, h: f32, c: Color) {
    if w <= 0.0 || h <= 0.0 || c.a == 0 {
        return;
    }
    if let Some(atlas) = shape_atlas() {
        unsafe {
            ffi::rlSetTexture(atlas.id);
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlColor4ub(c.r, c.g, c.b, c.a);
            emit_quad(x, y, x + w, y + h, WHITE_UV.0, WHITE_UV.1, WHITE_UV.0, WHITE_UV.1);
            ffi::rlEnd();
        }
        return;
    }
    unsafe { ffi::DrawRectangleRec(Rectangle { x, y, width: w, height: h }, c) }
}

fn segs_lines(r: f32) -> i32 {
    // Keep >= 4: raylib rshapes.c:1194 auto-tessellates into 12-20+ segments if < 4.
    ((r * 0.35).ceil() as i32).clamp(4, 6)
}

pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    if w <= 0.0 || h <= 0.0 || c.a == 0 {
        return;
    }
    let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if rad <= 2.5 {
        rect(x, y, w, h, c);
        return;
    }
    if rad <= 42.0 {
        if let Some(atlas) = shape_atlas() {
            // 7-quad rounded rect from Tile (0,0): 4 corners + 3 interior bars = 28 vertices.
            let pad = rad * (1.5 / DISC_R);
            let (u0, um, u1) = (2.0 / 128.0, 32.0 / 128.0, 62.0 / 128.0);
            let (x0, x1, x2, x3) = (x - pad, x + rad, x + w - rad, x + w + pad);
            let (y0, y1, y2, y3) = (y - pad, y + rad, y + h - rad, y + h + pad);
            unsafe {
                ffi::rlSetTexture(atlas.id);
                ffi::rlBegin(ffi::RL_QUADS as i32);
                ffi::rlColor4ub(c.r, c.g, c.b, c.a);
                emit_quad(x0, y0, x1, y1, u0, u0, um, um);
                emit_quad(x2, y0, x3, y1, um, u0, u1, um);
                emit_quad(x0, y2, x1, y3, u0, um, um, u1);
                emit_quad(x2, y2, x3, y3, um, um, u1, u1);
                if x2 > x1 {
                    emit_quad(x1, y, x2, y + h, WHITE_UV.0, WHITE_UV.1, WHITE_UV.0, WHITE_UV.1);
                }
                if y2 > y1 {
                    emit_quad(x, y1, x1, y2, WHITE_UV.0, WHITE_UV.1, WHITE_UV.0, WHITE_UV.1);
                    emit_quad(x2, y1, x + w, y2, WHITE_UV.0, WHITE_UV.1, WHITE_UV.0, WHITE_UV.1);
                }
                ffi::rlEnd();
            }
            return;
        }
    }
    let roundness = (2.0 * rad / w.min(h)).min(1.0);
    unsafe { ffi::DrawRectangleRounded(Rectangle { x, y, width: w, height: h }, roundness, segs_lines(rad), c) }
}

pub fn rrect_lines(x: f32, y: f32, w: f32, h: f32, r: f32, thick: f32, c: Color) {
    if w <= thick || h <= thick || thick <= 0.0 || c.a == 0 {
        return;
    }
    if let Some(atlas) = shape_atlas() {
        let r_out = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let r_in = (r_out - thick).max(0.0);
        let segs = segs_lines(r_out) as usize;
        unsafe {
            ffi::rlSetTexture(atlas.id);
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlColor4ub(c.r, c.g, c.b, c.a);
            // Four straight sides between the corner arcs.
            if w > 2.0 * r_out {
                let (x0, x1) = (x + r_out, x + w - r_out);
                emit_solid_quad((x0, y), (x0, y + thick), (x1, y + thick), (x1, y));
                emit_solid_quad((x0, y + h - thick), (x0, y + h), (x1, y + h), (x1, y + h - thick));
            }
            if h > 2.0 * r_out {
                let (y0, y1) = (y + r_out, y + h - r_out);
                emit_solid_quad((x, y0), (x, y1), (x + thick, y1), (x + thick, y0));
                emit_solid_quad((x + w - thick, y0), (x + w - thick, y1), (x + w, y1), (x + w, y0));
            }
            if r_out > 0.25 {
                let corners = [
                    (x + r_out, y + r_out, std::f32::consts::PI),
                    (x + w - r_out, y + r_out, 1.5 * std::f32::consts::PI),
                    (x + w - r_out, y + h - r_out, 0.0),
                    (x + r_out, y + h - r_out, std::f32::consts::FRAC_PI_2),
                ];
                let step = std::f32::consts::FRAC_PI_2 / segs as f32;
                for (cx, cy, a0) in corners {
                    let (mut s0, mut c0) = a0.sin_cos();
                    for i in 1..=segs {
                        let (s1, c1) = (a0 + step * i as f32).sin_cos();
                        emit_solid_quad(
                            (cx + c0 * r_out, cy + s0 * r_out),
                            (cx + c0 * r_in, cy + s0 * r_in),
                            (cx + c1 * r_in, cy + s1 * r_in),
                            (cx + c1 * r_out, cy + s1 * r_out),
                        );
                        s0 = s1;
                        c0 = c1;
                    }
                }
            }
            ffi::rlEnd();
        }
        return;
    }
    let (x, y, w, h) = (x + thick / 2.0, y + thick / 2.0, w - thick, h - thick);
    let roundness = (2.0 * (r - thick / 2.0).max(0.5) / w.min(h)).min(1.0);
    unsafe {
        ffi::DrawRectangleRoundedLinesEx(Rectangle { x, y, width: w, height: h }, roundness, segs_lines(r), thick, c)
    }
}

/// A 256×256 antialiased disc for circles too large for the ShapeAtlas's 64-pixel one, which
/// would look soft when stretched. Only a few things are that large (the title's bulb).
fn big_disc() -> Option<Texture2D> {
    BIG_DISC.with(|slot| {
        if let Some(t) = *slot.borrow() {
            return Some(t);
        }
        if !unsafe { ffi::IsWindowReady() } {
            return None;
        }
        const N: usize = 256;
        let mut px = vec![0u8; N * N * 4];
        for y in 0..N {
            for x in 0..N {
                let d = (x as f32 + 0.5 - 128.0).hypot(y as f32 + 0.5 - 128.0);
                let i = (y * N + x) * 4;
                px[i..i + 3].copy_from_slice(&[255, 255, 255]);
                px[i + 3] = ((126.0 + 0.5 - d).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
        let t = unsafe {
            let img = ffi::Image {
                data: px.as_mut_ptr().cast(),
                width: N as i32,
                height: N as i32,
                mipmaps: 1,
                format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
            };
            let t = ffi::LoadTextureFromImage(img);
            ffi::SetTextureFilter(t, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            ffi::SetTextureWrap(t, ffi::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
            t
        };
        *slot.borrow_mut() = Some(t);
        Some(t)
    })
}

pub fn circle(x: f32, y: f32, r: f32, c: Color) {
    if r <= 0.0 || c.a == 0 {
        return;
    }
    let px = FONTS.with(|f| f.borrow().px).max(1.0);
    if r * px > 30.0 {
        if let Some(t) = big_disc() {
            let half = r * (128.0 / 126.0);
            unsafe {
                ffi::rlSetTexture(t.id);
                ffi::rlBegin(ffi::RL_QUADS as i32);
                ffi::rlColor4ub(c.r, c.g, c.b, c.a);
                emit_quad(x - half, y - half, x + half, y + half, 0.0, 0.0, 1.0, 1.0);
                ffi::rlEnd();
            }
            return;
        }
    }
    if let Some(atlas) = shape_atlas() {
        {
            let half = r * (30.0 / DISC_R);
            let (u0, u1) = (2.0 / 128.0, 62.0 / 128.0);
            unsafe {
                ffi::rlSetTexture(atlas.id);
                ffi::rlBegin(ffi::RL_QUADS as i32);
                ffi::rlColor4ub(c.r, c.g, c.b, c.a);
                emit_quad(x - half, y - half, x + half, y + half, u0, u0, u1, u1);
                ffi::rlEnd();
            }
            return;
        }
    }
    unsafe { ffi::DrawCircleV(v(x, y), r, c) }
}

/// A band from radius `r0` to `r1` between `a0` and `a1` degrees, clockwise on screen from +x,
/// in quads of at most 9 degrees from the ShapeAtlas's white point.
pub fn arc(x: f32, y: f32, r0: f32, r1: f32, a0: f32, a1: f32, c: Color) {
    if r1 <= r0 || a1 <= a0 || c.a == 0 {
        return;
    }
    let Some(atlas) = shape_atlas() else { return };
    let segs = (((a1 - a0) / 9.0).ceil() as usize).max(1);
    let step = (a1 - a0).to_radians() / segs as f32;
    let start = a0.to_radians();
    unsafe {
        ffi::rlSetTexture(atlas.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        let (mut s0, mut c0) = start.sin_cos();
        for i in 1..=segs {
            let (s1, c1) = (start + step * i as f32).sin_cos();
            emit_solid_quad(
                (x + c0 * r1, y + s0 * r1),
                (x + c0 * r0, y + s0 * r0),
                (x + c1 * r0, y + s1 * r0),
                (x + c1 * r1, y + s1 * r1),
            );
            s0 = s1;
            c0 = c1;
        }
        ffi::rlEnd();
    }
}

pub fn line(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, c: Color) {
    if thick <= 0.0 || c.a == 0 {
        return;
    }
    let (dx, dy) = (x2 - x1, y2 - y1);
    let len = dx.hypot(dy);
    if len <= 1e-4 {
        return;
    }
    if let Some(atlas) = shape_atlas() {
        let (nx, ny) = (-dy / len * (thick * 0.5), dx / len * (thick * 0.5));
        unsafe {
            ffi::rlSetTexture(atlas.id);
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlColor4ub(c.r, c.g, c.b, c.a);
            emit_solid_quad((x1 - nx, y1 - ny), (x1 + nx, y1 + ny), (x2 + nx, y2 + ny), (x2 - nx, y2 - ny));
            ffi::rlEnd();
        }
        return;
    }
    unsafe { ffi::DrawLineEx(v(x1, y1), v(x2, y2), thick, c) }
}

/// A filled triangle in any winding.
pub fn tri(a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color) {
    if col.a == 0 {
        return;
    }
    let cross = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let (b, c) = if cross > 0.0 { (c, b) } else { (b, c) };
    if let Some(atlas) = shape_atlas() {
        unsafe {
            ffi::rlSetTexture(atlas.id);
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlColor4ub(col.r, col.g, col.b, col.a);
            emit_solid_quad(a, b, c, c);
            ffi::rlEnd();
        }
        return;
    }
    unsafe { ffi::DrawTriangle(v(a.0, a.1), v(b.0, b.1), v(c.0, c.1), col) }
}

/// A five-pointed star centred at `(x, y)` with outer radius `r`, drawn from ShapeAtlas.
pub fn star_shape(x: f32, y: f32, r: f32, c: Color) {
    if r <= 0.0 || c.a == 0 {
        return;
    }
    if let Some(atlas) = shape_atlas() {
        let half = r * (30.0 / DISC_R);
        let (u0, u1) = (66.0 / 128.0, 126.0 / 128.0);
        unsafe {
            ffi::rlSetTexture(atlas.id);
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlColor4ub(c.r, c.g, c.b, c.a);
            emit_quad(x - half, y - half, x + half, y + half, u0, u0, u1, u1);
            ffi::rlEnd();
        }
        return;
    }
    circle(x, y, r, c);
}

pub fn grad_v(x: f32, y: f32, w: f32, h: f32, top: Color, bottom: Color) {
    count(4);
    if let Some(atlas) = shape_atlas() {
        unsafe {
            ffi::rlSetTexture(atlas.id);
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlTexCoord2f(WHITE_UV.0, WHITE_UV.1);
            ffi::rlColor4ub(top.r, top.g, top.b, top.a);
            ffi::rlVertex2f(x, y);
            ffi::rlColor4ub(bottom.r, bottom.g, bottom.b, bottom.a);
            ffi::rlVertex2f(x, y + h);
            ffi::rlVertex2f(x + w, y + h);
            ffi::rlColor4ub(top.r, top.g, top.b, top.a);
            ffi::rlVertex2f(x + w, y);
            ffi::rlEnd();
        }
        return;
    }
    unsafe { ffi::DrawRectangleGradientEx(Rectangle { x, y, width: w, height: h }, top, bottom, bottom, top) }
}

/// A soft round light that fades to nothing at `r`.
pub fn glow(x: f32, y: f32, r: f32, c: Color) {
    if r <= 0.0 || c.a == 0 {
        return;
    }
    // Medium/small glows: 1 batched quad from ShapeAtlas Tile (1, 0).
    // Giant background glows (> 180): untextured 16-segment fan to save Panfrost fill bandwidth.
    if r <= 180.0 {
        if let Some(atlas) = shape_atlas() {
            let half = r * (31.0 / 30.0);
            let (u0, u1) = (65.0 / 128.0, 127.0 / 128.0);
            let (v0, v1) = (1.0 / 128.0, 63.0 / 128.0);
            unsafe {
                ffi::rlSetTexture(atlas.id);
                ffi::rlBegin(ffi::RL_QUADS as i32);
                ffi::rlColor4ub(c.r, c.g, c.b, c.a);
                emit_quad(x - half, y - half, x + half, y + half, u0, v0, u1, v1);
                ffi::rlEnd();
            }
            return;
        }
    }
    let segs = 16usize;
    let step = std::f32::consts::TAU / segs as f32;
    unsafe {
        ffi::rlSetTexture(ffi::rlGetTextureIdDefault());
        ffi::rlBegin(ffi::RL_QUADS as i32);
        let mut i = 0;
        while i < segs {
            let a0 = i as f32 * step;
            let a1 = (i + 1) as f32 * step;
            let a2 = (i + 2) as f32 * step;
            ffi::rlColor4ub(c.r, c.g, c.b, c.a);
            ffi::rlVertex2f(x, y);
            ffi::rlColor4ub(c.r, c.g, c.b, 0);
            ffi::rlVertex2f(x + a2.cos() * r, y + a2.sin() * r);
            ffi::rlVertex2f(x + a1.cos() * r, y + a1.sin() * r);
            ffi::rlVertex2f(x + a0.cos() * r, y + a0.sin() * r);
            i += 2;
        }
        ffi::rlEnd();
    }
}

/// Draws what `f` draws moved to `(x, y)`, turned by `deg` and scaled.
pub fn transformed(x: f32, y: f32, deg: f32, sx: f32, sy: f32, f: impl FnOnce()) {
    unsafe {
        ffi::rlPushMatrix();
        ffi::rlTranslatef(x, y, 0.0);
        ffi::rlRotatef(deg, 0.0, 0.0, 1.0);
        ffi::rlScalef(sx, sy, 1.0);
    }
    f();
    unsafe { ffi::rlPopMatrix() };
}

// ---- Text --------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Clear pixels round each glyph in an atlas, so filtering never reaches a neighbour.
const PAD: i32 = 2;

/// The glyphs one pixel size has drawn, packed in rows on one texture.
///
/// Each glyph is rasterized once on demand for this size. The texture is
/// uploaded again when glyphs are added.
struct Atlas {
    face: Face,
    px: i32,
    width: i32,
    height: i32,
    /// Grey and alpha for each pixel, as raylib's own font atlases hold them.
    pixels: Vec<u8>,
    recs: Vec<Rectangle>,
    glyphs: Vec<GlyphInfo>,
    /// Characters asked for so far, including any the font lacks.
    asked: HashSet<char>,
    /// The row being filled: where its next glyph goes, its top and its height so far.
    row: (i32, i32, i32),
    texture: Option<Texture2D>,
    /// Whether glyphs were added since the texture was uploaded.
    stale: bool,
}

impl Atlas {
    fn new(face: Face, px: i32) -> Atlas {
        Atlas {
            face,
            px,
            width: (((px + 2 * PAD) * 8) as u32).next_power_of_two().clamp(64, 2048) as i32,
            height: 0,
            pixels: Vec::new(),
            recs: Vec::new(),
            glyphs: Vec::new(),
            asked: HashSet::new(),
            row: (0, 0, 0),
            texture: None,
            stale: false,
        }
    }

    /// Rasterizes the characters of `s` it has not been asked for before.
    fn add(&mut self, s: &str) {
        let new: Vec<i32> = s.chars().filter(|&c| self.asked.insert(c)).map(|c| c as i32).collect();
        if new.is_empty() {
            return;
        }
        let mut found = 0;
        let font = face_data(self.face);
        unsafe {
            let glyphs = ffi::LoadFontData(
                font.as_ptr(),
                font.len() as i32,
                self.px,
                new.as_ptr(),
                new.len() as i32,
                ffi::FontType::FONT_DEFAULT as i32,
                &mut found,
            );
            if !glyphs.is_null() {
                for g in std::slice::from_raw_parts(glyphs, found.max(0) as usize) {
                    self.place(g);
                }
                ffi::UnloadFontData(glyphs, found);
            }
        }
        // raylib draws a character the font lacks as '?'.
        if (found.max(0) as usize) < new.len() {
            self.add("?");
        }
    }

    /// Copies a rasterized glyph into the next free place, growing the atlas downwards.
    fn place(&mut self, g: &GlyphInfo) {
        let (w, h) = (g.image.width.max(0), g.image.height.max(0));
        if self.row.0 > 0 && self.row.0 + w + 2 * PAD > self.width {
            self.row = (0, self.row.1 + self.row.2, 0);
        }
        let bottom = self.row.1 + h + 2 * PAD;
        if bottom > self.height {
            let mut height = self.height.max(16);
            while height < bottom {
                height *= 2;
            }
            let added = ((height - self.height) * self.width) as usize;
            self.pixels.extend([255u8, 0].repeat(added));
            self.height = height;
        }
        let (x0, y0) = (self.row.0 + PAD, self.row.1 + PAD);
        if !g.image.data.is_null() && w > 0 {
            let src = unsafe { std::slice::from_raw_parts(g.image.data as *const u8, (w * h) as usize) };
            for (y, line) in src.chunks_exact(w as usize).enumerate() {
                let at = ((y0 as usize + y) * self.width as usize + x0 as usize) * 2;
                for (x, &alpha) in line.iter().enumerate() {
                    self.pixels[at + x * 2 + 1] = alpha;
                }
            }
        }
        self.recs.push(Rectangle { x: x0 as f32, y: y0 as f32, width: w as f32, height: h as f32 });
        let image = Image { data: std::ptr::null_mut(), width: 0, height: 0, mipmaps: 0, format: 0 };
        self.glyphs.push(GlyphInfo { image, ..*g });
        self.row.0 += w + 2 * PAD;
        self.row.2 = self.row.2.max(h + 2 * PAD);
        self.stale = true;
    }

    /// Uploads the glyphs so far. Returns the texture this replaces.
    fn upload(&mut self) -> Option<Texture2D> {
        if self.glyphs.is_empty() {
            return None;
        }
        let image = Image {
            data: self.pixels.as_mut_ptr().cast(),
            width: self.width,
            height: self.height,
            mipmaps: 1,
            format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA as i32,
        };
        let texture = unsafe { ffi::LoadTextureFromImage(image) };
        unsafe { ffi::SetTextureFilter(texture, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32) };
        self.stale = false;
        self.texture.replace(texture)
    }

    /// The atlas as a raylib font, valid until glyphs are next added.
    fn font(&self) -> Font {
        Font {
            baseSize: self.px,
            glyphCount: self.glyphs.len() as i32,
            glyphPadding: PAD,
            texture: self.texture.unwrap_or_default(),
            recs: self.recs.as_ptr().cast_mut(),
            glyphs: self.glyphs.as_ptr().cast_mut(),
        }
    }
}

#[derive(Default)]
struct Fonts {
    px: f32,
    atlases: HashMap<(Face, i32), Atlas>,
    /// Textures replaced this frame, which its batch may still draw with.
    retired: Vec<Texture2D>,
}

impl Fonts {
    fn frame(&mut self, px: f32) {
        for t in self.retired.drain(..) {
            unsafe { ffi::UnloadTexture(t) };
        }
        if (px - self.px).abs() > 1e-3 {
            for (_, a) in self.atlases.drain() {
                if let Some(t) = a.texture {
                    unsafe { ffi::UnloadTexture(t) };
                }
            }
            self.px = px;
        }
    }

    /// The font for `size` canvas pixels holding `s`'s characters. Measuring
    /// needs only the glyphs' metrics, so the texture is brought up to date
    /// only to `draw`.
    fn get(&mut self, face: Face, size: f32, s: &str, draw: bool) -> Font {
        // Sizes snap to steps of about 12%, so text that grows or shrinks
        // in an animation reuses a few atlases instead of rasterizing one
        // for every size it passes through; DrawTextEx scales the rest.
        let want = (size * self.px).max(1.0);
        let px = (2f32.powf((want.log2() * 6.0).round() / 6.0).round() as i32).clamp(8, 240);
        let a = self.atlases.entry((face, px)).or_insert_with(|| Atlas::new(face, px));
        a.add(s);
        if a.texture.is_none() || (draw && a.stale) {
            self.retired.extend(a.upload());
        }
        a.font()
    }
}

pub fn measure_in(face: Face, s: &str, size: f32) -> f32 {
    let Ok(c) = CString::new(s) else { return 0.0 };
    FONTS.with(|f| {
        let font = f.borrow_mut().get(face, size, s, false);
        unsafe { ffi::MeasureTextEx(font, c.as_ptr(), size, 0.0).x }
    })
}

pub fn measure(s: &str, size: f32) -> f32 {
    measure_in(Face::Body, s, size)
}

/// Draws `s` with its top at `y`. Returns its width.
pub fn text_in(face: Face, s: &str, x: f32, y: f32, size: f32, color: Color, align: Align) -> f32 {
    let Ok(c) = CString::new(s) else { return 0.0 };
    FONTS.with(|f| {
        let font = f.borrow_mut().get(face, size, s, true);
        count(4 * s.chars().filter(|c| !c.is_whitespace()).count());
        unsafe {
            let w = ffi::MeasureTextEx(font, c.as_ptr(), size, 0.0).x;
            let x = match align {
                Align::Left => x,
                Align::Center => x - w / 2.0,
                Align::Right => x - w,
            };
            ffi::DrawTextEx(font, c.as_ptr(), v(x.round(), y.round()), size, 0.0, color);
            w
        }
    })
}

pub fn text(s: &str, x: f32, y: f32, size: f32, color: Color, align: Align) -> f32 {
    text_in(Face::Body, s, x, y, size, color, align)
}

/// Text over a hard drop shadow: two draws, for titles and stamps.
pub fn text_shadow(
    face: Face,
    s: &str,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
    shadow: Color,
    d: f32,
    align: Align,
) -> f32 {
    text_in(face, s, x + d, y + d, size, shadow, align);
    text_in(face, s, x, y, size, color, align)
}

/// Lines of `s` at most `w` wide, broken at spaces (English) or between characters (Chinese).
pub fn wrap(s: &str, w: f32, size: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        let cjk = para.chars().any(|c| c as u32 >= 0x2E80);
        let pieces: Vec<String> = if cjk {
            para.chars().map(String::from).collect()
        } else {
            para.split(' ').map(|p| format!("{p} ")).collect()
        };
        for p in pieces {
            let trial = format!("{cur}{p}");
            // Never start a line with closing punctuation.
            let closing = p.starts_with(|c: char| "，。、：；！？）」』".contains(c));
            if !cur.is_empty() && !closing && measure(trial.trim_end(), size) > w {
                lines.push(cur.trim_end().to_string());
                cur = p.trim_start().to_string();
            } else {
                cur = trial;
            }
        }
        lines.push(cur.trim_end().to_string());
    }
    lines
}

/// Text in a box `w` wide. Returns the height used.
pub fn text_wrapped(s: &str, x: f32, y: f32, w: f32, size: f32, line_h: f32, color: Color, align: Align) -> f32 {
    let lines = wrap(s, w, size);
    let ax = match align {
        Align::Left => x,
        Align::Center => x + w / 2.0,
        Align::Right => x + w,
    };
    for (i, l) in lines.iter().enumerate() {
        text(l, ax, y + i as f32 * line_h, size, color, align);
    }
    lines.len() as f32 * line_h
}

/// Rasterizes every character of `texts` at the sizes the game uses, before
/// the first frame, so no screen change waits on new glyphs (kb raylib-perf 04.6).
pub fn seed<'a>(face: Face, sizes: &[f32], texts: impl IntoIterator<Item = &'a str>) {
    let all: String = texts.into_iter().collect();
    FONTS.with(|f| {
        let mut f = f.borrow_mut();
        for &size in sizes {
            f.get(face, size, &all, true);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_atlas_centre_is_opaque_white() {
        let px = shape_atlas_pixels();
        let i = (32 * ATLAS_SZ + 32) * 4;
        assert_eq!(&px[i..i + 4], &[255, 255, 255, 255]);
        assert_eq!(px[3], 0, "the corner stays clear so filtering never bleeds");
    }
}
