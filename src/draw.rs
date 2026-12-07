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
use crate::nights::{Home, Look, NIGHTS};
use crate::rules::{self, Outcome, State, Status, TICKS};
use crate::text;
use raylib_sys::Color;

const INK: Color = rgb(0x1C2531);
const MUTED: Color = rgb(0x5A6576);
const SKY_TOP: Color = rgb(0x121836);
const SKY_LOW: Color = rgb(0x2C3670);
const HUD: Color = rgb(0x0C1326);
const PANEL: Color = rgb(0xD6DBD4);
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
const STREET_TOP: f32 = 36.0;
const PANEL_TOP: f32 = 212.0;
const HINT_TOP: f32 = 446.0;
const CARD_Y: f32 = 218.0;
const CARD_H: f32 = 222.0;
const NEW_W: f32 = 168.0;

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
    gfx::seed(Face::Body, &[9.0, 10.0, 11.0, 12.0, 13.0, 15.0, 17.0], [ASCII, cjk.as_str()]);
    gfx::seed(Face::Seg, &[18.0, 20.0], ["0123456789.:!"]);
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

fn bubble(cx: f32, bottom: f32, s: &str, size: f32, bg: Color, fg: Color) {
    let w = gfx::measure(s, size) + 12.0;
    let h = size + 9.0;
    let x = (cx - w / 2.0).clamp(4.0, W - w - 4.0);
    let y = bottom - h - 5.0;
    gfx::rrect(x, y, w, h, 7.0, bg);
    gfx::tri((cx - 4.0, y + h - 1.0), (cx + 4.0, y + h - 1.0), (cx - 1.0, bottom), bg);
    gfx::text(s, x + w / 2.0, y + 3.5, size, fg, Align::Center);
}

fn heart(x: f32, y: f32, r: f32, c: Color) {
    gfx::circle(x - r * 0.48, y - r * 0.25, r * 0.56, c);
    gfx::circle(x + r * 0.48, y - r * 0.25, r * 0.56, c);
    gfx::tri((x - r, y - 0.05 * r), (x + r, y - 0.05 * r), (x, y + r * 0.95), c);
}

fn line_at(x: f32, y: f32, w: f32, c: Color) {
    gfx::rect(x, y - 0.75, w, 1.5, c);
}

fn split_title(s: &str) -> (&str, &str) {
    s.split_once('　').or_else(|| s.split_once(" · ")).unwrap_or((s, ""))
}

/// The sky with stars and a crescent moon.
fn sky(t: f32, top: f32, bottom: f32) {
    gfx::grad_v(0.0, top, W, bottom - top, SKY_TOP, SKY_LOW);
    let stars = if bottom - top < 300.0 { 12 } else { 22 };
    for i in 0..stars {
        let (x, y) = (unit(i, 1) * W, top + unit(i, 2) * (bottom - top) * 0.6);
        let twinkle = 0.35 + 0.65 * ((t * (0.8 + unit(i, 3) * 2.0) + i as f32).sin() * 0.5 + 0.5);
        gfx::circle(x, y, 0.9 + unit(i, 4), fade(WHITE, twinkle * 0.8));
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
    sky(t, 0.0, HINT_TOP);
    skyline(t, HINT_TOP - 4.0, true);
    bulb(486.0, 196.0, t);
    bubble(486.0, 136.0, text::bulb_says(), 14.0, WHITE, INK);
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
    sky(t, 0.0, HINT_TOP);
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
        toast_pill(&toast.text, toast.t, toast.warn, 412.0);
    }
    hint_strip(
        c,
        &[("←→", text::choose()), ("A", text::confirm()), ("B", text::back())],
        Some(("SELECT", text::lang_switch())),
    );
}

// ---- A night ----------------------------------------------------------------

struct Row {
    y0: f32,
    h: f32,
    base: f32,
    s: f32,
}

fn rows(n: usize) -> Vec<Row> {
    let h = (PANEL_TOP - STREET_TOP) / n as f32;
    (0..n)
        .map(|l| {
            let y0 = STREET_TOP + l as f32 * h;
            let base = y0 + h - 12.0;
            Row { y0, h, base, s: ((base - y0 - 20.0) / 30.0).clamp(0.8, 1.6) }
        })
        .collect()
}

/// Where each home on each line stands: (x, width).
fn spots(s: &State, rows: &[Row]) -> Vec<Vec<(f32, f32)>> {
    rows.iter()
        .enumerate()
        .map(|(l, r)| {
            let mut x = 64.0;
            s.homes_on(l)
                .map(|(_, p)| {
                    let (w, _) = house_size(p.home.look, r.s);
                    let at = (x, w);
                    x += w + 10.0 * r.s;
                    at
                })
                .collect()
        })
        .collect()
}

fn night(app: &App, c: &Controls) {
    let Some(s) = &app.state else { return };
    street(app, s);
    hud(s);
    let covered = !app.why.is_empty() || app.tip || app.paused.is_some();
    panel(app, s, covered);
    if covered {
        gfx::rect(0.0, HINT_TOP, W, H - HINT_TOP, HUD);
    } else {
        let items = text::hint_bar(s.night.breakers);
        hint_strip(c, &items, Some(("SELECT", text::pause_label())));
    }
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
    gfx::text_in(Face::Fun, text::night_title(s.night.number), 10.0, 7.0, 18.0, WHITE, Align::Left);
    let gx = 404.0;
    heart(gx, 17.0, 7.0, RED);
    let goodwill = format!("{} {}", text::goodwill(), s.goodwill.max(0));
    gfx::text(&goodwill, gx + 12.0, 8.0, 14.0, GOLD, Align::Left);
    gfx::text_in(Face::Seg, "88:88", W - 10.0, 7.0, 18.0, fade(GOLD, 0.1), Align::Right);
    gfx::text_in(Face::Seg, &rules::clock(s.tick), W - 10.0, 7.0, 18.0, GOLD, Align::Right);
    gfx::rect(0.0, HUD_H - 3.0, W, 3.0, rgb(0x1E2A4A));
    gfx::rect(0.0, HUD_H - 3.0, W * s.tick as f32 / TICKS as f32, 3.0, AMBER);
}

fn street(app: &App, s: &State) {
    let t = app.time;
    sky(t, HUD_H, PANEL_TOP);
    let rows = rows(s.lines.len());
    let spots = spots(s, &rows);
    let last = app.last_tick();
    let tick = s.tick.min(TICKS - 1);
    let mut bubbles: Vec<(f32, f32, &str)> = Vec::new();
    for (l, r) in rows.iter().enumerate() {
        let street = &s.night.streets[l];
        let open = s.open(l, tick);
        let dark = app.row_dark(l);
        let status = last.map(|t| s.lines[l].status[t as usize]).unwrap_or_default();
        let smoking = status == Status::Smoke;
        let wire_y = r.y0 + 15.0;
        gfx::rect(0.0, r.base, W, 2.0, rgb(0x3A4670));
        gfx::text(
            text::line_name(street.name),
            6.0,
            r.y0 + 1.0,
            11.0,
            if open { SOFT } else { fade(SOFT, 0.5) },
            Align::Left,
        );
        let pole = rgb(0x6E5440);
        gfx::rect(27.0, wire_y - 3.0, 4.0, r.base - wire_y + 3.0, pole);
        gfx::rect(20.0, wire_y - 3.0, 18.0, 3.0, pole);
        let (wire, thick) = match status {
            Status::Hot => (mix(ORANGE, RED, (t * 8.0).sin() * 0.5 + 0.5), 2.4),
            Status::Smoke => (RED, 2.4),
            _ if !open => (fade(SOFT, 0.25), 1.0),
            _ if dark => (rgb(0x3A4466), 1.3),
            _ => (rgb(0x7E8AB0), 1.3),
        };
        let end = spots[l].last().map_or(150.0, |&(x, w)| x + w / 2.0);
        gfx::line(31.0, wire_y, end, wire_y, thick, wire);
        let by = wire_y + 6.0;
        gfx::rrect(22.0, by, 14.0, 14.0, 3.0, rgb(0xE9ECE6));
        gfx::rect(26.0, if dark { by + 7.0 } else { by + 2.0 }, 6.0, 5.0, if dark { RED } else { INK });
        for (k, ((i, p), &(x, w))) in s.homes_on(l).zip(spots[l].iter()).enumerate() {
            let cx = x + w / 2.0;
            let (_, hh) = house_size(p.home.look, r.s);
            gfx::line(cx, wire_y, cx, r.base - hh + 1.0, 1.0, wire);
            let lit = open && !dark && !smoking;
            house(x, r.base, p.home.look, r.s, lit, dark || smoking, t, i as u32 * 7 + l as u32);
            let label_size = if r.s < 1.2 { 9.0 } else { 10.5 };
            gfx::text(text::home_short(p.home.id), cx, r.base + 1.5, label_size, fade(SOFT, 0.85), Align::Center);
            if (dark || smoking) && k % 2 == 0 {
                bubbles.push((cx, r.base - hh - 2.0, text::complaint(i + tick as usize)));
            }
        }
        if !open {
            gfx::text(
                &text::opens_label(&rules::clock(street.opens)),
                70.0,
                r.base - 22.0,
                13.0,
                fade(GOLD, 0.8),
                Align::Left,
            );
        }
        if matches!(status, Status::Hot | Status::Smoke) {
            let puffs = if smoking { 7 } else { 3 };
            for k in 0..puffs {
                let phase = (t * 0.7 + k as f32 / puffs as f32).fract();
                let px = 32.0 + k as f32 * 22.0 + (t * 2.0 + k as f32).sin() * 4.0;
                let size = 4.0 + phase * 10.0;
                gfx::circle(px, wire_y - phase * 26.0, size, fade(rgb(0x9AA0AE), (1.0 - phase) * 0.7));
            }
        }
    }
    // Complaints from the dark, popping in.
    let pop = gfx::ease_back((app.since_run * 4.0).min(1.0));
    for (cx, bottom, said) in bubbles.into_iter().take(3) {
        gfx::transformed(cx, bottom, 0.0, pop, pop, || bubble(0.0, 0.0, said, 10.0, WHITE, INK));
    }
    // Sticky notes: the watts rule, and heaters announced in advance.
    let mut ny = 66.0;
    if s.night.watts {
        note(text::volts_hint(), 512.0, ny, rgb(0xFFE89A), INK, -2.0);
        ny += 30.0;
    }
    for sp in &s.night.surprises {
        if sp.tick >= s.tick && sp.tick <= s.tick + 1 {
            let label = text::surprise_note(&rules::clock(sp.tick), text::line_name(s.night.streets[sp.line].name));
            note(&label, 506.0, ny, rgb(0xFFC2B0), RED, 2.0);
            ny += 30.0;
        }
    }
    for f in &app.floaters {
        let r = &rows[f.line];
        let x = f.slot.and_then(|k| spots[f.line].get(k)).map_or(29.0, |&(x, w)| x + w / 2.0);
        let y = r.base - 30.0 * r.s - f.t * 22.0;
        let a = (1.6 - f.t).clamp(0.0, 1.0);
        let c = if f.good { GOLD } else { RED };
        gfx::text_shadow(Face::Body, &f.text, x, y, 13.0, fade(c, a), fade(SHADOW, a * 0.8), 1.0, Align::Center);
    }
    for b in &app.bursts {
        let r = &rows[b.line];
        let p = gfx::ease_back((b.t * 4.0).min(1.0));
        let a = ((1.0 - b.t) * 1.5).clamp(0.0, 1.0);
        gfx::transformed(32.0, r.y0 + r.h * 0.45, (b.t * 40.0).sin() * 8.0, p, p, || {
            gfx::star_shape(0.0, 0.0, 26.0, fade(GOLD, a));
            gfx::text_in(Face::Fun, text::snap(), 0.0, -9.0, 16.0, fade(RED, a), Align::Center);
        });
    }
    if let Some(toast) = &app.toast {
        toast_pill(&toast.text, toast.t, toast.warn, PANEL_TOP - 30.0);
    }
}

fn note(label: &str, cx: f32, y: f32, bg: Color, fg: Color, deg: f32) {
    let w = gfx::measure(label, 11.0) + 16.0;
    gfx::transformed(cx, y, deg, 1.0, 1.0, || {
        gfx::rect(-w / 2.0 + 2.0, 3.0, w, 22.0, fade(SHADOW, 0.35));
        gfx::rect(-w / 2.0, 0.0, w, 22.0, bg);
        gfx::rect(-8.0, -4.0, 16.0, 7.0, fade(WHITE, 0.6));
        gfx::text(label, 0.0, 4.5, 11.0, fg, Align::Center);
    });
}

fn toast_pill(label: &str, t: f32, warn: bool, y: f32) {
    let a = (t * 6.0).min((2.6 - t) * 3.0).clamp(0.0, 1.0);
    let w = gfx::measure(label, 13.0) + 28.0;
    gfx::rrect(W / 2.0 - w / 2.0, y, w, 24.0, 12.0, fade(if warn { RED } else { INK }, 0.92 * a));
    gfx::text(label, W / 2.0, y + 4.5, 13.0, fade(WHITE, a), Align::Center);
}

fn panel(app: &App, s: &State, covered: bool) {
    gfx::rect(0.0, PANEL_TOP, W, HINT_TOP - PANEL_TOP, PANEL);
    let n = s.lines.len();
    let area = W - 8.0 - NEW_W - 16.0;
    let cw = (area - 8.0 * (n as f32 - 1.0)) / n as f32;
    let waiting = s.waiting().map(|a| &a.home);
    for l in 0..n {
        line_card(app, s, l, 8.0 + l as f32 * (cw + 8.0), CARD_Y, cw, waiting, covered);
    }
    newcomer_card(s, W - 8.0 - NEW_W, CARD_Y, NEW_W, covered);
}

fn breaker(x: f32, y: f32, rating: u32, tripped: bool) {
    gfx::rrect(x - 1.2, y - 1.2, 28.4, 38.4, 5.0, rgb(0x9AA39C));
    gfx::rrect(x, y, 26.0, 36.0, 4.0, WHITE);
    let hy = if tripped { y + 11.0 } else { y + 4.0 };
    gfx::rrect(x + 7.0, hy, 12.0, 12.0, 2.5, if tripped { RED } else { INK });
    gfx::text(&format!("{}A", rules::rating(rating)), x + 13.0, y + 24.0, 9.0, INK, Align::Center);
}

/// Amps for the seven-segment meter, padded with its blank digit.
fn seg(ma: u32) -> String {
    format!("{:!>4}", rules::amps(ma.min(99_949)))
}

fn line_card(app: &App, s: &State, l: usize, x: f32, y: f32, w: f32, waiting: Option<&Home>, covered: bool) {
    let selected = app.sel == l;
    let line = &s.lines[l];
    let street = &s.night.streets[l];
    let iz = s.iz(l);
    let open = s.open(l, s.tick.min(TICKS - 1));
    let dark = app.row_dark(l);
    if selected {
        gfx::rrect(x + 2.0, y + 6.0, w, CARD_H, 10.0, fade(INK, 0.18));
        gfx::rrect(x - 3.0, y - 3.0, w + 6.0, CARD_H + 6.0, 13.0, AMBER);
    }
    gfx::rrect(x, y, w, CARD_H, 10.0, CARD);
    gfx::text(text::line_name(street.name), x + 10.0, y + 7.0, 16.0, INK, Align::Left);
    if covered {
        breaker(x + 10.0, y + 46.0, line.breaker, dark);
        return;
    }
    gfx::text(&text::wire_label(street.gauge.label(), &rules::amps(iz)), x + 10.0, y + 28.0, 10.0, MUTED, Align::Left);
    breaker(x + 10.0, y + 46.0, line.breaker, dark);
    let (mx, mw) = (x + 42.0, w - 52.0);
    gfx::rrect(mx, y + 46.0, mw, 36.0, 6.0, SCREEN);
    if dark {
        gfx::text(text::tripped_short(), mx + mw / 2.0, y + 54.0, 17.0, rgb(0xFF8F7F), Align::Center);
    } else if !open {
        gfx::text(
            &text::opens_label(&rules::clock(street.opens)),
            mx + mw / 2.0,
            y + 57.0,
            11.0,
            fade(LCD, 0.6),
            Align::Center,
        );
    } else {
        let ma = app.meters.get(l).copied().unwrap_or(0.0).max(0.0).round() as u32;
        let color = if ma > line.breaker {
            rgb(0xFF8F7F)
        } else if ma > iz {
            rgb(0xFFB86B)
        } else {
            LCD
        };
        let right = mx + mw - 16.0;
        gfx::text_in(Face::Seg, "88.8", right, y + 53.0, 20.0, fade(LCD, 0.07), Align::Right);
        gfx::text_in(Face::Seg, &seg(ma), right, y + 53.0, 20.0, color, Align::Right);
        gfx::text("A", mx + mw - 7.0, y + 62.0, 10.0, fade(color, 0.8), Align::Center);
    }
    if let (true, Some(home)) = (selected, waiting) {
        if !s.open(l, s.tick) {
            gfx::text(text::refused_closed(), x + 10.0, y + 92.0, 11.0, ORANGE, Align::Left);
        } else {
            let (peak, at) = s.peak(l, Some(home));
            let (verdict, color) = if peak > line.breaker {
                (text::too_much(), RED)
            } else if peak > iz {
                (text::too_hot(), ORANGE)
            } else {
                (text::fits(), GREEN)
            };
            gfx::text(
                &format!("{} {} A", text::peak_at(), rules::amps(peak)),
                x + 10.0,
                y + 88.0,
                11.0,
                INK,
                Align::Left,
            );
            gfx::text(&format!("{} {}", rules::clock(at), verdict), x + 10.0, y + 102.0, 12.0, color, Align::Left);
        }
    }
    chart(s, l, x + 8.0, y + 124.0, w - 16.0, 68.0, if selected { waiting } else { None });
}

/// The line's current each half hour: what it drew so far, and the forecast,
/// with what the newcomer would add on top.
fn chart(s: &State, l: usize, x: f32, y: f32, w: f32, h: f32, extra: Option<&Home>) {
    let line = &s.lines[l];
    let iz = s.iz(l);
    let base = s.forecast(l, None);
    let with = extra.map(|e| s.forecast(l, Some(e)));
    let mut top = line.breaker.max(iz);
    for t in 0..TICKS as usize {
        top = top.max(base[t]).max(with.map_or(0, |v| v[t])).max(line.drawn[t]);
    }
    let top = top as f32 * 1.15;
    let py = |ma: u32| y + h - (ma as f32 / top * h).min(h);
    gfx::rect(x, y, w, h, fade(INK, 0.05));
    let bw = w / TICKS as f32;
    for t in 0..TICKS as usize {
        let (bx, bwi) = (x + t as f32 * bw + 0.8, bw - 1.6);
        if !s.open(l, t as u8) {
            gfx::rect(bx, y, bwi, h, fade(INK, 0.06));
            continue;
        }
        if (t as u8) < s.tick {
            let c = match line.status[t] {
                Status::Tripped => RED,
                Status::Hot | Status::Smoke => ORANGE,
                _ => rgb(0x9AA6B8),
            };
            let ma = line.drawn[t];
            gfx::rect(bx, py(ma), bwi, y + h - py(ma), fade(c, 0.45));
            continue;
        }
        let b = base[t];
        let total = with.map_or(b, |v| v[t]);
        let c = if total > line.breaker {
            RED
        } else if total > iz {
            ORANGE
        } else {
            rgb(0x6F7D94)
        };
        gfx::rect(bx, py(b), bwi, y + h - py(b), c);
        if total > b {
            let ghost = if total > line.breaker { fade(RED, 0.5) } else { fade(AMBER, 0.9) };
            gfx::rect(bx, py(total), bwi, py(b) - py(total), ghost);
        }
    }
    if s.tick < TICKS {
        let nx = x + (s.tick as f32 + 0.5) * bw;
        gfx::tri((nx - 4.0, y + h + 7.0), (nx + 4.0, y + h + 7.0), (nx, y + h + 2.0), INK);
    }
    let by = py(line.breaker);
    line_at(x, by, w, fade(RED, 0.85));
    gfx::text(&format!("{}A", rules::rating(line.breaker)), x + w, by - 11.0, 9.0, RED, Align::Right);
    if s.night.breakers || line.breaker > iz {
        let iy = py(iz);
        line_at(x, iy, w, fade(ORANGE, 0.85));
        gfx::text(&text::wire_short(&rules::amps(iz)), x, iy - 11.0, 9.0, ORANGE, Align::Left);
    }
    for (i, label) in ["18", "21", "24"].iter().enumerate() {
        let align = [Align::Left, Align::Center, Align::Right][i];
        gfx::text(label, x + i as f32 * 6.0 * bw, y + h + 8.0, 9.0, MUTED, align);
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
        gfx::rect(x + t as f32 * cw, y, cw - 1.5, 7.0, if t < now { fade(c, 0.4) } else { c });
    }
    let nx = x + (now.min(TICKS - 1) as f32 + 0.5) * cw;
    gfx::tri((nx - 3.5, y + 13.0), (nx + 3.5, y + 13.0), (nx, y + 8.5), INK);
}

fn newcomer_card(s: &State, x: f32, y: f32, w: f32, covered: bool) {
    let h = CARD_H;
    let brown = rgb(0x8A6A2A);
    gfx::rrect(x - 1.5, y - 1.5, w + 3.0, h + 3.0, 11.0, rgb(0xE2CFA1));
    gfx::rrect(x, y, w, h, 10.0, PAPER);
    gfx::text(text::newcomer(), x + 10.0, y + 8.0, 11.0, brown, Align::Left);
    if covered {
        return;
    }
    match s.waiting() {
        Some(a) => {
            let home = &a.home;
            gfx::text(&rules::clock(s.tick), x + w - 10.0, y + 8.0, 11.0, brown, Align::Right);
            gfx::text(text::home_name(home.id), x + 10.0, y + 24.0, 17.0, INK, Align::Left);
            for (i, q) in gfx::wrap(text::home_line(home.id), w - 20.0, 11.0).iter().take(2).enumerate() {
                gfx::text(q, x + 10.0, y + 47.0 + i as f32 * 14.0, 11.0, MUTED, Align::Left);
            }
            let mut ly = y + 82.0;
            for load in home.loads.iter().take(2) {
                let value = if s.night.watts {
                    format!("{} W", load.app.watts())
                } else {
                    format!("{} A", rules::amps(load.app.ma()))
                };
                gfx::text(text::app_name(load.app), x + 10.0, ly, 12.5, INK, Align::Left);
                gfx::text(&value, x + w - 10.0, ly, 12.5, if load.app.big() { RED } else { INK }, Align::Right);
                gfx::text(&when(load.from, load.to, s.tick), x + 10.0, ly + 16.0, 10.0, MUTED, Align::Left);
                ly += 34.0;
            }
            strip(home, s.tick, x + 10.0, y + h - 62.0, w - 20.0);
            gfx::text(text::which_line(), x + 10.0, y + h - 42.0, 13.5, rgb(0x6B4E14), Align::Left);
            if let Some(u) = s.upcoming() {
                let next = format!("{} {} {}", text::next_up(), rules::clock(u.tick), text::home_short(u.home.id));
                gfx::text(&next, x + 10.0, y + h - 20.0, 10.0, MUTED, Align::Left);
            }
        }
        None => {
            match s.upcoming() {
                Some(u) => {
                    gfx::text(text::next_up(), x + 10.0, y + 30.0, 12.0, MUTED, Align::Left);
                    gfx::text_in(Face::Seg, &rules::clock(u.tick), x + 10.0, y + 50.0, 18.0, brown, Align::Left);
                    gfx::text(text::home_name(u.home.id), x + 10.0, y + 78.0, 16.0, INK, Align::Left);
                    for (i, q) in gfx::wrap(text::home_line(u.home.id), w - 20.0, 11.0).iter().take(2).enumerate() {
                        gfx::text(q, x + 10.0, y + 100.0 + i as f32 * 14.0, 11.0, MUTED, Align::Left);
                    }
                }
                None => {
                    gfx::text_wrapped(
                        text::nobody_left(),
                        x + 10.0,
                        y + 34.0,
                        w - 20.0,
                        14.0,
                        19.0,
                        MUTED,
                        Align::Left,
                    );
                }
            }
            let kw = key("START", x + 10.0, y + h - 40.0);
            gfx::text(text::next_half_hour(), x + 16.0 + kw, y + h - 39.0, 12.0, INK, Align::Left);
        }
    }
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
    sky(app.time, 0.0, HINT_TOP);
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
