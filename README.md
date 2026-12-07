# Keep the Lights On · 别停电

You are the night electrician on an old street. From 18:00 until midnight, newcomers knock with a card listing their appliances and when they switch on, and you wire each one to a line. The homes on a line add up: draw more than the breaker's rating and the whole street goes dark for half an hour. Three nights teach three things: count the kettle that switches on later, turn watts into amps at 220 V, and never fit a breaker bigger than its wire can carry.

A game for [Gizlet OS](https://github.com/gizlet/os) handhelds such as the R36S, written in Rust with raylib, that also runs on macOS, Windows and in the gizlet.io player.

| The first night | A trip, explained | Three stars |
| --- | --- | --- |
| ![The first night](store/night.png) | ![A breaker trips](store/trip.png) | ![The result](store/result.png) |

[DESIGN.md](DESIGN.md) has the rules, their sources and simplifications, the nights and how the tests check them. The way the game teaches comes from [Game-Anything](https://github.com/HKUDS/Game-Anything) by HKUDS; the street, residents and look are this game's own.

## Play

Open the cartridge in the [Gizlet Store](https://gizlet.io/github.com/gizlet/lights-on) to install it on a handheld or a desktop Launcher, or choose **Play online** for the gizlet.io player.

| Button | Does | Default keys |
| --- | --- | --- |
| D-pad ↑ ↓ (or ← →) | Choose a street; move in menus | Arrows, W A S D |
| A | Wire the newcomer to the chosen line; confirm | Space, Enter, K |
| B | Turn the newcomer away (goodwill −2); back | Backspace, J |
| X | Swap the chosen line's breaker: 16, 20, 25, 32 A (third night) | I |
| Y | Show the night's tip | U |
| Start | Play the next half hour | P |
| Select | Pause: resume, restart, 中文/English, title | O |

Keys and controllers are read through [gizlet-device-input](https://github.com/gizlet/device-input), so the player's mapping from the Launcher or gizlet.io applies; Escape and Tab belong to the system and the browser.

## Build

Requirements: [rustup](https://rustup.rs) and CMake (raylib-sys builds a desktop raylib). Gizlet OS packages also need Python 3.11+, [zig](https://ziglang.org) 0.17 and the Rust target `aarch64-unknown-linux-gnu`; the web package needs Emscripten 7.0.1 and Node.js.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Play on the desktop |
| `./scripts/dev.sh test` | The rules, nights, policies, saves, input and sounds, without a window |
| `./scripts/dev.sh build` | A release build |
| `./scripts/dev.sh package [TARGET...]` | `.gzl` packages in `dist/`: Gizlet OS by default (set `GIZLET_RAYLIB_LIB` to runtime 1's `libraylib.so` folder, built in [gizlet/os](https://github.com/gizlet/os) with `bazel build --config=r36s //runtime:raylib`), or `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-pc-windows-msvc`, `wasm32-unknown-emscripten` |
| `./scripts/dev.sh web` | The web page in `dist/web` |
| `./scripts/dev.sh test-web` | Plays the web build in Chromium on its own page and in a sandboxed frame as the gizlet.io player shows it (`npm ci --prefix web` and `web/node_modules/.bin/playwright install chromium` first) |
| `./scripts/dev.sh shots` | Renders the Store's screenshots, cover and icon into `store/` |

`python3 scripts/fonts.py NOTO_SANS_SC_BOLD ZCOOL_KUAILE` subsets the fonts after the text changes (needs fonttools); it reports characters a font lacks.

| Variable | Effect |
| --- | --- |
| `GIZLET_SAVE_DIR` | Where progress is saved (`~/Library/Application Support/io.gizlet.lights-on` on macOS, `%LOCALAPPDATA%\LightsOn\saves` on Windows, `./save` elsewhere) |
| `GIZLET_LANG=en` | Start in English (Simplified Chinese otherwise; Select switches and remembers) |
| `GIZLET_INPUT_CONFIG`, `GIZLET_SWAP_AB` | The player's keyboard and controller mapping |
| `LIGHTS_ON_WINDOW=640x480` | Window size |
| `LIGHTS_ON_UNLOCK=1` | Every night open |
| `LIGHTS_ON_AUTOPILOT=1` | The electrician plays by itself |
| `LIGHTS_ON_PROFILE=1` | Every 3 s print the average and worst frame time and the most vertices a frame drew |
| `LIGHTS_ON_MUTE=1` | No sound |
| `LIGHTS_ON_CAPTURE=FILE.png`, `LIGHTS_ON_SCENE`, `LIGHTS_ON_NIGHT` | Render one frame of a scene to a PNG and exit (see `src/main.rs`) |

On the handheld the Launcher passes no environment, so the game also reads `LIGHTS_ON_*` lines from `dev.env` in its save folder.

## Layout

| Path | Holds |
| --- | --- |
| `src/rules.rs` | One night's rules as pure functions: currents, trips, hot wires, smoke, goodwill, stars |
| `src/nights.rs` | The three nights and their seeded variations |
| `src/policy.rs` | Glance, Lookahead and the solver that keeps every night winnable |
| `src/app.rs` | Screens, buttons to actions, effects, saving |
| `src/draw.rs` | Every screen on the 640×480 canvas, and the Store art |
| `src/gfx.rs` | The canvas, the ShapeAtlas and the glyph atlases (from gizlet/overeaten) |
| `src/input.rs` | The Gizlet buttons through gizlet-device-input (from gizlet/overeaten) |
| `src/sound.rs`, `src/save.rs`, `src/text.rs` | Synthesized sounds, progress, Chinese and English text |
| `scripts/`, `web/` | Build, packaging, web shell and browser playtests |
| `store/` | Screenshots, cover, icon and the About pages |

## Release

Keep `version` in `gizlet.toml` at the next stable version. Every push to `main` publishes a GitHub pre-release `v<version>-dev.<run>` to the Store's dev channel; a tag `v<version>` on `main` publishes the stable release, after which a pull request raises `version`.

## License

Code under MIT, see [LICENSE](LICENSE). Fonts under the SIL Open Font License, see [ASSETS.md](ASSETS.md) and `assets/licenses/`.
