//! Two ways to play, and a solver.
//!
//! - Glance looks only at the meters this half hour: it wires each newcomer to
//!   the first line with room right now, and when there is none it fits a
//!   bigger breaker, whatever the wire. That is the mistake the game teaches.
//! - Lookahead reads the newcomer's card: it wires them where the line stays
//!   within its breaker and its wire until midnight, keeping room for the next
//!   newcomer shown on the card, and only fits a breaker the wire allows.
//!
//! The solver knows the whole night and finds a perfect one. Nights use it to
//! keep only variations that can be played perfectly, and the title screen and
//! the web playtest use Lookahead as an autopilot.

use crate::nights::{Home, Night};
use crate::rules::{Action, State, BREAKERS, TICKS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Glance,
    Lookahead,
}

/// Presses of X that take `line`'s breaker to `want`.
fn presses(s: &State, line: usize, want: u32) -> Vec<Action> {
    let mut b = s.lines[line].breaker;
    let mut out = Vec::new();
    while b != want && out.len() < BREAKERS.len() {
        let i = BREAKERS.iter().position(|&r| r == b).unwrap_or(0);
        b = BREAKERS[(i + 1) % BREAKERS.len()];
        out.push(Action::Breaker(line));
    }
    out
}

/// What the policy does next: actions for the newcomer at the door, or play the half hour.
pub fn next(s: &State, policy: Policy) -> Vec<Action> {
    let Some(a) = s.waiting() else { return vec![Action::Run] };
    let home = &a.home;
    match policy {
        Policy::Glance => glance(s, home),
        Policy::Lookahead => lookahead(s, home),
    }
}

fn glance(s: &State, home: &Home) -> Vec<Action> {
    let t = s.tick;
    let open: Vec<usize> = (0..s.lines.len()).filter(|&l| s.open(l, t)).collect();
    if let Some(&l) = open.iter().find(|&&l| s.line_ma_with(l, t, Some(home)) <= s.lines[l].breaker) {
        return vec![Action::Place(l)];
    }
    if s.night.breakers {
        if let Some(&l) = open.first() {
            let need = s.line_ma_with(l, t, Some(home));
            if let Some(&b) = BREAKERS.iter().find(|&&b| b >= need) {
                let mut out = presses(s, l, b);
                out.push(Action::Place(l));
                return out;
            }
        }
    }
    vec![Action::Decline]
}

/// Lines `home` can go on from `from`: (line, the safe breaker to fit first, if any).
fn options(s: &State, home: &Home, from: u8) -> Vec<(usize, Option<u32>)> {
    let mut out: Vec<_> = (0..s.lines.len()).filter(|&l| s.fits_from(l, home, from)).map(|l| (l, None)).collect();
    if out.is_empty() && s.night.breakers {
        for l in 0..s.lines.len() {
            let safe = s.night.streets[l].gauge.max_breaker();
            if safe > s.lines[l].breaker {
                let mut t = s.clone();
                t.lines[l].breaker = safe;
                if t.fits_from(l, home, from) {
                    out.push((l, Some(safe)));
                }
            }
        }
    }
    out
}

fn lookahead(s: &State, home: &Home) -> Vec<Action> {
    let mut choices = options(s, home, s.tick);
    if choices.is_empty() {
        return vec![Action::Decline];
    }
    let next = s.upcoming().cloned();
    let keeps_room = |&(l, raise): &(usize, Option<u32>)| -> bool {
        let Some(next) = &next else { return true };
        let mut t = s.clone();
        if let Some(b) = raise {
            t.lines[l].breaker = b;
        }
        t.homes.push(crate::rules::Placed { home: home.clone(), line: Some(l) });
        !options(&t, &next.home, next.tick.max(s.tick)).is_empty()
    };
    choices.sort_by_key(|c| (!keeps_room(c), c.1.unwrap_or(s.lines[c.0].breaker), c.0));
    let (l, raise) = choices[0];
    let mut out = raise.map(|b| presses(s, l, b)).unwrap_or_default();
    out.push(Action::Place(l));
    out
}

/// Plays a whole night with `policy`.
pub fn play(night: Night, policy: Policy) -> State {
    let mut s = State::new(night);
    let mut guard = 0;
    while s.outcome.is_none() && guard < 1000 {
        for a in next(&s, policy) {
            if s.apply(a).is_err() {
                break;
            }
        }
        guard += 1;
    }
    s
}

/// A perfect night: the line for each newcomer, in order of arrival, with every
/// line's breaker as large as its wire allows (third night) or as fitted.
pub fn solve(night: &Night) -> Option<Vec<usize>> {
    let s = State::new(night.clone());
    let lines = night.streets.len();
    let caps: Vec<u32> = (0..lines)
        .map(|l| {
            let wire = night.streets[l].gauge;
            if night.breakers {
                wire.max_breaker()
            } else {
                night.streets[l].breaker.min(wire.iz())
            }
        })
        .collect();
    let mut load: Vec<[u32; TICKS as usize]> = (0..lines).map(|l| s.forecast(l, None)).collect();
    if (0..lines).any(|l| load[l].iter().any(|&ma| ma > caps[l])) {
        return None;
    }
    let mut chosen = Vec::new();
    fn search(night: &Night, caps: &[u32], load: &mut [[u32; TICKS as usize]], chosen: &mut Vec<usize>) -> bool {
        let Some(a) = night.arrivals.get(chosen.len()) else { return true };
        for l in 0..caps.len() {
            let street = &night.streets[l];
            if a.tick < street.opens {
                continue;
            }
            let fits = (a.tick..TICKS).all(|t| load[l][t as usize] + a.home.ma(t) <= caps[l]);
            if !fits {
                continue;
            }
            for t in a.tick..TICKS {
                load[l][t as usize] += a.home.ma(t);
            }
            chosen.push(l);
            if search(night, caps, load, chosen) {
                return true;
            }
            chosen.pop();
            for t in a.tick..TICKS {
                load[l][t as usize] -= a.home.ma(t);
            }
        }
        false
    }
    search(night, &caps, &mut load, &mut chosen).then_some(chosen)
}

/// Plays `solution` from `solve`, fitting the largest safe breakers first.
#[cfg(test)]
pub fn play_solution(night: Night, solution: &[usize]) -> State {
    let mut s = State::new(night);
    if s.night.breakers {
        for l in 0..s.lines.len() {
            let safe = s.night.streets[l].gauge.max_breaker();
            for a in presses(&s, l, safe) {
                s.apply(a).unwrap();
            }
        }
    }
    let mut placed = 0;
    while s.outcome.is_none() {
        if s.queue.is_empty() {
            s.apply(Action::Run).unwrap();
        } else {
            s.apply(Action::Place(solution[placed])).unwrap();
            placed += 1;
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nights::{night, NIGHTS};
    use crate::rules::Outcome;

    const SEEDS: u32 = 200;

    #[test]
    fn every_night_winnable() {
        for number in 1..=NIGHTS {
            for seed in 0..SEEDS {
                let n = night(number, seed);
                let solution = solve(&n).unwrap_or_else(|| panic!("night {number} seed {seed} has no perfect play"));
                let s = play_solution(n, &solution);
                assert_eq!(s.stars(), 3, "night {number} seed {seed}");
                for (l, line) in s.lines.iter().enumerate() {
                    assert!(line.breaker <= s.iz(l), "a perfect night never needs a breaker bigger than its wire");
                }
            }
        }
    }

    #[test]
    fn policy_lookahead_beats_glance() {
        for number in 1..=NIGHTS {
            let (mut looked, mut glanced) = (0, 0);
            for seed in 0..SEEDS {
                let n = night(number, seed);
                let a = play(n.clone(), Policy::Lookahead);
                let b = play(n, Policy::Glance);
                assert_eq!(a.outcome, Some(Outcome::Lit), "lookahead clears night {number} seed {seed}");
                looked += a.trips + a.hot + a.declined;
                glanced += b.trips + b.hot + b.declined;
            }
            assert!(glanced > looked * 2 + SEEDS / 2, "night {number}: glance {glanced} mistakes, lookahead {looked}");
        }
    }

    #[test]
    fn the_hand_made_nights_are_perfect_with_lookahead() {
        for number in 1..=NIGHTS {
            let s = play(crate::nights::base(number), Policy::Lookahead);
            assert_eq!(s.stars(), 3, "night {number}: {} trips, {} hot, {} declined", s.trips, s.hot, s.declined);
        }
    }

    #[test]
    fn glance_smokes_a_thin_wire_on_the_third_night() {
        let smoked = (0..SEEDS)
            .map(|seed| play(night(3, seed), Policy::Glance))
            .filter(|s| matches!(s.outcome, Some(Outcome::Smoke(_)) | Some(Outcome::Fired)) || s.hot > 0)
            .count();
        assert!(smoked > 0, "the third night's trap catches the glancing electrician");
    }
}
