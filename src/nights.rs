//! The three nights: the streets, the homes already on them, the newcomers
//! who knock during the night and the appliances each of them switches on.
//!
//! Every play of a night after the first is a seeded variation: big
//! appliances switch on half an hour earlier or later. A variation is only
//! used if a perfect night exists for it (`policy::solve`); otherwise the next
//! seed is tried, and the hand-made night is the last resort.

use crate::rules::{amps_ma, BREAKERS, TICKS};

/// An appliance and its power at 220 V.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum App {
    /// Lights, TV and fridge of an old household, as one load.
    Basics,
    /// Lights and freezer of a small shop, as one load.
    ShopBasics,
    Lights,
    Fridge,
    RiceCooker,
    Hairdryer,
    Aircon,
    Kettle,
    Heater,
    Induction,
    WaterHeater,
    /// Anything else, by its watts (tests).
    #[allow(dead_code)]
    Other(u32),
}

impl App {
    pub const fn watts(self) -> u32 {
        match self {
            App::Basics => 880,
            App::ShopBasics => 660,
            App::Lights => 440,
            App::Fridge => 330,
            App::RiceCooker => 880,
            App::Hairdryer => 1100,
            App::Aircon => 1320,
            App::Kettle => 1800,
            App::Heater => 2000,
            App::Induction => 2100,
            App::WaterHeater => 2200,
            App::Other(w) => w,
        }
    }

    /// K1: the current in mA at 220 V.
    pub const fn ma(self) -> u32 {
        amps_ma(self.watts())
    }

    /// Big enough to announce when it switches on.
    pub const fn big(self) -> bool {
        self.watts() >= 1000
    }
}

/// A copper wire's cross-section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gauge {
    Mm1_5,
    Mm2_5,
    Mm4,
}

impl Gauge {
    /// K4: current-carrying capacity in mA of a PVC-insulated copper cable with two
    /// loaded conductors, installation method B1 (IEC 60364-5-52, table B.52.2).
    pub const fn iz(self) -> u32 {
        match self {
            Gauge::Mm1_5 => 17_500,
            Gauge::Mm2_5 => 24_000,
            Gauge::Mm4 => 32_000,
        }
    }

    /// The largest standard breaker the wire allows: rating ≤ capacity (IEC 60364-4-43, 433.1).
    pub fn max_breaker(self) -> u32 {
        BREAKERS.iter().copied().filter(|&b| b <= self.iz()).max().unwrap_or(BREAKERS[0])
    }

    pub const fn label(self) -> &'static str {
        match self {
            Gauge::Mm1_5 => "1.5",
            Gauge::Mm2_5 => "2.5",
            Gauge::Mm4 => "4",
        }
    }
}

/// How a home is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    House,
    Shop,
    Flat,
}

/// An appliance switched on for the half hours `from..to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Load {
    pub app: App,
    pub from: u8,
    pub to: u8,
}

impl Load {
    pub const fn on(&self, tick: u8) -> bool {
        self.from <= tick && tick < self.to
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    /// Its name in `text::home_name`.
    pub id: u8,
    pub look: Look,
    pub loads: Vec<Load>,
}

impl Home {
    /// K2 within a home: what it draws in mA during half hour `tick`.
    pub fn ma(&self, tick: u8) -> u32 {
        self.loads.iter().filter(|l| l.on(tick)).map(|l| l.app.ma()).sum()
    }
}

#[derive(Clone, Debug)]
pub struct Street {
    /// Its name in `text::line_name`.
    pub name: u8,
    pub gauge: Gauge,
    /// The breaker's rating in mA at dusk.
    pub breaker: u32,
    /// The half hour it is switched on: newcomers can be wired to it from then.
    pub opens: u8,
    pub homes: Vec<Home>,
}

/// A newcomer at the door at half hour `tick`.
#[derive(Clone, Debug)]
pub struct Arrival {
    pub tick: u8,
    pub home: Home,
}

/// Someone already on `line` plugs in a heater for half hour `tick`. Shown in
/// the forecast from dusk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surprise {
    pub line: usize,
    pub tick: u8,
}

#[derive(Clone, Debug)]
pub struct Night {
    /// 1, 2 or 3.
    pub number: u8,
    pub seed: u32,
    pub streets: Vec<Street>,
    /// In order of arrival.
    pub arrivals: Vec<Arrival>,
    pub surprises: Vec<Surprise>,
    pub goodwill: i32,
    /// Cards show watts instead of amps.
    pub watts: bool,
    /// X swaps breakers.
    pub breakers: bool,
}

pub const NIGHTS: u8 = 3;

const ALL: (u8, u8) = (0, TICKS);

fn home(id: u8, look: Look, loads: &[(App, (u8, u8))]) -> Home {
    Home { id, look, loads: loads.iter().map(|&(app, (from, to))| Load { app, from, to }).collect() }
}

fn from(tick: u8) -> (u8, u8) {
    (tick, TICKS)
}

fn arrival(tick: u8, home: Home) -> Arrival {
    Arrival { tick, home }
}

// Names in text::home_name.
const ZHAO: u8 = 0;
const QIAN: u8 = 1;
const SUN: u8 = 2;
const ZHOU: u8 = 3;
const CORNER_SHOP: u8 = 4;
const BARBER: u8 = 5;
const NOODLES: u8 = 6;
const NET_CAFE: u8 = 7;
const AUNTIE_WANG: u8 = 8;
const GRANDPA_ZHANG: u8 = 9;
const TEACHER_LI: u8 = 10;
const BUBBLE_TEA: u8 = 11;
const NEWLYWEDS: u8 = 12;
const CAT_CAFE: u8 = 13;
const NIGHT_SNACKS: u8 = 14;
const CHUBBY: u8 = 15;
const BUNS: u8 = 16;
const LIVESTREAM: u8 = 17;
const GRANDSON: u8 = 18;

// Names in text::line_name.
const LOCUST: u8 = 0;
const RIVERSIDE: u8 = 1;
const NEW_VILLAGE: u8 = 2;

fn old_lane(extra: Option<Home>) -> Street {
    let mut homes = vec![
        home(ZHAO, Look::House, &[(App::Basics, ALL)]),
        home(QIAN, Look::House, &[(App::Basics, ALL)]),
        home(SUN, Look::House, &[(App::Basics, ALL)]),
    ];
    homes.extend(extra);
    Street { name: LOCUST, gauge: Gauge::Mm1_5, breaker: 16_000, opens: 0, homes }
}

/// The hand-made nights, before any variation.
pub fn base(number: u8) -> Night {
    use App::*;
    match number {
        1 => Night {
            number,
            seed: 0,
            streets: vec![
                old_lane(None),
                Street {
                    name: RIVERSIDE,
                    gauge: Gauge::Mm2_5,
                    breaker: 20_000,
                    opens: 0,
                    homes: vec![
                        home(CORNER_SHOP, Look::Shop, &[(ShopBasics, ALL)]),
                        home(BARBER, Look::Shop, &[(ShopBasics, ALL)]),
                    ],
                },
            ],
            arrivals: vec![
                arrival(0, home(AUNTIE_WANG, Look::House, &[(Lights, ALL), (Kettle, (2, 3))])),
                arrival(1, home(GRANDPA_ZHANG, Look::House, &[(Lights, from(1))])),
                arrival(3, home(NOODLES, Look::Shop, &[(Lights, from(3)), (Induction, (3, 5))])),
                arrival(5, home(TEACHER_LI, Look::House, &[(Lights, from(5)), (Aircon, from(6))])),
            ],
            surprises: vec![],
            goodwill: 10,
            watts: false,
            breakers: false,
        },
        2 => Night {
            number,
            seed: 0,
            streets: vec![
                old_lane(None),
                Street {
                    name: RIVERSIDE,
                    gauge: Gauge::Mm2_5,
                    breaker: 20_000,
                    opens: 0,
                    homes: vec![
                        home(CORNER_SHOP, Look::Shop, &[(ShopBasics, ALL)]),
                        home(BARBER, Look::Shop, &[(ShopBasics, ALL), (Hairdryer, (0, 4))]),
                    ],
                },
                Street { name: NEW_VILLAGE, gauge: Gauge::Mm4, breaker: 25_000, opens: 4, homes: vec![] },
            ],
            arrivals: vec![
                arrival(0, home(BUBBLE_TEA, Look::Shop, &[(Lights, ALL), (Fridge, ALL)])),
                arrival(1, home(NEWLYWEDS, Look::Flat, &[(Lights, from(1)), (Hairdryer, (2, 3))])),
                arrival(4, home(NET_CAFE, Look::Shop, &[(ShopBasics, from(4)), (Aircon, from(6))])),
                arrival(5, home(TEACHER_LI, Look::House, &[(Lights, from(5)), (WaterHeater, (8, 10))])),
                arrival(6, home(CAT_CAFE, Look::Shop, &[(Lights, from(6)), (Aircon, from(6))])),
                arrival(9, home(NIGHT_SNACKS, Look::Shop, &[(Lights, from(9)), (RiceCooker, (9, 11))])),
            ],
            surprises: vec![Surprise { line: 1, tick: 7 }],
            goodwill: 12,
            watts: true,
            breakers: false,
        },
        _ => Night {
            number: 3,
            seed: 0,
            streets: vec![
                old_lane(Some(home(ZHOU, Look::House, &[(Lights, ALL)]))),
                Street {
                    name: RIVERSIDE,
                    gauge: Gauge::Mm2_5,
                    breaker: 20_000,
                    opens: 0,
                    homes: vec![
                        home(CORNER_SHOP, Look::Shop, &[(ShopBasics, ALL)]),
                        home(BARBER, Look::Shop, &[(ShopBasics, ALL), (Hairdryer, (0, 4))]),
                        home(NOODLES, Look::Shop, &[(Lights, ALL), (Induction, (4, 6))]),
                    ],
                },
                Street {
                    name: NEW_VILLAGE,
                    gauge: Gauge::Mm4,
                    breaker: 20_000,
                    opens: 0,
                    homes: vec![home(NET_CAFE, Look::Shop, &[(ShopBasics, ALL), (Aircon, ALL)])],
                },
            ],
            arrivals: vec![
                arrival(0, home(CHUBBY, Look::House, &[(Lights, ALL), (Kettle, (1, 2))])),
                arrival(1, home(BUNS, Look::Shop, &[(ShopBasics, from(1)), (RiceCooker, (2, 4))])),
                arrival(3, home(LIVESTREAM, Look::Flat, &[(Lights, from(3)), (Aircon, from(3))])),
                arrival(5, home(NIGHT_SNACKS, Look::Shop, &[(Lights, from(5)), (Induction, (6, 9))])),
                arrival(9, home(GRANDSON, Look::House, &[(Lights, from(9)), (Aircon, from(10))])),
            ],
            surprises: vec![Surprise { line: 2, tick: 8 }],
            goodwill: 12,
            watts: true,
            breakers: true,
        },
    }
}

/// A small deterministic generator (SplitMix64).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// The night with seed `seed`'s timings: every appliance that switches on
/// after its home arrives moves by up to half an hour. Seed 0 is the
/// hand-made night.
fn variant(number: u8, seed: u32) -> Night {
    let mut night = base(number);
    night.seed = seed;
    if seed == 0 {
        return night;
    }
    let mut rng = Rng::new(((number as u64) << 32) ^ seed as u64 ^ 0x5EED_CAFE);
    for a in &mut night.arrivals {
        for load in &mut a.home.loads {
            if load.from <= a.tick {
                continue;
            }
            let shift = (rng.next() % 3) as i32 - 1;
            let start = (load.from as i32 + shift).clamp(a.tick as i32, TICKS as i32 - 1) as u8;
            if load.to < TICKS {
                let length = load.to - load.from;
                load.to = (start + length).min(TICKS);
            }
            load.from = start;
        }
    }
    night
}

/// Night `number` for play `seed`: a variation that can be played perfectly.
pub fn night(number: u8, seed: u32) -> Night {
    for attempt in 0..32u32 {
        let candidate = variant(number, seed.wrapping_add(attempt.wrapping_mul(7919)));
        if crate::policy::solve(&candidate).is_some() {
            return candidate;
        }
    }
    base(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_capacity_sets_the_largest_breaker() {
        assert_eq!(Gauge::Mm1_5.max_breaker(), 16_000);
        assert_eq!(Gauge::Mm2_5.max_breaker(), 20_000);
        assert_eq!(Gauge::Mm4.max_breaker(), 32_000);
    }

    #[test]
    fn the_first_night_matches_the_plan() {
        let n = base(1);
        let locust: u32 = n.streets[0].homes.iter().map(|h| h.ma(0)).sum();
        let riverside: u32 = n.streets[1].homes.iter().map(|h| h.ma(0)).sum();
        assert_eq!((locust, riverside), (12_000, 6_000));
        let wang = &n.arrivals[0].home;
        assert_eq!((wang.ma(0), wang.ma(2)), (2_000, 10_182));
    }

    #[test]
    fn variations_keep_every_load_inside_the_night_and_after_its_arrival() {
        for number in 1..=NIGHTS {
            for seed in 0..300 {
                let n = variant(number, seed);
                for a in &n.arrivals {
                    for l in &a.home.loads {
                        assert!(
                            l.from >= a.tick && l.from < l.to && l.to <= TICKS,
                            "night {number} seed {seed}: {l:?}"
                        );
                    }
                }
            }
        }
    }
}
