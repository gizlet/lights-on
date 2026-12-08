//! Keep the Lights On · 别停电: you are the night electrician on an old street.
//! Wire each newcomer to a line so no breaker trips before midnight.
//!
//! Environment:
//! - `GIZLET_SAVE_DIR`: where progress is kept; `GIZLET_LANG=en` starts in English.
//! - `GIZLET_INPUT_CONFIG`, `GIZLET_SWAP_AB`: the player's controls (gizlet-device-input).
//! - `LIGHTS_ON_WINDOW=WxH`: the desktop window size (the largest 4:3 that fits by default).
//! - `LIGHTS_ON_UNLOCK=1`: every night open. `LIGHTS_ON_AUTOPILOT=1`: the game plays itself.
//! - `LIGHTS_ON_MUTE=1`: no sound. `LIGHTS_ON_PROFILE=1`: every 3 s print the frame time,
//!   the worst frame and the most vertices a frame drew.
//! - `LIGHTS_ON_CAPTURE=FILE.png` with `LIGHTS_ON_SCENE` (`title`, `nights`, `tip`, `night`,
//!   `wait`, `trip`, `hot`, `smoke`, `pause`, `result`, `fail`, and the Store's `icon` and `cover`) and
//!   `LIGHTS_ON_NIGHT` (1–3): render one frame to a PNG and exit. `scripts/shots.sh` makes the Store art.

mod app;
mod draw;
mod gfx;
mod input;
mod nights;
mod policy;
mod rules;
mod save;
mod sound;
mod text;

use app::{App, Screen, WhyKind};
use raylib_sys::{self as ffi, ConfigFlags as F};
use std::ffi::CString;

/// Without a window system: raylib's DRM platform on the whole panel.
const KMS: bool = cfg!(feature = "gizlet-os");

#[cfg(target_os = "emscripten")]
fn browser_framebuffer() -> (i32, i32) {
    unsafe extern "C" {
        fn lo_screen_pixels(axis: i32) -> i32;
    }
    unsafe { (lo_screen_pixels(0), lo_screen_pixels(1)) }
}

#[cfg(target_os = "emscripten")]
fn script_int(script: &std::ffi::CStr) -> i32 {
    unsafe extern "C" {
        fn emscripten_run_script_int(script: *const std::ffi::c_char) -> i32;
    }
    unsafe { emscripten_run_script_int(script.as_ptr()) }
}

/// Whether the game is in front. In a browser that is gizlet-input's answer: inside the gizlet.io
/// player the game's frame never has the focus, and the player says whether its page is in front.
#[cfg(target_os = "emscripten")]
fn window_in_front() -> bool {
    script_int(
        c"globalThis.gizletInput?.active ? (globalThis.gizletInput.active() ? 1 : 0) : (document.hasFocus() ? 1 : 0)",
    ) == 1
}

#[cfg(not(target_os = "emscripten"))]
fn window_in_front() -> bool {
    unsafe { ffi::IsWindowFocused() }
}

fn env_size(name: &str) -> Option<(i32, i32)> {
    let v = std::env::var(name).ok()?;
    let (w, h) = v.split_once('x')?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

fn env_num<T: std::str::FromStr>(name: &str) -> Option<T> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

fn env_on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v == "1")
}

/// Reads `LIGHTS_ON_*` settings from `dev.env` in the save folder, one `NAME=VALUE` a line:
/// on the handheld the Launcher starts the game without a shell to set them in.
fn dev_env() {
    let Some(dir) = std::env::var_os("GIZLET_SAVE_DIR") else { return };
    let Ok(text) = std::fs::read_to_string(std::path::Path::new(&dir).join("dev.env")) else { return };
    for line in text.lines() {
        if let Some((k, v)) = line.trim().split_once('=') {
            if k.starts_with("LIGHTS_ON_") {
                std::env::set_var(k, v);
            }
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--version") => {
            println!("lights-on {}", option_env!("GIZLET_APP_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")));
            return;
        }
        Some("--check-install") => {
            for n in 1..=nights::NIGHTS {
                let s = policy::play(nights::night(n, 0), policy::Policy::Lookahead);
                assert!(s.outcome.is_some_and(rules::Outcome::won), "night {n}");
            }
            println!("Installed game kept the lights on all {} nights.", nights::NIGHTS);
            return;
        }
        _ => {}
    }
    dev_env();
    let capture = std::env::var("LIGHTS_ON_CAPTURE").ok();
    let asked = env_size("LIGHTS_ON_WINDOW");
    let mut flags = F::FLAG_VSYNC_HINT as u32;
    if !KMS && !cfg!(target_os = "emscripten") {
        flags |= F::FLAG_WINDOW_RESIZABLE as u32 | F::FLAG_WINDOW_HIGHDPI as u32;
    }
    if capture.is_some() {
        flags |= F::FLAG_WINDOW_HIDDEN as u32;
    }
    let mut batch = unsafe {
        ffi::SetTraceLogLevel(if KMS { ffi::TraceLogLevel::LOG_INFO } else { ffi::TraceLogLevel::LOG_ERROR } as i32);
        ffi::SetConfigFlags(flags);
        // A capture never becomes the front app on a Mac: no Dock icon, no menu bar, no focus taken
        // from whatever the person is doing (GLFW_COCOA_MENUBAR, kb raylib-perf 08).
        #[cfg(all(target_os = "macos", not(feature = "gizlet-os")))]
        if capture.is_some() {
            unsafe extern "C" {
                fn glfwInitHint(hint: i32, value: i32);
            }
            glfwInitHint(0x0005_1002, 0);
        }
        #[cfg(not(target_os = "emscripten"))]
        let (w, h) = if KMS { (0, 0) } else { asked.unwrap_or((640, 480)) };
        #[cfg(target_os = "emscripten")]
        let (w, h) = browser_framebuffer();
        ffi::InitWindow(w, h, c"别停电 · Keep the Lights On".as_ptr());
        if !ffi::IsWindowReady() || ffi::rlGetShaderIdDefault() == 0 {
            eprintln!("lights-on: the display could not be opened");
            std::process::exit(1);
        }
        // Open small, then grow to fit the screen: macOS refuses a window taller than its screen.
        if !KMS && !cfg!(target_os = "emscripten") && asked.is_none() && capture.is_none() {
            let m = ffi::GetCurrentMonitor();
            let (mw, mh) = (ffi::GetMonitorWidth(m), ffi::GetMonitorHeight(m));
            let k = ((mw as f32 * 0.8) / 640.0).min((mh as f32 * 0.8) / 480.0).max(1.0);
            let (ww, wh) = ((640.0 * k) as i32, (480.0 * k) as i32);
            ffi::SetWindowSize(ww, wh);
            ffi::SetWindowPosition((mw - ww) / 2, ((mh - wh) / 2).max(30));
        }
        // Panfrost stalls when a flush rewrites a buffer the GPU still reads: 24 buffers of
        // 4,096 quads in rotation keep every flush on a fresh one (kb raylib-perf 05.1).
        let mut batch = Box::new(ffi::rlLoadRenderBatch(24, 4096));
        ffi::rlSetRenderBatchActive(batch.as_mut());
        ffi::SetExitKey(0);
        ffi::SetTargetFPS(60);
        if !KMS && !cfg!(target_os = "emscripten") {
            ffi::SetWindowMinSize(320, 240);
        }
        batch
    };
    // Sound is a bonus: a device without audio still plays. The device opens once and stays open.
    let audio = capture.is_none()
        && !env_on("LIGHTS_ON_MUTE")
        && unsafe {
            ffi::InitAudioDevice();
            ffi::IsAudioDeviceReady()
        };
    let sounds = audio.then(sound::Sounds::new);
    let mut controls = input::Controls::new();
    let mut app = App::new(save::Save::load(), sounds);
    app.autopilot = env_on("LIGHTS_ON_AUTOPILOT");
    #[cfg(target_os = "emscripten")]
    let replay = script_int(c"globalThis.loReplay === true ? 1 : 0") == 1;
    #[cfg(not(target_os = "emscripten"))]
    let replay = false;
    app.autopilot |= replay;
    let mut frames_left = capture.as_ref().map(|_| setup_capture(&mut app, &controls));
    // The Store's icon and cover: drawn to the window's edges, with no letterbox.
    let poster = std::env::var("LIGHTS_ON_SCENE").ok().filter(|s| capture.is_some() && (s == "icon" || s == "cover"));
    // Every glyph the game uses, rasterized before the first frame.
    let _ = gfx::begin_frame();
    draw::seed();

    let profile = env_on("LIGHTS_ON_PROFILE");
    let (mut window_start, mut frames, mut sum, mut worst, mut most) = (0.0f64, 0u32, 0.0f32, 0.0f32, 0usize);
    let start = unsafe { ffi::GetTime() };
    #[cfg(target_os = "emscripten")]
    let mut framebuffer = unsafe { (ffi::GetScreenWidth(), ffi::GetScreenHeight()) };
    #[cfg(target_os = "emscripten")]
    let mut reported = None;
    while !unsafe { ffi::WindowShouldClose() } {
        #[cfg(target_os = "emscripten")]
        {
            let next = browser_framebuffer();
            if next != framebuffer {
                unsafe { ffi::SetWindowSize(next.0, next.1) };
                framebuffer = next;
            }
        }
        let dt = if capture.is_some() { 1.0 / 60.0 } else { unsafe { ffi::GetFrameTime() }.min(0.1) };
        let now = unsafe { ffi::GetTime() } - start;
        controls.poll(dt, now);
        let focused = KMS || replay || capture.is_some() || window_in_front();
        if !focused && app.screen == Screen::Night && app.paused.is_none() {
            app.paused = Some(0);
        }
        if capture.is_none() || frames_left.is_some_and(|n| n > 1) {
            app.update(dt, &controls);
        }
        #[cfg(target_os = "emscripten")]
        if reported != Some((app.screen, app.paused.is_some())) {
            unsafe extern "C" {
                fn emscripten_run_script(script: *const std::ffi::c_char);
            }
            let script =
                CString::new(format!("globalThis.loScreen?.('{:?}', {})", app.screen, app.paused.is_some())).unwrap();
            unsafe { emscripten_run_script(script.as_ptr()) };
            reported = Some((app.screen, app.paused.is_some()));
        }
        let view = gfx::begin_frame();
        let shake = if app.shake > 0.0 {
            ((app.time * 90.0).sin() * app.shake * 10.0, (app.time * 71.0).cos() * app.shake * 6.0)
        } else {
            (0.0, 0.0)
        };
        unsafe {
            ffi::BeginDrawing();
            ffi::ClearBackground(draw::clear_color(&app));
            ffi::BeginMode2D(gfx::camera(view, shake));
        }
        match &poster {
            Some(kind) => draw::poster(kind, 0.0),
            None => draw::draw(&app, &controls),
        }
        unsafe { ffi::EndMode2D() };
        if poster.is_none() {
            unsafe { ffi::BeginMode2D(gfx::camera(view, (0.0, 0.0))) };
            gfx::letterbox(gfx::rgb(0x070A18));
            unsafe { ffi::EndMode2D() };
        }
        let drawn = gfx::vertices();
        if let (Some(path), Some(n)) = (&capture, &mut frames_left) {
            *n -= 1;
            if *n == 0 {
                unsafe {
                    ffi::rlDrawRenderBatchActive();
                    let image = ffi::LoadImageFromScreen();
                    if let Ok(c) = CString::new(path.as_str()) {
                        ffi::ExportImage(image, c.as_ptr());
                    }
                    ffi::UnloadImage(image);
                    ffi::EndDrawing();
                }
                eprintln!("lights-on: {path}: about {drawn} vertices");
                break;
            }
        }
        unsafe { ffi::EndDrawing() };
        if profile {
            let ms = unsafe { ffi::GetFrameTime() } * 1000.0;
            frames += 1;
            sum += ms;
            worst = worst.max(ms);
            most = most.max(drawn);
            if now - window_start >= 3.0 {
                eprintln!(
                    "lights-on: frame {:.2} ms avg, {:.2} ms worst, {} vertices most",
                    sum / frames as f32,
                    worst,
                    most
                );
                (window_start, frames, sum, worst, most) = (now, 0, 0.0, 0.0, 0);
            }
        }
    }
    // Sounds go before the audio device, and textures before the window.
    drop(app);
    gfx::unload();
    unsafe {
        if audio {
            ffi::CloseAudioDevice();
        }
        ffi::rlSetRenderBatchActive(std::ptr::null_mut());
        ffi::rlUnloadRenderBatch(*batch.as_mut());
        ffi::CloseWindow();
    }
}

/// Puts the app in the scene a capture asks for. Returns the frames to draw first.
fn setup_capture(app: &mut App, c: &input::Controls) -> u32 {
    let scene = std::env::var("LIGHTS_ON_SCENE").unwrap_or_else(|_| "night".into());
    let n: u8 = env_num::<u8>("LIGHTS_ON_NIGHT").unwrap_or(1).clamp(1, nights::NIGHTS);
    let step = |app: &mut App, seconds: f32| {
        for _ in 0..(seconds * 60.0) as usize {
            app.update(1.0 / 60.0, c);
        }
    };
    // Plays until a "why" card of `kind` shows, the way `policy` plays.
    let play_until = |app: &mut App, policy: policy::Policy, kind: Option<WhyKind>| {
        for _ in 0..400 {
            if app.why.iter().any(|w| Some(w.kind) == kind) {
                return;
            }
            app.why.clear();
            let Some(s) = &app.state else { return };
            if s.outcome.is_some() {
                return;
            }
            for a in policy::next(s, policy) {
                app.act(a);
            }
        }
    };
    match scene.as_str() {
        "title" => {
            app.go(Screen::Title);
            step(app, 3.0);
        }
        "nights" => {
            app.go(Screen::Nights);
            app.night_sel = n;
            step(app, 1.0);
        }
        "tip" => {
            app.start_night(n);
            step(app, 0.5);
        }
        "night" | "pause" => {
            app.start_night(n);
            app.tip = false;
            step(app, 1.0);
            if scene == "pause" {
                app.paused = Some(0);
            }
        }
        "wait" => {
            // Everyone at the door wired: the half hour waits for START.
            app.start_night(n);
            app.tip = false;
            for _ in 0..10 {
                let Some(s) = &app.state else { break };
                if s.waiting().is_none() {
                    break;
                }
                for a in policy::next(s, policy::Policy::Lookahead) {
                    app.act(a);
                }
            }
            step(app, 2.0);
        }
        "trip" => {
            app.start_night(1);
            app.tip = false;
            app.sel = 0;
            play_until(app, policy::Policy::Glance, Some(WhyKind::Trip));
            step(app, 0.7);
        }
        "hot" | "smoke" => {
            // The third night's trap: a 32 A breaker on the 1.5 mm² old lane, and everyone on it.
            app.start_night(3);
            app.tip = false;
            app.sel = 0;
            for _ in 0..3 {
                app.act(rules::Action::Breaker(0));
            }
            let kind = if scene == "hot" { WhyKind::Hot } else { WhyKind::Smoke };
            for _ in 0..40 {
                if app.why.iter().any(|w| w.kind == kind)
                    || app.state.as_ref().is_none_or(|s| s.outcome.is_some() && kind == WhyKind::Hot)
                {
                    break;
                }
                app.why.clear();
                let waiting = app.state.as_ref().is_some_and(|s| s.waiting().is_some());
                app.act(if waiting { rules::Action::Place(0) } else { rules::Action::Run });
            }
            step(app, 0.7);
        }
        "result" | "fail" => {
            app.start_night(if scene == "fail" { 3 } else { n });
            app.tip = false;
            let policy = if scene == "fail" { policy::Policy::Glance } else { policy::Policy::Lookahead };
            play_until(app, policy, None);
            app.why.clear();
            step(app, 2.0);
            step(app, 3.0);
        }
        "icon" | "cover" => {}
        other => eprintln!("lights-on: unknown scene {other}"),
    }
    3
}
