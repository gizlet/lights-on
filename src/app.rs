//! Screens, buttons to actions, the night's events to effects, and saving.

use crate::input::{Button, Controls};
use crate::nights::{self, NIGHTS};
use crate::policy::{self, Policy};
use crate::rules::{self, Action, Event, Outcome, Refused, State, Status, TICKS};
use crate::save::Save;
use crate::sound::{Sfx, Sounds};
use crate::text;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Nights,
    Night,
    Result,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhyKind {
    Trip,
    Hot,
    Smoke,
}

/// A card explaining what just happened on a line, until A.
#[derive(Clone, Copy, Debug)]
pub struct Why {
    pub kind: WhyKind,
    pub line: usize,
    pub tick: u8,
    pub ma: u32,
}

/// A "SNAP!" over a line's pole.
pub struct Burst {
    pub line: usize,
    pub t: f32,
}

/// Rising text over a home on the street.
pub struct Floater {
    pub line: usize,
    /// The home's position on its street, or None for the pole.
    pub slot: Option<usize>,
    pub text: String,
    pub t: f32,
    pub good: bool,
}

pub struct Toast {
    pub text: String,
    pub t: f32,
    pub warn: bool,
}

pub struct App {
    pub screen: Screen,
    pub save: Save,
    pub state: Option<State>,
    /// The selected line.
    pub sel: usize,
    /// The night chosen on the night screen, 1-based.
    pub night_sel: u8,
    /// The selected menu entry (title, result).
    pub menu: usize,
    pub paused: Option<usize>,
    /// The night's tip card is open.
    pub tip: bool,
    pub why: Vec<Why>,
    /// Seconds since the last half hour was played.
    pub since_run: f32,
    pub time: f32,
    pub shake: f32,
    pub bursts: Vec<Burst>,
    pub floaters: Vec<Floater>,
    pub toast: Option<Toast>,
    /// The meters as shown, easing towards each line's current.
    pub meters: Vec<f32>,
    pub result_t: f32,
    pub autopilot: bool,
    auto_t: f32,
    pub sounds: Option<Sounds>,
}

impl App {
    pub fn new(save: Save, sounds: Option<Sounds>) -> App {
        let english = match save.lang.as_str() {
            "en" => true,
            "zh" => false,
            _ => std::env::var("GIZLET_LANG").is_ok_and(|l| l.starts_with("en")),
        };
        text::set_english(english);
        App {
            screen: Screen::Title,
            save,
            state: None,
            sel: 0,
            night_sel: 1,
            menu: 0,
            paused: None,
            tip: false,
            why: Vec::new(),
            since_run: 10.0,
            time: 0.0,
            shake: 0.0,
            bursts: Vec::new(),
            floaters: Vec::new(),
            toast: None,
            meters: Vec::new(),
            result_t: 0.0,
            autopilot: false,
            auto_t: 0.0,
            sounds,
        }
    }

    fn sfx(&self, s: Sfx) {
        if let Some(sounds) = &self.sounds {
            sounds.play(s);
        }
    }

    fn say(&mut self, text: impl Into<String>, warn: bool) {
        self.toast = Some(Toast { text: text.into(), t: 0.0, warn });
    }

    pub fn toggle_language(&mut self) {
        text::set_english(!text::english());
        self.save.lang = if text::english() { "en" } else { "zh" }.into();
        self.save.store();
        self.sfx(Sfx::Click);
    }

    pub fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.menu = 0;
        self.paused = None;
        if screen == Screen::Nights {
            self.night_sel =
                (1..=NIGHTS).rev().find(|&n| self.save.unlocked(n) && self.save.stars[n as usize - 1] < 3).unwrap_or(1);
        }
    }

    pub fn start_night(&mut self, n: u8) {
        let i = n as usize - 1;
        let seed = self.save.plays[i];
        self.save.plays[i] += 1;
        self.save.store();
        let state = State::new(nights::night(n, seed));
        self.meters = (0..state.lines.len()).map(|l| state.line_ma(l, 0) as f32).collect();
        self.sel = (0..state.lines.len()).find(|&l| state.open(l, 0)).unwrap_or(0);
        self.state = Some(state);
        self.night_sel = n;
        self.tip = true;
        self.why.clear();
        self.bursts.clear();
        self.floaters.clear();
        self.toast = None;
        self.since_run = 10.0;
        self.paused = None;
        self.screen = Screen::Night;
    }

    /// The half hour last played, while its outcome is still on show.
    pub fn last_tick(&self) -> Option<u8> {
        let s = self.state.as_ref()?;
        (s.tick > 0).then(|| s.tick - 1)
    }

    /// Whether `line`'s street is dark now: tripped in the half hour just played
    /// (for a moment), or smoking.
    pub fn row_dark(&self, line: usize) -> bool {
        let Some(s) = &self.state else { return false };
        let Some(t) = self.last_tick() else { return false };
        match s.lines[line].status[t as usize] {
            Status::Smoke => true,
            Status::Tripped => self.since_run < 1.8 || !self.why.is_empty() && self.why[0].line == line,
            _ => false,
        }
    }

    pub fn update(&mut self, dt: f32, c: &Controls) {
        self.time += dt;
        self.since_run += dt;
        self.shake = (self.shake - dt).max(0.0);
        for b in &mut self.bursts {
            b.t += dt;
        }
        self.bursts.retain(|b| b.t < 1.0);
        for f in &mut self.floaters {
            f.t += dt;
        }
        self.floaters.retain(|f| f.t < 1.6);
        if let Some(t) = &mut self.toast {
            t.t += dt;
            if t.t > 2.6 {
                self.toast = None;
            }
        }
        match self.screen {
            Screen::Title => self.title(c),
            Screen::Nights => self.nights(c),
            Screen::Night => self.night(dt, c),
            Screen::Result => self.result(dt, c),
        }
    }

    fn title(&mut self, c: &Controls) {
        if c.nav(Button::Up) || c.nav(Button::Down) {
            self.menu = 1 - self.menu.min(1);
            self.sfx(Sfx::Click);
        }
        if c.pressed(Button::Select) {
            self.toggle_language();
        }
        if c.pressed(Button::A) || c.pressed(Button::Start) {
            if self.menu == 0 {
                self.sfx(Sfx::Clunk);
                self.go(Screen::Nights);
            } else {
                self.toggle_language();
            }
        }
    }

    fn nights(&mut self, c: &Controls) {
        if c.nav(Button::Left) && self.night_sel > 1 {
            self.night_sel -= 1;
            self.sfx(Sfx::Click);
        }
        if c.nav(Button::Right) && self.night_sel < NIGHTS {
            self.night_sel += 1;
            self.sfx(Sfx::Click);
        }
        if c.pressed(Button::Select) {
            self.toggle_language();
        }
        if c.pressed(Button::A) || c.pressed(Button::Start) {
            if self.save.unlocked(self.night_sel) {
                self.sfx(Sfx::Clunk);
                self.start_night(self.night_sel);
            } else {
                self.sfx(Sfx::Deny);
                self.say(text::locked_night(), true);
            }
        }
        if c.pressed(Button::B) {
            self.go(Screen::Title);
        }
    }

    fn night(&mut self, dt: f32, c: &Controls) {
        let Some(s) = &self.state else { return };
        let tick = s.tick.min(TICKS - 1);
        let targets: Vec<f32> =
            (0..s.lines.len()).map(|l| if s.open(l, tick) { s.line_ma(l, tick) as f32 } else { 0.0 }).collect();
        for (m, t) in self.meters.iter_mut().zip(targets) {
            *m += (t - *m) * (1.0 - (-dt * 9.0).exp());
        }
        if let Some(sel) = self.paused {
            if c.nav(Button::Up) {
                self.paused = Some((sel + 3) % 4);
                self.sfx(Sfx::Click);
            }
            if c.nav(Button::Down) {
                self.paused = Some((sel + 1) % 4);
                self.sfx(Sfx::Click);
            }
            if c.pressed(Button::B) || c.pressed(Button::Select) || c.pressed(Button::Start) {
                self.paused = None;
            } else if c.pressed(Button::A) {
                match sel {
                    0 => self.paused = None,
                    1 => self.start_night(self.night_sel),
                    2 => self.toggle_language(),
                    _ => self.go(Screen::Title),
                }
            }
            return;
        }
        if c.pressed(Button::Select) {
            self.paused = Some(0);
            self.sfx(Sfx::Click);
            return;
        }
        if !self.why.is_empty() {
            let go = self.autopilot && self.since_run > 1.2
                || (c.pressed(Button::A) || c.pressed(Button::B)) && self.since_run > 0.5;
            if go {
                self.why.remove(0);
                self.sfx(Sfx::Click);
                if self.why.is_empty() && self.state.as_ref().is_some_and(|s| s.outcome.is_none()) {
                    self.say(text::electrician_resets(), false);
                }
            }
            return;
        }
        if self.tip {
            if self.autopilot
                || c.pressed(Button::A)
                || c.pressed(Button::B)
                || c.pressed(Button::Y)
                || c.pressed(Button::Start)
            {
                self.tip = false;
                self.sfx(Sfx::Click);
            }
            return;
        }
        if self.state.as_ref().is_some_and(|s| s.outcome.is_some()) {
            if self.since_run > 1.6 {
                self.finish();
            }
            return;
        }
        if self.autopilot {
            self.auto_t += dt;
            if self.auto_t > 0.5 {
                self.auto_t = 0.0;
                let actions = policy::next(self.state.as_ref().unwrap(), Policy::Lookahead);
                for a in actions {
                    if let Action::Place(l) | Action::Breaker(l) = a {
                        self.sel = l;
                    }
                    self.act(a);
                }
            }
            return;
        }
        let n = self.state.as_ref().unwrap().lines.len();
        if c.nav(Button::Left) || c.nav(Button::Up) {
            self.sel = (self.sel + n - 1) % n;
            self.sfx(Sfx::Click);
        }
        if c.nav(Button::Right) || c.nav(Button::Down) {
            self.sel = (self.sel + 1) % n;
            self.sfx(Sfx::Click);
        }
        if c.pressed(Button::Y) {
            self.tip = true;
        }
        if c.pressed(Button::A) {
            self.act(Action::Place(self.sel));
        } else if c.pressed(Button::B) {
            self.act(Action::Decline);
        } else if c.pressed(Button::X) {
            self.act(Action::Breaker(self.sel));
        } else if c.pressed(Button::Start) {
            self.act(Action::Run);
        }
    }

    /// Applies an action and turns what it did into sound, effects and cards.
    pub fn act(&mut self, a: Action) {
        let Some(s) = &mut self.state else { return };
        let result = s.apply(a);
        let line_name = |s: &State, l: usize| text::line_name(s.night.streets[l].name);
        match (a, result) {
            (_, Err(Refused::Over)) => {}
            (Action::Place(_), Err(Refused::Closed(_))) => {
                self.sfx(Sfx::Deny);
                self.say(text::refused_closed(), true);
            }
            (Action::Place(_) | Action::Decline, Err(_)) => self.sfx(Sfx::Deny),
            (Action::Breaker(_), Err(_)) => {
                self.sfx(Sfx::Deny);
                self.say(text::refused_locked(), true);
            }
            (Action::Run, Err(_)) => {
                self.sfx(Sfx::Deny);
                self.say(text::refused_waiting(), true);
            }
            (Action::Place(l), Ok(())) => {
                let slot = s.homes_on(l).count().saturating_sub(1);
                let home = s.homes.last().map(|h| h.home.id).unwrap_or(0);
                self.floaters.push(Floater {
                    line: l,
                    slot: Some(slot),
                    text: text::home_short(home).into(),
                    t: 0.0,
                    good: true,
                });
                self.sfx(Sfx::Clunk);
            }
            (Action::Decline, Ok(())) => {
                self.sfx(Sfx::Deny);
                self.say(format!("{} -{}", text::goodwill(), rules::DECLINE_COST), true);
            }
            (Action::Breaker(l), Ok(())) => {
                let msg = text::breaker_set(line_name(s, l), &rules::rating(s.lines[l].breaker));
                self.sfx(Sfx::Clunk);
                self.say(msg, false);
            }
            (Action::Run, Ok(())) => {
                self.since_run = 0.0;
                let tick = s.tick - 1;
                let events = s.events.clone();
                let mut loud = false;
                for e in events {
                    match e {
                        Event::Tripped { line, ma } => {
                            self.bursts.push(Burst { line, t: 0.0 });
                            self.why.push(Why { kind: WhyKind::Trip, line, tick, ma });
                            self.shake = 0.35;
                            loud = true;
                        }
                        Event::Hot { line, ma } => {
                            self.why.push(Why { kind: WhyKind::Hot, line, tick, ma });
                            loud = true;
                        }
                        Event::Smoke { line, ma } => {
                            self.bursts.push(Burst { line, t: 0.0 });
                            self.why.push(Why { kind: WhyKind::Smoke, line, tick, ma });
                            self.shake = 0.5;
                            loud = true;
                        }
                        Event::On { line, home, app } => {
                            let s = self.state.as_ref().unwrap();
                            let slot = home.and_then(|h| s.homes_on(line).position(|(i, _)| i == h));
                            let text = format!("+{} A", rules::amps(app.ma()));
                            let _ = s;
                            self.floaters.push(Floater { line, slot, text, t: 0.0, good: true });
                        }
                        Event::Opened { line } => {
                            let msg =
                                text::opened(text::line_name(self.state.as_ref().unwrap().night.streets[line].name));
                            self.say(msg, false);
                        }
                    }
                }
                let s = self.state.as_ref().unwrap();
                let hot = self.why.iter().any(|w| w.kind != WhyKind::Trip);
                if hot {
                    self.sfx(Sfx::Sizzle);
                }
                if self.why.iter().any(|w| w.kind != WhyKind::Hot) {
                    self.sfx(Sfx::Snap);
                }
                if !loud {
                    self.sfx(Sfx::Tick);
                }
                // A newcomer for a line that is not live: select a live one.
                if !s.open(self.sel, s.tick.min(TICKS - 1)) {
                    self.sel = (0..s.lines.len()).find(|&l| s.open(l, s.tick.min(TICKS - 1))).unwrap_or(0);
                }
            }
        }
    }

    fn finish(&mut self) {
        let Some(s) = &self.state else { return };
        let n = s.night.number as usize - 1;
        let stars = s.stars();
        let won = s.outcome.is_some_and(Outcome::won);
        self.save.stars[n] = self.save.stars[n].max(stars);
        self.save.store();
        self.screen = Screen::Result;
        self.result_t = 0.0;
        self.menu = 0;
        self.sfx(if won { Sfx::Chime } else { Sfx::Deny });
    }

    /// The result screen's buttons: next night (after a win, before the last), again, nights.
    pub fn result_menu(&self) -> Vec<&'static str> {
        let Some(s) = &self.state else { return vec![] };
        let mut m = Vec::new();
        if s.outcome.is_some_and(Outcome::won) && s.night.number < NIGHTS {
            m.push(text::next_night());
        }
        m.push(text::retry());
        m.push(text::nights_menu());
        m
    }

    fn result(&mut self, dt: f32, c: &Controls) {
        self.result_t += dt;
        let menu = self.result_menu();
        if c.nav(Button::Left) && self.menu > 0 {
            self.menu -= 1;
            self.sfx(Sfx::Click);
        }
        if c.nav(Button::Right) && self.menu + 1 < menu.len() {
            self.menu += 1;
            self.sfx(Sfx::Click);
        }
        if c.pressed(Button::Select) {
            self.toggle_language();
        }
        if self.result_t < 0.6 {
            return;
        }
        let choose = c.pressed(Button::A) || c.pressed(Button::Start) || self.autopilot && self.result_t > 2.5;
        if choose {
            let pick = menu[self.menu.min(menu.len() - 1)];
            let n = self.night_sel;
            if pick == text::next_night() {
                self.start_night(n + 1);
            } else if pick == text::retry() {
                self.start_night(n);
            } else {
                self.go(Screen::Nights);
            }
        } else if c.pressed(Button::B) {
            self.go(Screen::Nights);
        }
    }
}
