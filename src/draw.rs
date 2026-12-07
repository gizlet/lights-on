//! Every screen, drawn on the 640×480 canvas through gfx: shapes are quads
//! from one ShapeAtlas and text comes from glyph atlases seeded at start-up,
//! so a busy night stays under the ~3,500 vertices a frame that
//! kb/gizlet/raylib-perf.html sets for 60 FPS on Mali-G31.
//!
//! The homes' windows are their eyes: lit, they blink and glance around; in
//! the dark they frown and complain.

use crate::app::{App, Screen, Why, WhyKind};
use crate::gfx::{self, fade, mix, rgb, Align, Face, H, W};
use crate::input::{Button, Controls};
use crate::nights::{App as Appliance, Home, Look, NIGHTS};
use crate::rules::{self, Outcome, State, Status, TICKS};
use crate::text;
use raylib_sys::Color;

const INK: Color = rgb(0x1C2531);
const MUTED: Color = rgb(0x5A6576);
const SKY_TOP: Color = rgb(0x121836);
const SKY_LOW: Color = rgb(0x2C3670);
const HUD: Color = rgb(0x0C1326);
const CARD: Color = rgb(0xF2F4F0);
const PAPER: Color = rgb(0xFBF3DF);
const AMBER: Color = rgb(0xF0A535);
const GOLD: Color = rgb(0xFFCD5E);
const RED: Color = rgb(0xD8412E);
const ORANGE: Color = rgb(0xE07020);
const GREEN: Color = rgb(0x2B8152);
const LCD: Color = rgb(0x9BF0B6);
const SCREEN: Color = rgb(0x1A2232);
const WHITE: Color = rgb(0xFFFFFF);
const SOFT: Color = rgb(0xB9C3DC);
const DARK_WIN: Color = rgb(0x1B2340);
const SHADOW: Color = rgb(0x070A18);
const MOON: Color = rgb(0xF4EFC8);

const HUD_H: f32 = 34.0;
const HINT_TOP: f32 = 446.0;

pub fn clear_color(app: &App) -> Color {
    match app.screen {
        Screen::Night => HUD,
        _ => SKY_TOP,
    }
}

/// Rasterizes the game's characters at the sizes it uses most, before the
/// first frame, so no screen change waits on new glyphs (kb raylib-perf 04.6).
pub fn seed() {
    const ASCII: &str =
        " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";
    let cjk: String = include_str!("text.rs").chars().filter(|c| !c.is_ascii()).collect();
    gfx::seed(Face::Body, &[11.0, 12.0, 12.5, 13.0, 14.0, 15.0, 17.0, 19.0], [ASCII, cjk.as_str()]);
    gfx::seed(Face::Fun, &[18.0, 20.0], [ASCII, cjk.as_str()]);
    gfx::seed(Face::Seg, &[14.0, 17.0, 19.0, 20.0], ["0123456789.:!"]);
}

pub fn draw(app: &App, c: &Controls) {
    match app.screen {
        Screen::Title => title(app, c),
        Screen::Nights => nights(app, c),
        Screen::Night => night(app, c),
        Screen::Result => result(app, c),
    }
}

// ---- Small pieces ----------------------------------------------------------

fn hash(a: u32, b: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ 0x2C1B_3C6D;
    x ^= x >> 15;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 12;
    x
}

fn unit(a: u32, b: u32) -> f32 {
    (hash(a, b) % 10_000) as f32 / 10_000.0
}

/// The button the player's mapping shows for A and B.
fn cap<'a>(c: &Controls, k: &'a str) -> &'a str {
    match k {
        "A" => c.label(Button::A),
        "B" => c.label(Button::B),
        other => other,
    }
}

/// A key cap. Returns its width.
fn key(label: &str, x: f32, y: f32) -> f32 {
    let w = gfx::measure(label, 11.0).max(8.0) + 10.0;
    gfx::rrect(x, y, w, 18.0, 5.0, rgb(0x34405F));
    gfx::text(label, x + w / 2.0, y + 2.0, 11.0, WHITE, Align::Center);
    w
}

/// The bar at the bottom of the screen: keys and what they do, and one on the right.
fn hint_strip(c: &Controls, items: &[(&str, &str)], right: Option<(&str, &str)>) {
    gfx::rect(0.0, HINT_TOP, W, H - HINT_TOP, HUD);
    let y = HINT_TOP + 8.0;
    let mut x = 12.0;
    for &(k, label) in items {
        x += key(cap(c, k), x, y) + 5.0;
        x += gfx::text(label, x, y + 1.0, 12.0, SOFT, Align::Left) + 14.0;
    }
    if let Some((k, label)) = right {
        let lw = gfx::measure(label, 12.0);
        let kx = W - 12.0 - lw - 5.0 - (gfx::measure(k, 11.0).max(8.0) + 10.0);
        let kw = key(k, kx, y);
        gfx::text(label, kx + kw + 5.0, y + 1.0, 12.0, SOFT, Align::Left);
    }
}

fn pill(label: &str, cx: f32, y: f32, w: f32, selected: bool, t: f32) {
    let (h, x) = (40.0, cx - w / 2.0);
    if selected {
        gfx::rrect(x + 2.0, y + 4.0, w, h, 20.0, fade(SHADOW, 0.5));
        gfx::rrect(x, y, w, h, 20.0, AMBER);
        gfx::text(label, cx, y + 10.0, 17.0, INK, Align::Center);
        let bob = (t * 6.0).sin() * 3.0;
        gfx::tri((x - 18.0 + bob, y + 12.0), (x - 18.0 + bob, y + 28.0), (x - 6.0 + bob, y + 20.0), AMBER);
    } else {
        gfx::rrect(x, y, w, h, 20.0, fade(WHITE, 0.12));
        gfx::text(label, cx, y + 10.0, 17.0, WHITE, Align::Center);
    }
}

fn bubble(cx: f32, bottom: f32, s: &str, size: f32, bg: Color, fg: Color, lo: f32, hi: f32) {
    let w = gfx::measure(s, size) + 14.0;
    let h = size + 10.0;
    let x = (cx - w / 2.0).min(hi - w).max(lo);
    let y = bottom - h - 6.0;
    gfx::rrect(x, y, w, h, 8.0, bg);
    let tip = cx.clamp(x + 9.0, x + w - 9.0);
    gfx::tri((tip - 5.0, y + h - 1.0), (tip + 5.0, y + h - 1.0), (tip, bottom), bg);
    gfx::text(s, x + w / 2.0, y + 4.0, size, fg, Align::Center);
}

fn heart(x: f32, y: f32, r: f32, c: Color) {
    gfx::circle(x - r * 0.48, y - r * 0.25, r * 0.56, c);
    gfx::circle(x + r * 0.48, y - r * 0.25, r * 0.56, c);
    gfx::tri((x - r, y - 0.05 * r), (x + r, y - 0.05 * r), (x, y + r * 0.95), c);
}

fn split_title(s: &str) -> (&str, &str) {
    s.split_once('　').or_else(|| s.split_once(" · ")).unwrap_or((s, ""))
}

/// The sky with stars and a crescent moon.
fn sky(t: f32, top: f32, bottom: f32, moon: bool) {
    gfx::grad_v(0.0, top, W, bottom - top, SKY_TOP, SKY_LOW);
    let stars = if bottom - top < 300.0 { 12 } else { 22 };
    for i in 0..stars {
        let (x, y) = (unit(i, 1) * W, top + unit(i, 2) * (bottom - top) * 0.6);
        let twinkle = 0.35 + 0.65 * ((t * (0.8 + unit(i, 3) * 2.0) + i as f32).sin() * 0.5 + 0.5);
        gfx::circle(x, y, 0.9 + unit(i, 4), fade(WHITE, twinkle * 0.8));
    }
    if !moon {
        return;
    }
    let (mx, my) = (606.0, top + 22.0);
    gfx::glow(mx, my, 34.0, fade(MOON, 0.22));
    gfx::circle(mx, my, 11.0, MOON);
    gfx::circle(mx - 5.0, my - 3.0, 10.0, mix(SKY_TOP, SKY_LOW, (my - top) / (bottom - top)));
}

// ---- Homes -----------------------------------------------------------------

fn house_size(look: Look, s: f32) -> (f32, f32) {
    match look {
        Look::House => (26.0 * s, 28.0 * s),
        Look::Shop => (34.0 * s, 26.0 * s),
        Look::Flat => (24.0 * s, 30.0 * s),
    }
}

/// A home standing on `base`: lit and looking around, or dark with angry brows.
fn house(x: f32, base: f32, look: Look, s: f32, lit: bool, angry: bool, t: f32, seed: u32) {
    let (w, h) = house_size(look, s);
    let x = x + if angry { (t * 40.0 + seed as f32 * 1.7).sin() * 1.1 * s } else { 0.0 };
    let door = rgb(0x1A2036);
    let roof = rgb(0x4A5684);
    let (eyes, size) = match look {
        Look::House => {
            let body = 17.0 * s;
            gfx::rect(x + 2.0 * s, base - body, w - 4.0 * s, body, rgb(0x2E3A5E));
            gfx::tri((x - s, base - body + 0.5), (x + w / 2.0, base - h), (x + w + s, base - body + 0.5), roof);
            gfx::rect(x + w / 2.0 - 3.0 * s, base - 7.0 * s, 6.0 * s, 7.0 * s, door);
            let ey = base - body + 5.5 * s;
            ([(x + 7.5 * s, ey), (x + w - 7.5 * s, ey)], 6.0 * s)
        }
        Look::Shop => {
            let body = h - 6.0 * s;
            gfx::rect(x, base - body, w, body, rgb(0x3B3358));
            let stripe = w / 5.0;
            for i in 0..5 {
                let c = if i % 2 == 0 { rgb(0xE0533D) } else { rgb(0xF6EDE0) };
                gfx::rect(x + i as f32 * stripe, base - h, stripe + 0.4, 7.0 * s, c);
            }
            gfx::rect(x + w - 10.0 * s, base - 10.0 * s, 7.0 * s, 10.0 * s, door);
            let ey = base - body + 7.0 * s;
            ([(x + 7.0 * s, ey), (x + 16.0 * s, ey)], 6.5 * s)
        }
        Look::Flat => {
            gfx::rect(x, base - h, w, h, rgb(0x34446A));
            gfx::rect(x - s, base - h, w + 2.0 * s, 3.0 * s, roof);
            let low = if lit { fade(GOLD, 0.65) } else { DARK_WIN };
            gfx::rect(x + 5.0 * s, base - 12.0 * s, 5.0 * s, 5.0 * s, low);
            gfx::rect(x + w - 10.0 * s, base - 12.0 * s, 5.0 * s, 5.0 * s, low);
            let ey = base - h + 9.0 * s;
            ([(x + 7.5 * s, ey), (x + w - 7.5 * s, ey)], 5.5 * s)
        }
    };
    let mid = (eyes[0].0 + eyes[1].0) / 2.0;
    if lit {
        gfx::glow(mid, eyes[0].1, w * 0.8, fade(GOLD, 0.26));
    }
    let blink = (t * 0.45 + seed as f32 * 0.37).fract() > 0.965;
    let glance = (t * 0.7 + seed as f32).sin() * 0.9 * s;
    for (ex, ey) in eyes {
        let half = size / 2.0;
        if lit {
            if blink {
                gfx::rect(ex - half, ey - 0.6 * s, size, 1.4 * s, GOLD);
            } else {
                gfx::rect(ex - half, ey - half, size, size, GOLD);
                gfx::rect(ex - 0.9 * s + glance, ey - 0.4 * s, 1.9 * s, 2.3 * s, rgb(0x5A3A12));
            }
        } else {
            gfx::rect(ex - half, ey - half, size, size, DARK_WIN);
            if angry {
                let inward = if ex < mid { 1.0 } else { -1.0 };
                let (x0, x1) = (ex - half * inward, ex + half * inward);
                gfx::line(x0, ey - half - 1.6 * s, x1, ey - half + 0.6 * s, 1.5 * s, rgb(0xFFD8CC));
                gfx::rect(ex - 0.8 * s, ey - 0.2 * s, 1.6 * s, 1.6 * s, rgb(0xFF6A55));
            }
        }
    }
}

/// A row of homes along the bottom of a screen.
fn skyline(t: f32, base: f32, lit: bool) {
    let looks = [
        Look::House,
        Look::Shop,
        Look::Flat,
        Look::House,
        Look::House,
        Look::Shop,
        Look::Flat,
        Look::House,
        Look::Shop,
        Look::House,
    ];
    let s = 1.7;
    let mut x = 6.0;
    gfx::rect(0.0, base, W, 3.0, rgb(0x3A4670));
    for (i, &look) in looks.iter().enumerate() {
        let (w, _) = house_size(look, s);
        let flicker = lit && hash(i as u32, (t * 0.8) as u32) % 11 == 0;
        house(x, base, look, s, lit && !flicker, !lit || flicker, t, i as u32 * 5);
        x += w + 14.0;
    }
}

/// Homes from `x0` to `x1` on `base`, every `angry`th one dark and cross.
fn homes_row(t: f32, x0: f32, x1: f32, base: f32, s: f32, angry: usize) {
    let looks = [Look::House, Look::Shop, Look::Flat, Look::House, Look::Shop];
    gfx::rect(x0, base, x1 - x0, 3.0, rgb(0x3A4670));
    let (mut x, mut i) = (x0 + 8.0, 0usize);
    while x < x1 {
        let look = looks[i % looks.len()];
        let (w, _) = house_size(look, s);
        let dark = angry > 0 && i % angry == angry - 1;
        house(x, base, look, s, !dark, dark, t, i as u32 * 5);
        x += w + 12.0 * s;
        i += 1;
    }
}

/// Store art, drawn to every edge of the window: `icon` (square) or `cover` (16:9).
pub fn poster(kind: &str, t: f32) {
    let (l, top, r, b) = gfx::edges();
    gfx::grad_v(l, top, r - l, b - top, SKY_TOP, SKY_LOW);
    for i in 0..30u32 {
        let (x, y) = (l + unit(i, 1) * (r - l), top + unit(i, 2) * (b - top) * 0.55);
        gfx::circle(x, y, 1.0 + unit(i, 4) * 1.2, fade(WHITE, 0.4 + unit(i, 3) * 0.5));
    }
    if kind == "icon" {
        gfx::transformed(320.0, 222.0, 0.0, 3.2, 3.2, || bulb(0.0, 0.0, 0.0));
        return;
    }
    homes_row(t, l, r, b - 26.0, 2.2, 4);
    gfx::transformed(r - 150.0, 196.0, 0.0, 1.55, 1.55, || bulb(0.0, 0.0, 0.0));
    gfx::text_shadow(Face::Fun, "别停电", l + 56.0, 70.0, 132.0, GOLD, SHADOW, 7.0, Align::Left);
    gfx::text_shadow(Face::Fun, "Keep the Lights On", l + 64.0, 222.0, 34.0, rgb(0xFFE7A8), SHADOW, 3.0, Align::Left);
}

// ---- Title ------------------------------------------------------------------

fn bulb(x: f32, y: f32, t: f32) {
    let y = y + (t * 2.0).sin() * 4.0;
    gfx::glow(x, y, 96.0, fade(GOLD, 0.28));
    gfx::rrect(x - 22.0, y + 40.0, 44.0, 14.0, 4.0, rgb(0xC3CAD4));
    gfx::rect(x - 20.0, y + 56.0, 40.0, 5.0, rgb(0x8C95A3));
    gfx::rect(x - 17.0, y + 63.0, 34.0, 5.0, rgb(0x8C95A3));
    gfx::tri((x - 9.0, y + 69.0), (x + 9.0, y + 69.0), (x, y + 78.0), rgb(0x5D6573));
    gfx::circle(x, y, 50.0, GOLD);
    gfx::circle(x - 17.0, y - 20.0, 11.0, fade(WHITE, 0.55));
    let blink = (t % 4.0) > 3.85;
    for dx in [-16.0, 16.0] {
        if blink {
            gfx::rect(x + dx - 6.0, y - 4.0, 12.0, 2.5, INK);
        } else {
            gfx::circle(x + dx, y - 4.0, 6.0, INK);
            gfx::circle(x + dx + 2.0, y - 6.5, 2.0, WHITE);
        }
        gfx::circle(x + dx * 1.75, y + 10.0, 6.5, fade(rgb(0xFF8A65), 0.55));
    }
    gfx::circle(x, y + 12.0, 10.0, INK);
    gfx::rect(x - 11.0, y + 1.0, 22.0, 11.0, GOLD);
    gfx::circle(x, y + 17.0, 4.0, rgb(0xE5604C));
    let phase = (t / 3.0).fract();
    if phase < 0.45 {
        let dy = phase * 50.0;
        gfx::circle(x + 44.0, y - 24.0 + dy, 5.0, rgb(0x8FD3FF));
        gfx::tri((x + 39.5, y - 23.0 + dy), (x + 48.5, y - 23.0 + dy), (x + 44.0, y - 33.0 + dy), rgb(0x8FD3FF));
    }
}

fn title(app: &App, c: &Controls) {
    let t = app.time;
    sky(t, 0.0, HINT_TOP, true);
    skyline(t, HINT_TOP - 4.0, true);
    bulb(486.0, 196.0, t);
    bubble(486.0, 136.0, text::bulb_says(), 14.0, WHITE, INK, 4.0, W - 4.0);
    // Every few seconds the sign flickers, as old signs do.
    let flick = hash(7, (t * 7.0) as u32) % 29 == 0;
    let sign = if flick { fade(GOLD, 0.35) } else { GOLD };
    let mut y = 52.0;
    if text::english() {
        for part in ["Keep the", "Lights On"] {
            gfx::text_shadow(Face::Fun, part, 44.0, y, 56.0, sign, SHADOW, 5.0, Align::Left);
            y += 60.0;
        }
    } else {
        gfx::text_shadow(Face::Fun, "别停电", 40.0, y, 104.0, sign, SHADOW, 6.0, Align::Left);
        y += 116.0;
        gfx::text("Keep the Lights On", 48.0, y - 6.0, 13.0, fade(SOFT, 0.8), Align::Left);
        y += 8.0;
    }
    gfx::text(text::subtitle(), 46.0, y + 4.0, 17.0, rgb(0xC9D3EA), Align::Left);
    let entries = [text::start_shift(), text::language()];
    for (i, label) in entries.iter().enumerate() {
        pill(label, 160.0, 246.0 + i as f32 * 52.0, 220.0, app.menu == i, t);
    }
    let stars: u32 = app.save.stars.iter().map(|&s| s as u32).sum();
    gfx::star_shape(58.0, 366.0, 11.0, GOLD);
    gfx::text(&format!("{stars} / {}", NIGHTS as u32 * 3), 76.0, 357.0, 16.0, WHITE, Align::Left);
    hint_strip(c, &[("↑↓", text::choose()), ("A", text::confirm())], Some(("SELECT", text::lang_switch())));
}

// ---- Choosing a night --------------------------------------------------------

fn padlock(x: f32, y: f32, c: Color) {
    gfx::rrect_lines(x - 11.0, y - 22.0, 22.0, 30.0, 11.0, 4.0, c);
    gfx::rrect(x - 17.0, y - 6.0, 34.0, 26.0, 5.0, c);
    gfx::circle(x, y + 5.0, 3.5, SHADOW);
}

fn nights(app: &App, c: &Controls) {
    let t = app.time;
    sky(t, 0.0, HINT_TOP, true);
    gfx::text_shadow(Face::Fun, text::choose_night(), W / 2.0, 22.0, 32.0, GOLD, SHADOW, 3.0, Align::Center);
    let bands = [rgb(0x2B3366), rgb(0x3D5AA8), rgb(0xC0392B)];
    for i in 0..NIGHTS as usize {
        let n = i as u8 + 1;
        let selected = app.night_sel == n;
        let x = 30.0 + i as f32 * 205.0;
        let y = 86.0 - if selected { 8.0 + (t * 3.0).sin() * 2.0 } else { 0.0 };
        let (cw, ch) = (180.0, 250.0);
        let open = app.save.unlocked(n);
        gfx::rrect(x + 3.0, y + 6.0, cw, ch, 14.0, fade(SHADOW, 0.45));
        gfx::rrect(x, y, cw, ch, 14.0, CARD);
        gfx::rrect(x, y, cw, 78.0, 14.0, bands[i]);
        gfx::rect(x, y + 64.0, cw, 14.0, bands[i]);
        gfx::text_in(Face::Fun, &n.to_string(), x + 16.0, y + 8.0, 54.0, WHITE, Align::Left);
        house(x + 118.0, y + 70.0, [Look::House, Look::Shop, Look::Flat][i], 1.5, open, !open, t, i as u32);
        let (first, second) = split_title(text::night_title(n));
        gfx::text(first, x + 14.0, y + 88.0, 13.0, MUTED, Align::Left);
        for (k, l) in gfx::wrap(second, cw - 28.0, 21.0).iter().take(2).enumerate() {
            gfx::text_in(Face::Fun, l, x + 14.0, y + 108.0 + k as f32 * 27.0, 21.0, INK, Align::Left);
        }
        let stars = app.save.stars[i];
        for k in 0..3u8 {
            let color = if k < stars { GOLD } else { rgb(0xC9CEC8) };
            gfx::star_shape(x + 50.0 + k as f32 * 40.0, y + 220.0, 15.0, color);
        }
        if !open {
            gfx::rrect(x, y, cw, ch, 14.0, fade(rgb(0x2A3045), 0.78));
            padlock(x + cw / 2.0, y + 118.0, rgb(0xC9CEC8));
            gfx::text(text::locked_night(), x + cw / 2.0, y + 150.0, 13.0, WHITE, Align::Center);
        }
        if selected {
            gfx::rrect_lines(x - 3.0, y - 3.0, cw + 6.0, ch + 6.0, 16.0, 4.0, AMBER);
        }
    }
    if app.save.unlocked(app.night_sel) {
        gfx::text_wrapped(text::night_tip(app.night_sel), 40.0, 362.0, 560.0, 14.0, 21.0, rgb(0xD5DCEC), Align::Left);
    }
    if let Some(toast) = &app.toast {
        toast_pill(&toast.text, toast.t, toast.warn, W / 2.0, 412.0);
    }
    hint_strip(
        c,
        &[("←→", text::choose()), ("A", text::confirm()), ("B", text::back())],
        Some(("SELECT", text::lang_switch())),
    );
}

// ---- A night ----------------------------------------------------------------
//
// The street is the stage: one row per line, each with its pole, a big dial for the current it
// draws, and its homes. The newcomer waits on the right as one order note, and hovers over the
// chosen street as the house it would become, saying whether that street holds.

/// The streets' right edge; the newcomer's note fills the rest.
const STREET_R: f32 = 448.0;
const DIAL_X: f32 = 58.0;
const HOUSES_X: f32 = 122.0;
const TEAL: Color = rgb(0x3FB37F);
const ROAD: Color = rgb(0x1C2242);
const DIAL_FROM: f32 = 150.0;
const DIAL_SWEEP: f32 = 240.0;

struct Row {
    y0: f32,
    h: f32,
    base: f32,
    wire: f32,
    /// The dial's centre height and radius.
    gy: f32,
    r: f32,
}

fn rows(n: usize) -> Vec<Row> {
    let h = (H - HUD_H) / n as f32;
    let r = if n <= 2 { 40.0 } else { 32.0 };
    (0..n)
        .map(|l| {
            let y0 = HUD_H + l as f32 * h;
            Row { y0, h, base: y0 + h - 10.0, wire: y0 + 26.0, gy: y0 + 36.0 + r, r }
        })
        .collect()
}

/// The houses' scale: as large as the busiest street allows, keeping a place free on every street
/// for the newcomer, so it does not jump as the choice moves.
fn house_scale(s: &State, rows: &[Row]) -> f32 {
    let room = STREET_R - HOUSES_X - 6.0;
    let tall = rows[0].h - 58.0;
    let mut scale = (tall / 30.0).min(2.4);
    for l in 0..s.lines.len() {
        let width: f32 = s.homes_on(l).map(|(_, p)| house_size(p.home.look, 1.0).0 + 10.0).sum::<f32>() + 38.0;
        scale = scale.min(room / width);
    }
    scale.max(0.9)
}

/// Where each home on each line stands: (x, width).
fn spots(s: &State, scale: f32) -> Vec<Vec<(f32, f32)>> {
    (0..s.lines.len())
        .map(|l| {
            let mut x = HOUSES_X;
            s.homes_on(l)
                .map(|(_, p)| {
                    let (w, _) = house_size(p.home.look, scale);
                    let at = (x, w);
                    x += w + 10.0 * scale;
                    at
                })
                .collect()
        })
        .collect()
}

fn next_spot(spots: &[(f32, f32)], scale: f32) -> f32 {
    spots.last().map_or(HOUSES_X, |&(x, w)| x + w + 10.0 * scale)
}

fn night(app: &App, c: &Controls) {
    let Some(s) = &app.state else { return };
    let rows = rows(s.lines.len());
    let scale = house_scale(s, &rows);
    let spots = spots(s, scale);
    street(app, s, &rows, scale, &spots);
    ticket(app, s, c);
    hud(s);
    if let Some(w) = app.why.first() {
        why_card(app, c, s, w);
    } else if app.tip {
        tip_card(c, s);
    }
    if let Some(sel) = app.paused {
        pause_card(c, sel);
    }
}

fn hud(s: &State) {
    gfx::rect(0.0, 0.0, W, HUD_H, HUD);
    gfx::text_in(Face::Fun, text::night_short(s.night.number), 12.0, 6.0, 20.0, GOLD, Align::Left);
    // The night as a track from 18:00 to midnight, the moon at the half hour about to be played.
    let (x0, x1, y) = (116.0, 392.0, HUD_H / 2.0);
    gfx::rrect(x0, y - 3.0, x1 - x0, 6.0, 3.0, rgb(0x26305A));
    let p = s.tick as f32 / TICKS as f32;
    if p > 0.0 {
        gfx::rrect(x0, y - 3.0, (x1 - x0) * p, 6.0, 3.0, AMBER);
    }
    for k in 0..=6 {
        gfx::circle(x0 + (x1 - x0) * k as f32 / 6.0, y, 2.5, if (k as f32) / 6.0 <= p { AMBER } else { rgb(0x3A4670) });
    }
    let mx = x0 + (x1 - x0) * p;
    gfx::glow(mx, y, 18.0, fade(MOON, 0.35));
    gfx::circle(mx, y, 8.0, MOON);
    gfx::circle(mx - 3.5, y - 2.5, 7.0, HUD);
    heart(424.0, 18.0, 8.5, RED);
    gfx::text(&s.goodwill.max(0).to_string(), 438.0, 7.0, 17.0, WHITE, Align::Left);
    gfx::text_in(Face::Seg, "88:88", W - 12.0, 7.0, 19.0, fade(GOLD, 0.1), Align::Right);
    gfx::text_in(Face::Seg, &rules::clock(s.tick), W - 12.0, 7.0, 19.0, GOLD, Align::Right);
}

/// What the chosen street says about the newcomer: when it would trip or cook, or that it holds.
fn verdict(s: &State, l: usize, home: &Home) -> (String, Color) {
    if !s.open(l, s.tick) {
        return (text::opens_label(&rules::clock(s.night.streets[l].opens)), MUTED);
    }
    let (peak, at) = s.peak(l, Some(home));
    let amps = rules::amps(peak);
    if peak > s.lines[l].breaker {
        (text::verdict_trip(&rules::clock(at), &amps), RED)
    } else if peak > s.iz(l) {
        (text::verdict_hot(&rules::clock(at), &amps), ORANGE)
    } else {
        (text::verdict_ok(&amps), GREEN)
    }
}

fn street(app: &App, s: &State, rows: &[Row], scale: f32, spots: &[Vec<(f32, f32)>]) {
    let t = app.time;
    sky(t, HUD_H, H, false);
    gfx::rect(STREET_R, HUD_H, W - STREET_R, H - HUD_H, fade(SHADOW, 0.45));
    let tick = s.tick.min(TICKS - 1);
    let last = app.last_tick();
    let waiting = s.waiting().map(|a| &a.home);
    let mut bubbles: Vec<(f32, f32, &str)> = Vec::new();
    for (l, r) in rows.iter().enumerate() {
        let street = &s.night.streets[l];
        let open = s.open(l, tick);
        let dark = app.row_dark(l);
        let status = last.map(|t| s.lines[l].status[t as usize]).unwrap_or_default();
        let smoking = status == Status::Smoke;
        let selected = app.sel == l;
        if selected {
            gfx::rect(0.0, r.y0, STREET_R, r.h, fade(WHITE, 0.06));
        }
        gfx::rect(0.0, r.base, STREET_R, r.y0 + r.h - r.base, ROAD);
        gfx::rect(0.0, r.base, STREET_R, 2.0, rgb(0x4A5684));
        // The pole with the street's sign, its crossarm and the wire along the houses.
        let pole = rgb(0x6E5440);
        gfx::rect(DIAL_X - 3.0, r.y0 + 14.0, 6.0, r.base - r.y0 - 14.0, pole);
        gfx::rect(DIAL_X - 16.0, r.wire - 4.0, 32.0, 4.0, pole);
        let (wire, thick) = match status {
            Status::Hot => (mix(ORANGE, RED, (t * 8.0).sin() * 0.5 + 0.5), 3.0),
            Status::Smoke => (RED, 3.0),
            _ if !open => (fade(SOFT, 0.25), 1.5),
            _ if dark => (rgb(0x3A4466), 2.0),
            _ => (rgb(0x8C98BE), 2.0),
        };
        let end = spots[l].last().map_or(HOUSES_X + 10.0, |&(x, w)| x + w / 2.0);
        gfx::line(DIAL_X + 16.0, r.wire, end, r.wire, thick, wire);
        let name = text::line_name(street.name);
        let sw = gfx::measure(name, 12.0) + 14.0;
        let sx = (DIAL_X - sw / 2.0).max(6.0);
        gfx::rrect(sx, r.y0 + 3.0, sw, 18.0, 4.0, if selected { AMBER } else { rgb(0x2E7D5B) });
        gfx::text(name, sx + sw / 2.0, r.y0 + 4.5, 12.0, if selected { INK } else { WHITE }, Align::Center);
        for sp in s.night.surprises.iter().filter(|sp| sp.line == l && sp.tick >= s.tick && sp.tick <= s.tick + 1) {
            let label = text::heater_at(&rules::clock(sp.tick));
            let lw = gfx::measure(&label, 11.0) + 12.0;
            let x = (sx + sw + 8.0).max(HOUSES_X);
            gfx::rrect(x, r.y0 + 4.0, lw, 17.0, 4.0, RED);
            gfx::text(&label, x + lw / 2.0, r.y0 + 6.0, 11.0, WHITE, Align::Center);
        }
        let preview = match waiting {
            Some(home) if selected && s.open(l, s.tick) => Some(s.peak(l, Some(home)).0),
            _ => None,
        };
        dial(app, s, l, r, preview);
        for (k, ((i, p), &(x, w))) in s.homes_on(l).zip(spots[l].iter()).enumerate() {
            let cx = x + w / 2.0;
            let (_, hh) = house_size(p.home.look, scale);
            gfx::line(cx, r.wire, cx, r.base - hh + 1.0, 1.2, wire);
            let lit = open && !dark && !smoking;
            house(x, r.base, p.home.look, scale, lit, dark || smoking, t, i as u32 * 7 + l as u32);
            if (dark || smoking) && k % 2 == 0 {
                bubbles.push((cx, r.base - hh - 2.0, text::complaint(i + tick as usize)));
            }
        }
        if !open {
            let label = text::opens_label(&rules::clock(street.opens));
            gfx::text(&label, HOUSES_X, r.base - 26.0, 15.0, fade(GOLD, 0.85), Align::Left);
        }
        if matches!(status, Status::Hot | Status::Smoke) {
            let puffs = if smoking { 7 } else { 3 };
            for k in 0..puffs {
                let phase = (t * 0.7 + k as f32 / puffs as f32).fract();
                let px = HOUSES_X + k as f32 * 44.0 + (t * 2.0 + k as f32).sin() * 4.0;
                let size = 4.0 + phase * 11.0;
                gfx::circle(px, r.wire - phase * 22.0, size, fade(rgb(0x9AA0AE), (1.0 - phase) * 0.7));
            }
        }
        // The newcomer, hovering over the chosen street as the house it would be.
        if let (true, Some(home)) = (selected, waiting) {
            let x = next_spot(&spots[l], scale);
            let (w, hh) = house_size(home.look, scale);
            let cx = x + w / 2.0;
            let bob = (t * 4.0).sin() * 3.0 - 7.0;
            let mut y = r.wire + 3.0;
            while y < r.base - hh + bob - 3.0 {
                gfx::rect(cx - 1.0, y, 2.0, 5.0, AMBER);
                y += 9.0;
            }
            gfx::rrect(x - 2.0, r.base - 2.0, w + 4.0, 5.0, 2.5, fade(SHADOW, 0.6));
            house(x, r.base + bob, home.look, scale, open, false, t, 99);
            let (label, bg) = verdict(s, l, home);
            bubble(cx, r.base - hh + bob - 3.0, &label, 13.0, bg, WHITE, HOUSES_X - 40.0, STREET_R - 4.0);
        }
    }
    // Complaints from the dark, popping in.
    let pop = gfx::ease_back((app.since_run * 4.0).min(1.0));
    for (cx, bottom, said) in bubbles.into_iter().take(3) {
        gfx::transformed(cx, bottom, 0.0, pop, pop, || {
            bubble(0.0, 0.0, said, 11.0, WHITE, INK, 4.0 - cx, STREET_R - 4.0 - cx)
        });
    }
    for f in &app.floaters {
        let r = &rows[f.line];
        let x = f.slot.and_then(|k| spots[f.line].get(k)).map_or(DIAL_X, |&(x, w)| x + w / 2.0);
        let y = r.base - 30.0 * scale - f.t * 22.0;
        let a = (1.6 - f.t).clamp(0.0, 1.0);
        let c = if f.good { GOLD } else { RED };
        gfx::text_shadow(Face::Body, &f.text, x, y, 15.0, fade(c, a), fade(SHADOW, a * 0.8), 1.5, Align::Center);
    }
    for b in &app.bursts {
        let r = &rows[b.line];
        let smoked = last.is_some_and(|t| s.lines[b.line].status[t as usize] == Status::Smoke);
        let word = if smoked { text::burst(false, true) } else { text::snap() };
        let p = gfx::ease_back((b.t * 4.0).min(1.0));
        let a = ((1.0 - b.t) * 1.5).clamp(0.0, 1.0);
        gfx::transformed(DIAL_X, r.gy, (b.t * 40.0).sin() * 8.0, p, p, || {
            gfx::star_shape(0.0, 0.0, 34.0, fade(GOLD, a));
            gfx::text_in(Face::Fun, word, 0.0, -11.0, 19.0, fade(RED, a), Align::Center);
        });
    }
    if let Some(toast) = &app.toast {
        toast_pill(&toast.text, toast.t, toast.warn, STREET_R / 2.0, HUD_H + 8.0);
    }
}

/// Amps for the seven-segment readout, padded with its blank digit.
fn seg(ma: u32) -> String {
    format!("{:!>4}", rules::amps(ma.min(99_949)))
}

/// A line's dial: green up to what it can safely carry, orange where only the wire would suffer,
/// red past the breaker. The needle is the current now; a ghost needle shows tonight's peak with
/// the newcomer on it. Past the end of the scale the needle rattles against its stop.
fn dial(app: &App, s: &State, l: usize, r: &Row, peak: Option<u32>) {
    let (cx, cy, rad) = (DIAL_X, r.gy, r.r);
    let line = &s.lines[l];
    let iz = s.iz(l);
    let top = (line.breaker.max(iz) as f32 * 1.45 / 5000.0).ceil() * 5000.0;
    let ang = |ma: f32| DIAL_FROM + DIAL_SWEEP * (ma / top).clamp(0.0, 1.0);
    let dark = app.row_dark(l);
    // Dark because the breaker tripped, or because the wire smoked while the breaker held.
    let smoking = app.last_tick().is_some_and(|t| line.status[t as usize] == Status::Smoke);
    let tripped = dark && !smoking;
    let open = s.open(l, s.tick.min(TICKS - 1));
    if app.sel == l {
        gfx::circle(cx, cy, rad + 9.0, AMBER);
    }
    gfx::circle(cx, cy, rad + 6.0, rgb(0xE9ECE6));
    let flash = dark && (app.time * 6.0).sin() > 0.0;
    gfx::circle(cx, cy, rad + 2.0, if flash { rgb(0x5A1E22) } else { SCREEN });
    let (b0, b1) = (rad - 7.0, rad - 1.0);
    let safe = line.breaker.min(iz) as f32;
    let dim = |c: Color| if open { c } else { fade(c, 0.35) };
    gfx::arc(cx, cy, b0, b1, ang(0.0), ang(safe), dim(TEAL));
    if line.breaker > iz {
        gfx::arc(cx, cy, b0, b1, ang(iz as f32), ang(line.breaker as f32), dim(ORANGE));
    }
    gfx::arc(cx, cy, b0, b1, ang(line.breaker as f32), ang(top), dim(RED));
    let tick = ang(line.breaker as f32).to_radians();
    gfx::line(
        cx + tick.cos() * (rad - 10.0),
        cy + tick.sin() * (rad - 10.0),
        cx + tick.cos() * (rad + 1.0),
        cy + tick.sin() * (rad + 1.0),
        2.0,
        WHITE,
    );
    let needle = |ma: f32, wobble: f32, len: f32, thick: f32, c: Color| {
        let a = ang(ma).to_radians() + wobble;
        gfx::line(cx, cy, cx + a.cos() * len, cy + a.sin() * len, thick, c);
    };
    if let Some(p) = peak {
        let c = if p > line.breaker {
            RED
        } else if p > iz {
            ORANGE
        } else {
            GOLD
        };
        needle(p as f32, 0.0, rad - 4.0, 4.0, fade(c, 0.75));
    }
    let ma = if dark || !open { 0.0 } else { app.meters.get(l).copied().unwrap_or(0.0).max(0.0) };
    let wobble = if ma > top { (app.time * 45.0).sin() * 0.05 } else { 0.0 };
    needle(ma, wobble, rad - 6.0, 2.5, WHITE);
    gfx::circle(cx, cy, 5.0, WHITE);
    gfx::circle(cx, cy, 2.0, INK);
    let size = if rad > 36.0 { 17.0 } else { 14.0 };
    if dark {
        let word = if smoking { text::smoke_short() } else { text::tripped_short() };
        gfx::text(word, cx, cy + 8.0, size, rgb(0xFF8F7F), Align::Center);
    } else {
        let shown = ma.round() as u32;
        let color = if shown > line.breaker {
            rgb(0xFF8F7F)
        } else if shown > iz {
            rgb(0xFFB86B)
        } else {
            LCD
        };
        gfx::text_in(Face::Seg, "88.8", cx, cy + 9.0, size, fade(LCD, 0.07), Align::Center);
        gfx::text_in(Face::Seg, &seg(shown), cx, cy + 9.0, size, color, Align::Center);
    }
    // The breaker under the dial, and on the third night the wire's limit beside it.
    let label = format!("{}A", rules::rating(line.breaker));
    let wire = (s.night.breakers || line.breaker > iz).then(|| text::wire_short(&rules::amps(iz)));
    let lw = gfx::measure(&label, 13.0);
    let ww = wire.as_ref().map_or(0.0, |w| gfx::measure(w, 11.0) + 8.0);
    let total = 14.0 + lw + ww;
    let x = (cx - total / 2.0).max(4.0);
    let y = cy + rad + 9.0;
    gfx::rrect(x, y + 1.0, 10.0, 14.0, 2.0, WHITE);
    gfx::rect(x + 2.5, if tripped { y + 8.0 } else { y + 3.0 }, 5.0, 5.0, if tripped { RED } else { INK });
    gfx::text(&label, x + 14.0, y, 13.0, WHITE, Align::Left);
    if let Some(w) = wire {
        gfx::text(&w, x + 14.0 + lw + 8.0, y + 2.0, 11.0, rgb(0xFFB86B), Align::Left);
    }
}

fn toast_pill(label: &str, t: f32, warn: bool, cx: f32, y: f32) {
    let a = (t * 6.0).min((2.6 - t) * 3.0).clamp(0.0, 1.0);
    let w = gfx::measure(label, 13.0) + 28.0;
    gfx::rrect(cx - w / 2.0, y, w, 24.0, 12.0, fade(if warn { RED } else { INK }, 0.92 * a));
    gfx::text(label, cx, y + 4.5, 13.0, fade(WHITE, a), Align::Center);
}

/// A sheet of paper taped to the doorstep.
fn paper(x: f32, y: f32, w: f32, h: f32) {
    gfx::rrect(x + 3.0, y + 5.0, w, h, 10.0, fade(SHADOW, 0.55));
    gfx::rrect(x, y, w, h, 10.0, PAPER);
    gfx::rect(x + w / 2.0 - 24.0, y - 6.0, 48.0, 14.0, fade(WHITE, 0.55));
}

/// The size at which `s` fits in `w`, at most `size`.
fn fit(face: Face, s: &str, size: f32, w: f32) -> f32 {
    let m = gfx::measure_in(face, s, size);
    if m > w {
        (size * w / m).floor()
    } else {
        size
    }
}

fn when(from: u8, to: u8, now: u8) -> String {
    if to >= TICKS {
        if from <= now {
            text::all_night().to_string()
        } else {
            text::from_time(&rules::clock(from))
        }
    } else {
        format!("{}-{}", rules::clock(from), rules::clock(to))
    }
}

fn strip(home: &Home, now: u8, x: f32, y: f32, w: f32) {
    let cw = w / TICKS as f32;
    for t in 0..TICKS {
        let big = home.loads.iter().any(|l| l.on(t) && l.app.big());
        let any = home.loads.iter().any(|l| l.on(t));
        let c = if big {
            RED
        } else if any {
            AMBER
        } else {
            rgb(0xE5D6B0)
        };
        gfx::rect(x + t as f32 * cw, y, cw - 1.5, 8.0, if t < now { fade(c, 0.4) } else { c });
    }
    let nx = x + (now.min(TICKS - 1) as f32 + 0.5) * cw;
    gfx::tri((nx - 4.0, y + 15.0), (nx + 4.0, y + 15.0), (nx, y + 9.5), INK);
}

/// Keys and what they do, centred on `cx`.
fn prompts(c: &Controls, items: &[(&str, &str)], cx: f32, y: f32) {
    let width: f32 = items
        .iter()
        .map(|(k, label)| gfx::measure(cap(c, k), 11.0).max(8.0) + 10.0 + 5.0 + gfx::measure(label, 13.0) + 14.0)
        .sum::<f32>()
        - 14.0;
    let mut x = cx - width / 2.0;
    for &(k, label) in items {
        x += key(cap(c, k), x, y) + 5.0;
        x += gfx::text(label, x, y + 1.0, 13.0, WHITE, Align::Left) + 14.0;
    }
}

/// A small picture of an appliance, `s` pixels across, centred on (x, y).
fn app_icon(app: Appliance, x: f32, y: f32, s: f32) {
    let u = s / 24.0;
    let steel = rgb(0xAFBACB);
    let white = rgb(0xF2F4F0);
    match app {
        Appliance::Lights | Appliance::Basics | Appliance::ShopBasics => {
            gfx::glow(x, y - 3.0 * u, 13.0 * u, fade(GOLD, 0.55));
            gfx::circle(x, y - 3.0 * u, 7.0 * u, GOLD);
            gfx::rect(x - 3.5 * u, y + 4.0 * u, 7.0 * u, 5.0 * u, steel);
        }
        Appliance::Fridge => {
            gfx::rrect(x - 6.0 * u, y - 10.0 * u, 12.0 * u, 20.0 * u, 2.5 * u, rgb(0xDDE7F0));
            gfx::rect(x - 6.0 * u, y - 3.0 * u, 12.0 * u, 1.2 * u, steel);
            gfx::rect(x + 2.5 * u, y - 8.0 * u, 1.4 * u, 3.5 * u, steel);
        }
        Appliance::RiceCooker => {
            gfx::rrect(x - 9.0 * u, y - 4.0 * u, 18.0 * u, 12.0 * u, 4.0 * u, white);
            gfx::rrect(x - 8.0 * u, y - 8.0 * u, 16.0 * u, 5.0 * u, 2.5 * u, steel);
            gfx::circle(x, y + 2.0 * u, 1.8 * u, RED);
        }
        Appliance::Hairdryer => {
            let pink = rgb(0xF08FB0);
            gfx::rrect(x - 5.0 * u, y + 1.0 * u, 4.5 * u, 10.0 * u, 1.5 * u, rgb(0xC9668A));
            gfx::circle(x - 3.0 * u, y - 3.0 * u, 6.5 * u, pink);
            gfx::rect(x + 2.0 * u, y - 6.5 * u, 8.5 * u, 6.0 * u, pink);
        }
        Appliance::Aircon => {
            gfx::rrect(x - 10.0 * u, y - 9.0 * u, 20.0 * u, 10.0 * u, 2.5 * u, white);
            gfx::rect(x - 7.0 * u, y - 2.0 * u, 14.0 * u, 1.2 * u, steel);
            for k in [-5.0, 0.0, 5.0] {
                gfx::rect(x + k * u - 0.8 * u, y + 3.0 * u, 1.6 * u, 6.0 * u, rgb(0x6FD3FF));
            }
        }
        Appliance::Kettle => {
            let body = rgb(0xC9D3DE);
            gfx::tri((x + 5.0 * u, y - 2.0 * u), (x + 11.0 * u, y - 7.0 * u), (x + 5.0 * u, y + 3.0 * u), body);
            gfx::rrect(x - 7.0 * u, y - 5.0 * u, 13.0 * u, 14.0 * u, 3.5 * u, body);
            gfx::rect(x - 3.0 * u, y - 8.0 * u, 6.0 * u, 3.0 * u, rgb(0x5D6573));
            gfx::circle(x - 2.0 * u, y - 12.0 * u, 1.8 * u, fade(WHITE, 0.8));
            gfx::circle(x + 1.5 * u, y - 15.0 * u, 1.4 * u, fade(WHITE, 0.6));
        }
        Appliance::Induction => {
            gfx::rrect(x - 10.0 * u, y - 7.0 * u, 20.0 * u, 14.0 * u, 3.0 * u, rgb(0x1F2430));
            gfx::circle(x, y, 5.5 * u, ORANGE);
            gfx::circle(x, y, 3.5 * u, rgb(0x1F2430));
        }
        Appliance::WaterHeater => {
            gfx::rrect(x - 6.0 * u, y - 11.0 * u, 12.0 * u, 21.0 * u, 5.0 * u, white);
            gfx::circle(x - 2.5 * u, y + 5.0 * u, 1.7 * u, RED);
            gfx::circle(x + 2.5 * u, y + 5.0 * u, 1.7 * u, rgb(0x3D8BFF));
        }
        Appliance::Heater | Appliance::Other(_) => {
            gfx::rrect(x - 10.0 * u, y - 8.0 * u, 20.0 * u, 16.0 * u, 3.0 * u, rgb(0x3A3F4E));
            for k in [-5.0, 0.0, 5.0] {
                gfx::rect(x + k * u - 1.3 * u, y - 5.0 * u, 2.6 * u, 10.0 * u, ORANGE);
            }
        }
    }
}

/// The doorstep: the newcomer's order note and what the buttons do, or the clock when nobody waits.
fn ticket(app: &App, s: &State, c: &Controls) {
    let t = app.time;
    let (x0, w) = (STREET_R + 10.0, W - STREET_R - 20.0);
    let cx = x0 + w / 2.0;
    let brown = rgb(0x8A6A2A);
    let py = HUD_H + 16.0;
    let mut below = match s.waiting() {
        Some(a) => {
            let home = &a.home;
            let h = 306.0;
            paper(x0, py, w, h);
            gfx::text_in(Face::Fun, text::knock(), cx, py + 9.0, 18.0, RED, Align::Center);
            let ps = 1.9;
            let (pw, _) = house_size(home.look, ps);
            house(cx - pw / 2.0, py + 90.0, home.look, ps, true, false, t, home.id as u32 * 13 + 5);
            gfx::rect(x0 + 18.0, py + 90.0, w - 36.0, 2.0, fade(INK, 0.15));
            let name = text::home_name(home.id);
            let size = fit(Face::Fun, name, 20.0, w - 16.0);
            gfx::text_in(Face::Fun, name, cx, py + 97.0, size, INK, Align::Center);
            for (i, q) in gfx::wrap(text::home_line(home.id), w - 20.0, 12.0).iter().take(2).enumerate() {
                gfx::text(q, cx, py + 124.0 + i as f32 * 16.0, 12.0, MUTED, Align::Center);
            }
            let mut ry = py + 162.0;
            for load in home.loads.iter().take(2) {
                app_icon(load.app, x0 + 22.0, ry + 15.0, 26.0);
                let value = if s.night.watts {
                    format!("{} W", load.app.watts())
                } else {
                    format!("{} A", rules::amps(load.app.ma()))
                };
                gfx::text(text::app_name(load.app), x0 + 42.0, ry, 12.5, INK, Align::Left);
                gfx::text(&when(load.from, load.to, s.tick), x0 + 42.0, ry + 18.0, 11.0, MUTED, Align::Left);
                let vc = if load.app.big() { RED } else { INK };
                gfx::text(&value, x0 + w - 10.0, ry + 15.0, 15.0, vc, Align::Right);
                ry += 38.0;
            }
            if s.night.watts {
                gfx::text(text::volts_hint(), cx, py + 240.0, 11.0, brown, Align::Center);
            }
            strip(home, s.tick, x0 + 12.0, py + 258.0, w - 24.0);
            if let Some(u) = s.upcoming() {
                let next = format!("{} {} {}", text::next_up(), rules::clock(u.tick), text::home_short(u.home.id));
                gfx::text(&next, cx, py + 284.0, 11.0, MUTED, Align::Center);
            }
            let y = py + h + 16.0;
            prompts(c, &[("A", text::wire_it()), ("B", text::decline_word())], cx, y);
            y + 26.0
        }
        None => {
            let h = if s.upcoming().is_some() { 196.0 } else { 96.0 };
            paper(x0, py, w, h);
            match s.upcoming() {
                Some(u) => {
                    gfx::text(text::next_up(), cx, py + 12.0, 13.0, brown, Align::Center);
                    gfx::text_in(Face::Seg, &rules::clock(u.tick), cx, py + 32.0, 20.0, brown, Align::Center);
                    let ps = 1.6;
                    let (pw, _) = house_size(u.home.look, ps);
                    house(cx - pw / 2.0, py + 116.0, u.home.look, ps, false, false, t, u.home.id as u32 * 13 + 5);
                    let name = text::home_name(u.home.id);
                    let size = fit(Face::Fun, name, 18.0, w - 16.0);
                    gfx::text_in(Face::Fun, name, cx, py + 124.0, size, INK, Align::Center);
                    for (i, q) in gfx::wrap(text::home_line(u.home.id), w - 20.0, 12.0).iter().take(2).enumerate() {
                        gfx::text(q, cx, py + 150.0 + i as f32 * 16.0, 12.0, MUTED, Align::Center);
                    }
                }
                None => {
                    gfx::text_wrapped(
                        text::nobody_left(),
                        x0 + 12.0,
                        py + 22.0,
                        w - 24.0,
                        15.0,
                        22.0,
                        MUTED,
                        Align::Center,
                    );
                }
            }
            // START plays the half hour: the one big button on the screen.
            let by = py + h + 24.0;
            let pulse = 1.0 + 0.035 * (t * 5.0).sin();
            gfx::transformed(cx, by + 30.0, 0.0, pulse, pulse, || {
                gfx::rrect(-w / 2.0 + 3.0, -25.0, w, 60.0, 18.0, fade(SHADOW, 0.55));
                gfx::rrect(-w / 2.0, -30.0, w, 60.0, 18.0, AMBER);
                gfx::tri((-44.0, -22.0), (-44.0, -4.0), (-30.0, -13.0), INK);
                gfx::text("START", -24.0, -24.0, 19.0, INK, Align::Left);
                gfx::text(text::next_half_hour(), 0.0, 5.0, 12.0, INK, Align::Center);
            });
            by + 76.0
        }
    };
    let mut more = vec![("↑↓", text::pick_street())];
    if s.night.breakers {
        more.push(("X", text::swap_breaker()));
    }
    prompts(c, &more, cx, below);
    below += 26.0;
    if below < H - 30.0 {
        prompts(c, &[("Y", text::show_tip())], cx, below);
    }
    prompts(c, &[("SELECT", text::pause_label())], cx, H - 26.0);
}

// ---- Cards over a night -----------------------------------------------------

/// A white card in the middle of the screen over a dimmed one, popping in over `t` seconds.
fn modal(w: f32, h: f32, t: f32, f: impl FnOnce(f32, f32)) {
    gfx::rect(0.0, 0.0, W, H, fade(SHADOW, 0.6));
    let p = 0.85 + 0.15 * gfx::ease_back((t * 5.0).min(1.0));
    gfx::transformed(W / 2.0, H / 2.0, 0.0, p, p, || {
        let (x, y) = (-w / 2.0, -h / 2.0);
        gfx::rrect(x + 3.0, y + 6.0, w, h, 14.0, fade(SHADOW, 0.45));
        gfx::rrect(x, y, w, h, 14.0, WHITE);
        f(x, y);
    });
}

/// "A carry on" at the bottom right of a card.
fn carry_on(c: &Controls, right: f32, y: f32) {
    let lw = gfx::measure(text::carry_on(), 13.0);
    let label = cap(c, "A");
    let kw = gfx::measure(label, 11.0).max(8.0) + 10.0;
    let x = right - lw - 6.0 - kw;
    key(label, x, y);
    gfx::text(text::carry_on(), x + kw + 6.0, y + 1.0, 13.0, INK, Align::Left);
}

fn why_card(app: &App, c: &Controls, s: &State, w: &Why) {
    let name = text::line_name(s.night.streets[w.line].name);
    let (band, ink, title) = match w.kind {
        WhyKind::Trip => (RED, RED, text::tripped(name)),
        WhyKind::Hot => (ORANGE, ORANGE, text::hot(name)),
        WhyKind::Smoke => (rgb(0x4A4F5C), RED, text::smoke(name)),
    };
    let (before, parts) = s.breakdown(w.line, w.tick);
    let mut rows: Vec<(String, u32)> = Vec::new();
    if before > 0 {
        rows.push((text::already_on().to_string(), before));
    }
    for p in parts.iter().take(3) {
        let who = p.home.map_or(text::heater_someone(), |h| text::home_name(s.homes[h].home.id));
        rows.push((format!("+ {} {}", who, text::app_name(p.app)), p.ma));
    }
    let rating = rules::rating(s.lines[w.line].breaker);
    let reason = match w.kind {
        WhyKind::Trip => text::over_breaker(&rating),
        _ => text::over_wire(&rules::amps(s.iz(w.line)), &rating),
    };
    let footer = match w.kind {
        WhyKind::Trip => text::goodwill_lost(s.homes_on(w.line).count() as i32),
        WhyKind::Hot => text::one_more_half_hour().to_string(),
        WhyKind::Smoke => text::smoke_lesson().to_string(),
    };
    let cw = 440.0;
    let reason_lines = gfx::wrap(&reason, cw - 48.0, 14.0);
    let footer_lines = gfx::wrap(&footer, cw - 48.0, 13.0);
    let ch = 66.0
        + rows.len() as f32 * 24.0
        + 46.0
        + reason_lines.len() as f32 * 19.0
        + 8.0
        + footer_lines.len() as f32 * 18.0
        + 44.0;
    modal(cw, ch, app.since_run, |x, y| {
        gfx::rrect(x, y, cw, 52.0, 14.0, band);
        gfx::rect(x, y + 38.0, cw, 14.0, band);
        let wobble = (app.time * 9.0).sin() * 2.0;
        gfx::star_shape(x + 32.0, y + 26.0, 23.0 + wobble, GOLD);
        gfx::text_in(
            Face::Fun,
            text::burst(w.kind == WhyKind::Trip, w.kind == WhyKind::Smoke),
            x + 32.0,
            y + 18.0,
            14.0,
            RED,
            Align::Center,
        );
        gfx::text_in(Face::Fun, &title, x + 62.0, y + 13.0, 23.0, WHITE, Align::Left);
        let mut ry = y + 66.0;
        for (label, ma) in &rows {
            gfx::text(label, x + 24.0, ry, 15.0, INK, Align::Left);
            gfx::text(&format!("{} A", rules::amps(*ma)), x + cw - 24.0, ry, 15.0, INK, Align::Right);
            ry += 24.0;
        }
        gfx::rect(x + 24.0, ry + 2.0, cw - 48.0, 2.0, fade(INK, 0.25));
        ry += 10.0;
        gfx::text(&format!("= {} A", rules::amps(w.ma)), x + cw - 24.0, ry, 24.0, ink, Align::Right);
        ry += 36.0;
        for l in &reason_lines {
            gfx::text(l, x + 24.0, ry, 14.0, ink, Align::Left);
            ry += 19.0;
        }
        ry += 8.0;
        for l in &footer_lines {
            gfx::text(l, x + 24.0, ry, 13.0, MUTED, Align::Left);
            ry += 18.0;
        }
        carry_on(c, x + cw - 20.0, y + ch - 32.0);
    });
}

fn tip_card(c: &Controls, s: &State) {
    let cw = 460.0;
    let tip = gfx::wrap(text::night_tip(s.night.number), cw - 56.0, 16.0);
    let about = gfx::wrap(text::about_sim(), cw - 56.0, 11.5);
    let ch = 76.0 + tip.len() as f32 * 25.0 + 10.0 + about.len() as f32 * 16.0 + 50.0;
    modal(cw, ch, 1.0, |x, y| {
        gfx::rrect(x, y, cw, 56.0, 14.0, rgb(0x2B3366));
        gfx::rect(x, y + 42.0, cw, 14.0, rgb(0x2B3366));
        gfx::text_in(Face::Fun, text::night_title(s.night.number), x + 28.0, y + 13.0, 26.0, GOLD, Align::Left);
        let mut ty = y + 74.0;
        for l in &tip {
            gfx::text(l, x + 28.0, ty, 16.0, INK, Align::Left);
            ty += 25.0;
        }
        ty += 10.0;
        for l in &about {
            gfx::text(l, x + 28.0, ty, 11.5, MUTED, Align::Left);
            ty += 16.0;
        }
        carry_on(c, x + cw - 24.0, y + ch - 34.0);
    });
}

fn pause_card(c: &Controls, sel: usize) {
    let entries = [text::resume(), text::restart(), text::language(), text::to_title()];
    let (cw, ch) = (280.0, 88.0 + entries.len() as f32 * 46.0);
    modal(cw, ch, 1.0, |x, y| {
        gfx::text_in(Face::Fun, text::paused(), x + cw / 2.0, y + 16.0, 28.0, INK, Align::Center);
        for (i, e) in entries.iter().enumerate() {
            let ey = y + 64.0 + i as f32 * 46.0;
            if i == sel {
                gfx::rrect(x + 20.0, ey, cw - 40.0, 38.0, 19.0, AMBER);
            }
            gfx::text(e, x + cw / 2.0, ey + 9.0, 17.0, INK, Align::Center);
        }
        let _ = c;
    });
}

// ---- The end of a night -----------------------------------------------------

fn result(app: &App, c: &Controls) {
    let Some(s) = &app.state else { return };
    let t = app.result_t;
    let won = s.outcome.is_some_and(Outcome::won);
    let smoke = matches!(s.outcome, Some(Outcome::Smoke(_)));
    let stars = s.stars();
    sky(app.time, 0.0, HINT_TOP, true);
    skyline(app.time, HINT_TOP - 4.0, won);
    if stars == 3 {
        let colors = [GOLD, RED, rgb(0x6FD3FF), rgb(0x8EE59A), WHITE];
        for i in 0..36u32 {
            let speed = 50.0 + unit(i, 7) * 70.0;
            let y = (unit(i, 6) * 520.0 + app.time * speed) % 520.0 - 30.0;
            let x = unit(i, 5) * W + (app.time * 2.0 + i as f32).sin() * 10.0;
            gfx::transformed(x, y, app.time * 120.0 + i as f32 * 40.0, 1.0, 1.0, || {
                gfx::rect(-2.5, -4.0, 5.0, 8.0, colors[i as usize % colors.len()]);
            });
        }
    }
    gfx::text(text::night_title(s.night.number), W / 2.0, 18.0, 14.0, SOFT, Align::Center);
    let stamp_color = if won { rgb(0x56D68E) } else { rgb(0xFF6A55) };
    let p = 1.0 + 1.6 * (1.0 - gfx::ease_out(t * 3.0));
    let a = (t * 4.0).min(1.0);
    gfx::transformed(W / 2.0, 108.0, -7.0, p, p, || {
        let label = text::stamp(stars, smoke);
        let tw = gfx::measure_in(Face::Fun, label, 50.0) + 44.0;
        gfx::rrect_lines(-tw / 2.0, -40.0, tw, 80.0, 14.0, 5.0, fade(stamp_color, a));
        gfx::text_in(Face::Fun, label, 0.0, -30.0, 50.0, fade(stamp_color, a), Align::Center);
    });
    for k in 0..3u8 {
        let appear = t - 0.5 - k as f32 * 0.25;
        if appear <= 0.0 {
            continue;
        }
        let r = 18.0 * gfx::ease_back((appear * 4.0).min(1.0));
        let color = if k < stars { GOLD } else { fade(WHITE, 0.25) };
        gfx::star_shape(W / 2.0 - 56.0 + k as f32 * 56.0, 196.0, r, color);
    }
    let stats = [
        (text::trips_label(), s.trips as i32),
        (text::hot_label(), s.hot as i32),
        (text::declined_label(), s.declined as i32),
        (text::goodwill(), s.goodwill.max(0)),
    ];
    for (i, (label, value)) in stats.iter().enumerate() {
        let cx = 125.0 + i as f32 * 130.0;
        gfx::text(&value.to_string(), cx, 226.0, 30.0, WHITE, Align::Center);
        gfx::text(label, cx, 264.0, 12.0, SOFT, Align::Center);
    }
    gfx::text_wrapped(text::quip(stars, smoke), 70.0, 300.0, 500.0, 15.0, 22.0, rgb(0xE6EAF5), Align::Center);
    let menu = app.result_menu();
    let (bw, gap) = (150.0, 16.0);
    let total = menu.len() as f32 * bw + (menu.len() as f32 - 1.0) * gap;
    for (i, label) in menu.iter().enumerate() {
        let cx = W / 2.0 - total / 2.0 + bw / 2.0 + i as f32 * (bw + gap);
        pill(label, cx, 352.0, bw, app.menu == i, app.time);
    }
    hint_strip(c, &[("←→", text::choose()), ("A", text::confirm())], Some(("SELECT", text::lang_switch())));
}
