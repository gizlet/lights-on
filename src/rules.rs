//! One night's rules, as pure functions of the state and the player's actions:
//! no raylib, no clock and no randomness, so the same night and the same
//! actions always end the same way. DESIGN.md has the rules and their sources:
//!
//! - K1: an appliance draws I = P / U, at U = 220 V;
//! - K2: the homes on one line draw the sum of their currents;
//! - K3: a breaker trips when its line draws more than its rating;
//! - K4: a wire carries no more than its capacity, so a breaker larger than
//!   that lets it overheat instead of tripping.

use crate::nights::{App, Arrival, Home, Night};

pub const VOLTS: u32 = 220;
/// Half hours in a night, 18:00 to 24:00.
pub const TICKS: u8 = 12;
/// Standard breaker ratings in mA, which X cycles through.
pub const BREAKERS: [u32; 4] = [16_000, 20_000, 25_000, 32_000];
pub const DECLINE_COST: i32 = 2;
/// Half hours in a row a wire may overheat before it smokes.
pub const SMOKE_AFTER: u8 = 2;
/// What a surprise plugs in.
pub const SURPRISE: App = App::Heater;

/// K1: the current in mA of `watts` at 220 V, rounded.
pub const fn amps_ma(watts: u32) -> u32 {
    (watts * 1000 + VOLTS / 2) / VOLTS
}

/// Milliamps as amps with one decimal: `22.2`.
pub fn amps(ma: u32) -> String {
    let tenths = (ma + 50) / 100;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// A breaker rating in whole amps: `16`.
pub fn rating(ma: u32) -> String {
    format!("{}", ma / 1000)
}

/// The start of half hour `tick`: `19:30`.
pub fn clock(tick: u8) -> String {
    format!("{}:{}", 18 + tick / 2, if tick % 2 == 1 { "30" } else { "00" })
}

/// What happened on a line during a half hour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// Not played yet.
    #[default]
    Ahead,
    /// The line was not switched on yet.
    Off,
    Lit,
    Tripped,
    Hot,
    Smoke,
}

#[derive(Clone, Debug)]
pub struct Line {
    /// The breaker's rating in mA.
    pub breaker: u32,
    /// Half hours in a row the wire has overheated.
    pub heat: u8,
    pub status: [Status; TICKS as usize],
    /// The current each played half hour drew, in mA.
    pub drawn: [u32; TICKS as usize],
}

/// A home on the street: a resident, a newcomer wired to a line, or a
/// newcomer who was turned away (`line` is `None`).
#[derive(Clone, Debug)]
pub struct Placed {
    pub home: Home,
    pub line: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Wire the newcomer at the door to a line.
    Place(usize),
    /// Turn the newcomer at the door away.
    Decline,
    /// Fit a line's next breaker size (third night).
    Breaker(usize),
    /// Play the half hour.
    Run,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The night is over.
    Over,
    NobodyWaiting,
    /// The line is switched on at this half hour.
    Closed(u8),
    /// A newcomer is still at the door.
    Waiting,
    /// Breakers cannot be changed tonight.
    Locked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Tripped {
        line: usize,
        ma: u32,
    },
    Hot {
        line: usize,
        ma: u32,
    },
    Smoke {
        line: usize,
        ma: u32,
    },
    /// A big appliance (`home`) or a surprise heater (`home` None) switched on and the line held.
    On {
        line: usize,
        home: Option<usize>,
        app: App,
    },
    Opened {
        line: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Midnight with goodwill left.
    Lit,
    /// Goodwill ran out.
    Fired,
    /// A wire smoked.
    Smoke(usize),
}

impl Outcome {
    pub fn won(self) -> bool {
        self == Outcome::Lit
    }
}

/// One part of a line's current during a half hour, for the "why" card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// The home in `State::homes`, or None for a surprise heater.
    pub home: Option<usize>,
    pub app: App,
    pub ma: u32,
}

#[derive(Clone, Debug)]
pub struct State {
    pub night: Night,
    /// The half hour about to be played; `TICKS` once the night is over.
    pub tick: u8,
    pub lines: Vec<Line>,
    /// Residents first, then newcomers as they come.
    pub homes: Vec<Placed>,
    /// Newcomers at the door, first first: indices into `night.arrivals`.
    pub queue: Vec<usize>,
    /// Arrivals that have come to the door so far.
    seen: usize,
    pub goodwill: i32,
    pub trips: u32,
    pub hot: u32,
    pub declined: u32,
    pub outcome: Option<Outcome>,
    /// What the last half hour did.
    pub events: Vec<Event>,
    /// K2 as written. A test turns it off to check that the outcome follows from it.
    pub(crate) sum_rule: bool,
}

impl State {
    pub fn new(night: Night) -> State {
        let lines = night
            .streets
            .iter()
            .map(|s| Line { breaker: s.breaker, heat: 0, status: Default::default(), drawn: Default::default() })
            .collect();
        let homes = night
            .streets
            .iter()
            .enumerate()
            .flat_map(|(l, s)| s.homes.iter().map(move |h| Placed { home: h.clone(), line: Some(l) }))
            .collect();
        let goodwill = night.goodwill;
        let mut s = State {
            night,
            tick: 0,
            lines,
            homes,
            queue: Vec::new(),
            seen: 0,
            goodwill,
            trips: 0,
            hot: 0,
            declined: 0,
            outcome: None,
            events: Vec::new(),
            sum_rule: true,
        };
        s.admit();
        s
    }

    fn admit(&mut self) {
        while let Some(a) = self.night.arrivals.get(self.seen) {
            if a.tick > self.tick {
                break;
            }
            self.queue.push(self.seen);
            self.seen += 1;
        }
    }

    pub fn iz(&self, line: usize) -> u32 {
        self.night.streets[line].gauge.iz()
    }

    pub fn open(&self, line: usize, tick: u8) -> bool {
        tick >= self.night.streets[line].opens
    }

    /// The newcomer at the door.
    pub fn waiting(&self) -> Option<&Arrival> {
        self.queue.first().map(|&a| &self.night.arrivals[a])
    }

    /// The newcomer after the one at the door, shown as "next".
    pub fn upcoming(&self) -> Option<&Arrival> {
        self.queue.get(1).map(|&a| &self.night.arrivals[a]).or_else(|| self.night.arrivals.get(self.seen))
    }

    pub fn homes_on(&self, line: usize) -> impl Iterator<Item = (usize, &Placed)> {
        self.homes.iter().enumerate().filter(move |(_, h)| h.line == Some(line))
    }

    fn surprise_ma(&self, line: usize, tick: u8) -> u32 {
        self.night.surprises.iter().filter(|s| s.line == line && s.tick == tick).map(|_| SURPRISE.ma()).sum()
    }

    /// K2: what `line` draws during `tick`, with `extra` on it too.
    pub fn line_ma_with(&self, line: usize, tick: u8, extra: Option<&Home>) -> u32 {
        let parts = self
            .homes_on(line)
            .map(|(_, h)| h.home.ma(tick))
            .chain(extra.map(|h| h.ma(tick)))
            .chain(std::iter::once(self.surprise_ma(line, tick)));
        if self.sum_rule {
            parts.sum()
        } else {
            parts.max().unwrap_or(0)
        }
    }

    pub fn line_ma(&self, line: usize, tick: u8) -> u32 {
        self.line_ma_with(line, tick, None)
    }

    /// What `line` will draw each half hour, as things stand, with `extra` on it too.
    pub fn forecast(&self, line: usize, extra: Option<&Home>) -> [u32; TICKS as usize] {
        std::array::from_fn(|t| if self.open(line, t as u8) { self.line_ma_with(line, t as u8, extra) } else { 0 })
    }

    /// The most `line` will draw from now to midnight with `extra` on it, and when.
    pub fn peak(&self, line: usize, extra: Option<&Home>) -> (u32, u8) {
        (self.tick..TICKS)
            .filter(|&t| self.open(line, t))
            .map(|t| (self.line_ma_with(line, t, extra), t))
            .fold((0, self.tick), |best, now| if now.0 > best.0 { now } else { best })
    }

    /// Whether `home`, wired to `line` from `from`, keeps it within its breaker and
    /// its wire until midnight.
    pub fn fits_from(&self, line: usize, home: &Home, from: u8) -> bool {
        let limit = self.lines[line].breaker.min(self.iz(line));
        self.open(line, from) && (from..TICKS).all(|t| self.line_ma_with(line, t, Some(home)) <= limit)
    }

    /// The parts of `line`'s current during `tick` that switched on then, and
    /// what was already on before them.
    pub fn breakdown(&self, line: usize, tick: u8) -> (u32, Vec<Part>) {
        let mut parts: Vec<Part> = self
            .homes_on(line)
            .flat_map(|(i, h)| {
                h.home.loads.iter().filter(move |l| l.from == tick).map(move |l| Part {
                    home: Some(i),
                    app: l.app,
                    ma: l.app.ma(),
                })
            })
            .collect();
        for s in self.night.surprises.iter().filter(|s| s.line == line && s.tick == tick) {
            let _ = s;
            parts.push(Part { home: None, app: SURPRISE, ma: SURPRISE.ma() });
        }
        let total = self.line_ma(line, tick);
        let new: u32 = parts.iter().map(|p| p.ma).sum();
        (total.saturating_sub(new), parts)
    }

    pub fn apply(&mut self, action: Action) -> Result<(), Refused> {
        if self.outcome.is_some() {
            return Err(Refused::Over);
        }
        match action {
            Action::Place(line) => {
                let Some(&a) = self.queue.first() else { return Err(Refused::NobodyWaiting) };
                let opens = self.night.streets[line].opens;
                if self.tick < opens {
                    return Err(Refused::Closed(opens));
                }
                let home = self.night.arrivals[a].home.clone();
                self.homes.push(Placed { home, line: Some(line) });
                self.queue.remove(0);
            }
            Action::Decline => {
                let Some(&a) = self.queue.first() else { return Err(Refused::NobodyWaiting) };
                let home = self.night.arrivals[a].home.clone();
                self.homes.push(Placed { home, line: None });
                self.queue.remove(0);
                self.declined += 1;
                self.goodwill -= DECLINE_COST;
                if self.goodwill <= 0 {
                    self.outcome = Some(Outcome::Fired);
                }
            }
            Action::Breaker(line) => {
                if !self.night.breakers {
                    return Err(Refused::Locked);
                }
                let b = &mut self.lines[line].breaker;
                let i = BREAKERS.iter().position(|r| r == b).unwrap_or(0);
                *b = BREAKERS[(i + 1) % BREAKERS.len()];
            }
            Action::Run => {
                if !self.queue.is_empty() {
                    return Err(Refused::Waiting);
                }
                self.run();
            }
        }
        Ok(())
    }

    /// K3 and K4 for one half hour on every line.
    fn run(&mut self) {
        let t = self.tick;
        let at = t as usize;
        self.events.clear();
        for l in 0..self.lines.len() {
            let opens = self.night.streets[l].opens;
            if t < opens {
                self.lines[l].status[at] = Status::Off;
                continue;
            }
            if t == opens && t > 0 {
                self.events.push(Event::Opened { line: l });
            }
            let ma = self.line_ma(l, t);
            let iz = self.iz(l);
            let homes = self.homes_on(l).count() as i32;
            let switched: Vec<(Option<usize>, App)> = {
                let (_, parts) = self.breakdown(l, t);
                parts.into_iter().filter(|p| p.app.big()).map(|p| (p.home, p.app)).collect()
            };
            let line = &mut self.lines[l];
            line.drawn[at] = ma;
            if ma > line.breaker {
                line.status[at] = Status::Tripped;
                line.heat = 0;
                self.trips += 1;
                self.goodwill -= homes;
                self.events.push(Event::Tripped { line: l, ma });
            } else if ma > iz {
                line.heat += 1;
                self.hot += 1;
                if line.heat >= SMOKE_AFTER {
                    line.status[at] = Status::Smoke;
                    self.outcome = Some(Outcome::Smoke(l));
                    self.events.push(Event::Smoke { line: l, ma });
                } else {
                    line.status[at] = Status::Hot;
                    self.events.push(Event::Hot { line: l, ma });
                }
            } else {
                line.heat = 0;
                line.status[at] = Status::Lit;
                for (home, app) in switched {
                    self.events.push(Event::On { line: l, home, app });
                }
            }
        }
        self.tick += 1;
        if self.outcome.is_some() {
            return;
        }
        if self.goodwill <= 0 {
            self.outcome = Some(Outcome::Fired);
        } else if self.tick >= TICKS {
            self.outcome = Some(Outcome::Lit);
        } else {
            self.admit();
        }
    }

    /// Three for a night without a trip, a hot wire or anyone turned away, two
    /// without a trip or a hot wire, one for reaching midnight.
    pub fn stars(&self) -> u8 {
        match self.outcome {
            Some(Outcome::Lit) if self.trips == 0 && self.hot == 0 && self.declined == 0 => 3,
            Some(Outcome::Lit) if self.trips == 0 && self.hot == 0 => 2,
            Some(Outcome::Lit) => 1,
            _ => 0,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::nights::{self, Gauge, Load, Look, Street};

    const LOCUST: usize = 0;
    const RIVERSIDE: usize = 1;

    /// A night of one street drawing `loads` all night, and no newcomers.
    pub(crate) fn one_street(gauge: Gauge, breaker: u32, loads: &[App]) -> Night {
        let mut n = nights::base(1);
        n.streets = vec![Street {
            name: 0,
            gauge,
            breaker,
            opens: 0,
            homes: loads
                .iter()
                .enumerate()
                .map(|(i, &app)| Home { id: i as u8, look: Look::House, loads: vec![Load { app, from: 0, to: TICKS }] })
                .collect(),
        }];
        n.arrivals.clear();
        n
    }

    #[test]
    fn k1_kettle_draws_8_2_amps() {
        assert_eq!(App::Kettle.ma(), 8_182);
        assert_eq!(amps(App::Kettle.ma()), "8.2");
        assert_eq!(App::Hairdryer.ma(), 5_000);
        assert_eq!(App::Heater.ma(), 9_091);
    }

    #[test]
    fn k2_branch_currents_add() {
        let mut s = State::new(nights::base(1));
        assert_eq!(s.line_ma(LOCUST, 0), 12_000);
        s.apply(Action::Place(LOCUST)).unwrap();
        assert_eq!(s.line_ma(LOCUST, 0), 14_000);
        assert_eq!(s.line_ma(LOCUST, 2), 22_182);
        assert_eq!(amps(s.line_ma(LOCUST, 2)), "22.2");
        let (before, parts) = s.breakdown(LOCUST, 2);
        assert_eq!((before, parts.len(), parts[0].app), (14_000, 1, App::Kettle));
    }

    #[test]
    fn k3_trips_only_above_rating() {
        let at_rating = one_street(Gauge::Mm1_5, 16_000, &[App::Basics; 4]);
        let mut s = State::new(at_rating.clone());
        assert_eq!(s.line_ma(0, 0), 16_000);
        s.apply(Action::Run).unwrap();
        assert_eq!(s.lines[0].status[0], Status::Lit);

        let mut over = at_rating;
        over.streets[0].homes[0].loads.push(Load { app: App::Other(22), from: 0, to: TICKS });
        let mut s = State::new(over);
        assert_eq!(s.line_ma(0, 0), 16_100);
        s.apply(Action::Run).unwrap();
        assert_eq!(s.lines[0].status[0], Status::Tripped);
        assert_eq!(s.goodwill, 10 - 4, "every home on the tripped line loses one goodwill");
    }

    #[test]
    fn k4_big_breaker_overheats_thin_wire() {
        let mut s = State::new(one_street(Gauge::Mm1_5, 25_000, &[App::Basics; 5]));
        s.apply(Action::Run).unwrap();
        assert_eq!(s.lines[0].status[0], Status::Hot);
        assert_eq!(s.outcome, None);
        s.apply(Action::Run).unwrap();
        assert_eq!(s.lines[0].status[1], Status::Smoke);
        assert_eq!(s.outcome, Some(Outcome::Smoke(0)));

        let mut s = State::new(one_street(Gauge::Mm1_5, 16_000, &[App::Basics; 5]));
        s.apply(Action::Run).unwrap();
        s.apply(Action::Run).unwrap();
        assert_eq!(&s.lines[0].status[..2], &[Status::Tripped, Status::Tripped]);
        assert_ne!(s.outcome, Some(Outcome::Smoke(0)), "a breaker the wire allows trips instead");
    }

    fn first_night_with_wang_on(line: usize) -> State {
        let mut s = State::new(nights::base(1));
        s.apply(Action::Place(line)).unwrap();
        for _ in 0..3 {
            s.apply(Action::Run).unwrap();
            while !s.queue.is_empty() {
                s.apply(Action::Place(LOCUST)).unwrap();
            }
        }
        s
    }

    #[test]
    fn replay_kettle_locust_vs_riverside() {
        let locust = first_night_with_wang_on(LOCUST);
        let riverside = first_night_with_wang_on(RIVERSIDE);
        assert_eq!(locust.lines[LOCUST].status[2], Status::Tripped);
        assert!(locust.events.contains(&Event::Tripped { line: LOCUST, ma: 24_182 }));
        assert_eq!(riverside.trips, 0);
        assert_eq!(riverside.lines[RIVERSIDE].drawn[2], 16_182);
        assert_eq!(
            riverside.goodwill - locust.goodwill,
            5,
            "the old lane's three homes, Grandpa Zhang and Auntie Wang"
        );
    }

    #[test]
    fn replay_rule_changed_outcome_changes() {
        let mut s = State::new(nights::base(1));
        s.sum_rule = false;
        s.apply(Action::Place(LOCUST)).unwrap();
        for _ in 0..3 {
            s.apply(Action::Run).unwrap();
            while !s.queue.is_empty() {
                s.apply(Action::Place(LOCUST)).unwrap();
            }
        }
        assert_eq!(s.trips, 0, "with only the biggest home counted, the kettle no longer trips the old lane");
    }

    #[test]
    fn closed_lines_and_the_door_are_respected() {
        let mut s = State::new(nights::base(2));
        assert_eq!(s.apply(Action::Place(2)), Err(Refused::Closed(4)));
        assert_eq!(s.apply(Action::Run), Err(Refused::Waiting));
        assert_eq!(s.apply(Action::Breaker(0)), Err(Refused::Locked));
        s.apply(Action::Decline).unwrap();
        assert_eq!((s.goodwill, s.declined), (12 - DECLINE_COST, 1));
        assert_eq!(s.apply(Action::Decline), Err(Refused::NobodyWaiting));
    }

    #[test]
    fn breakers_cycle_through_the_standard_sizes() {
        let mut s = State::new(nights::base(3));
        for want in [25_000, 32_000, 16_000, 20_000] {
            s.apply(Action::Breaker(2)).unwrap();
            assert_eq!(s.lines[2].breaker, want);
        }
    }

    #[test]
    fn clock_and_amps_read_as_on_screen() {
        assert_eq!((clock(0), clock(3), clock(12)), ("18:00".into(), "19:30".into(), "24:00".into()));
        assert_eq!((amps(16_000), amps(16_182), amps(9_545)), ("16.0".into(), "16.2".into(), "9.5".into()));
    }
}
