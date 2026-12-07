# Keep the Lights On · 别停电: design

You are the night electrician on an old street, from 18:00 to midnight. Newcomers knock with a card listing their appliances and when each switches on; you wire each one to a line. The homes on a line add up, and a line that draws more than its breaker's rating goes dark for half an hour. The game teaches one decision: **where a load can go, judged by its peak tonight, not by the meter now.**

Everything here is original: the street, the residents, the nights and the look. The method comes from [Game-Anything](https://github.com/HKUDS/Game-Anything) (HKUDS, MIT): each rule that decides the outcome has a source, a stated simplification and the tempting mistake, and replays of the same night check that the rule, and not chance, decides the result.

## A night

1. Twelve half hours, 18:00–24:00. At the start of some half hours a newcomer comes to the door.
2. The newcomer's card lists their appliances (amps on the first night, watts after), when each is on, and when the next newcomer comes.
3. **↑/↓** (or ←/→) chooses a street. The newcomer hovers over it as the house it would become, saying when the street would trip or cook, or that it holds and its peak; the street's dial shows the current now (white needle) and tonight's peak with the newcomer (ghost needle), against green up to what it can carry, orange where only the wire would suffer, and red past the breaker.
4. **A** wires the newcomer to the chosen line, for the rest of the night. **B** turns them away (goodwill −2).
5. **START** plays the half hour. A line drawing more than its breaker trips: its street is dark for that half hour and each home on it costs 1 goodwill. The electrician resets it for the next half hour.
6. A line drawing more than its wire carries while its breaker holds overheats; two half hours in a row and it smokes, which ends the night.
7. Midnight with goodwill left clears the night: one star; no trips and no hot wires: two; and nobody turned away: three.

A card explains every trip, hot wire and smoke by adding up the line's current: what was already on, what switched on, the total, and the limit it passed.

## Rules

`src/rules.rs` holds them as pure functions of the state and the player's actions, with no clock, randomness or raylib, so a night and its actions always end the same way.

| ID | Rule | In the game | Source | The tempting mistake | Checked by |
| --- | --- | --- | --- | --- | --- |
| K1 | An appliance draws I = P / U | 220 V, purely resistive loads: power factor 1, no inrush current. Cards show amps on night 1, watts from night 2. | OpenStax *College Physics 2e*, 20.4 Electric Power and Energy | Reading watts by feel: "a 2 kW heater is only a few amps" (it is 9.1 A). | `k1_kettle_draws_8_2_amps` |
| K2 | The homes on one line draw the sum of their currents | A line draws the sum of every load on now; big appliances only in the half hours on their card. | OpenStax *University Physics Volume 2*, 10.3 Kirchhoff's Rules (junction rule) | The meter has room now, so another home fits, forgetting the appliances that switch on later. | `k2_branch_currents_add`, `replay_kettle_locust_vs_riverside`, `replay_rule_changed_outcome_changes` |
| K3 | A breaker trips when its line draws more than its rating | Simplified: it trips in the half hour the rating is exceeded, and holds at exactly the rating. Real MCBs follow a time–current curve (no trip at 1.13 × In within an hour, a trip at 1.45 × In within an hour); the About page says so. | IEC 60898-1 (GB/T 10963.1) | A trip means a faulty breaker, so fit another. | `k3_trips_only_above_rating` |
| K4 | A breaker's rating must not exceed the wire's capacity | Load ≤ breaker ≤ wire capacity. Capacities: PVC copper, two loaded conductors, method B1: 1.5 mm² 17.5 A, 2.5 mm² 24 A, 4 mm² 32 A; so 16, 20 and 32 A breakers at most. | IEC 60364-4-43, 433.1 (GB/T 16895.5); IEC 60364-5-52, table B.52.2 (GB/T 16895.6) | It keeps tripping, so fit a bigger breaker: the breaker stops tripping and the wire overheats instead. | `k4_big_breaker_overheats_thin_wire`, `glance_smokes_a_thin_wire_on_the_third_night` |

Currents are integer milliamps, rounded from P / 220 V, and shown with one decimal.

| Appliance | Watts | Amps at 220 V | Usually on |
| --- | ---: | ---: | --- |
| A household's lights, TV and fridge | 880 | 4.0 | all night |
| A shop's lights and freezer | 660 | 3.0 | all night |
| Lights and TV | 440 | 2.0 | all night |
| Freezer | 330 | 1.5 | all night |
| Rice cooker | 880 | 4.0 | an hour |
| Hairdryer | 1100 | 5.0 | opening hours |
| Aircon | 1320 | 6.0 | from 21:00 |
| Kettle | 1800 | 8.2 | half an hour |
| Heater (announced surprise) | 2000 | 9.1 | half an hour |
| Induction hob | 2100 | 9.5 | dinner time |
| Water heater | 2200 | 10.0 | an hour, late |

## The nights

`src/nights.rs` writes each night by hand. Every replay after the first moves the big appliances that switch on after their home arrives by up to half an hour, seeded by the play count; a variation is used only if a perfect night exists for it (`policy::solve`), so every night can always be won with three stars.

| Night | Lines | What it teaches |
| --- | --- | --- |
| 1 · Kettle Time | Locust Ln 1.5 mm² / 16 A with three homes at 12 A; Riverside 2.5 mm² / 20 A with two shops at 6 A | K2, K3: Auntie Wang's lamp is 2 A now and her kettle adds 8.2 A at 19:00. On Locust Ln that is 22.2 A over 16 A; on Riverside 16.2 A holds. |
| 2 · Read the Label | adds New Village 4 mm² / 25 A, live from 20:00 | K1, K2: cards in watts; aircons from 21:00; a heater announced half an hour ahead |
| 3 · A Bigger Breaker | Locust Ln starts with four homes; New Village has a 20 A breaker on 4 mm² | K4: X swaps breakers. A bigger breaker on Locust Ln lets its 1.5 mm² wire cook; fitting 32 A on New Village's 4 mm² wire is safe |

## Two ways to play, and what the tests show

`src/policy.rs` plays a night two ways. **Glance** wires each newcomer to the first line with room on the meter right now, and fits a bigger breaker when none has room. **Lookahead** reads the card: the line that holds until midnight within both its breaker and its wire, keeping room for the next newcomer, and only breakers the wire allows.

- `policy_lookahead_beats_glance`: over 200 seeds of each night, Lookahead clears every one, and Glance makes more than twice as many mistakes (trips, hot wires, homes turned away).
- `every_night_winnable`: every seed of every night has a perfect play that never needs a breaker bigger than its wire.
- `replay_kettle_locust_vs_riverside`: the same first night with Auntie Wang on Locust Ln trips at 19:00 and costs 5 goodwill; on Riverside it holds at 16.2 A.
- `replay_rule_changed_outcome_changes`: with K2 replaced by "count only the biggest home", the same replay no longer trips: the outcome follows from the rule.

## Look and feel

- The street is the whole stage: one row per line, each with its pole, its sign, a big dial and its homes; the newcomer waits on the right as one order note with a portrait and pictures of their appliances. Nothing else is on screen but the night's track, the goodwill and the clock.
- A night street in navy and gold. The homes' windows are their eyes: lit, they blink and glance around; when their line trips they go dark, frown and shout ("My show!", "Who did that?!"). A breaker trip is a "POP" star burst with a shake, a hot wire glows and smokes.
- The title has a nervous light-bulb mascot ("Don't let me go out!"); the result is a rubber stamp (ALL LIT, MADE IT, FIRED, SMOKE!) with stars and, for three stars, confetti.
- Sounds are synthesized at start-up (`src/sound.rs`): click, clunk, deny, tick, snap, sizzle and a chime.

## Performance

Gizlet handhelds draw with a Mali-G31 (kb: Rust + raylib handheld performance guide). Everything 2D goes through `src/gfx.rs`, adapted from gizlet/overeaten: every shape is a textured quad from one 128×128 ShapeAtlas, so a frame is a few `RL_QUADS` batches; text comes from per-size glyph atlases seeded at start-up; raylib's batch is 24 buffers of 4,096 quads; no MSAA; the audio device opens once. `LIGHTS_ON_PROFILE=1` prints the most vertices a frame drew: the busiest night is about 2,750 in Chinese and 3,350 in English, under the guide's ~3,500 for 60 FPS. Behind an open card the dimmed panel skips its charts and fine print.
