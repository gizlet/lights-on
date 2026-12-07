# Keep the Lights On · 别停电

A circuit game for Gizlet handhelds: wire each newcomer on a night-time street to a line so no breaker trips before midnight, by the real rules of 220 V circuits. Setup, controls, and key files are in [README.md](README.md); the rules and their sources in [DESIGN.md](DESIGN.md).

## Commands

Run these from the repository root. `./scripts/dev.sh test` must pass before each commit. Also run `./scripts/dev.sh package` after changing the build, packaging, assets, or `gizlet.toml`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Plays on the desktop with the keyboard and any controller |
| `./scripts/dev.sh build` | A release build |
| `./scripts/dev.sh test` | The rules, nights, policies, saves, input and sounds, without a window |
| `./scripts/dev.sh package` | Writes the `.gzl` packages declared in `gizlet.toml` to `dist/` |
| `./scripts/dev.sh test-web` | Plays the web build on its own page and in a sandboxed player frame |

## Rules for this game

- A rule that decides an outcome lives in `src/rules.rs` as a pure function, with its source, simplification and tempting mistake in DESIGN.md and a test named for it. Keep `policy_lookahead_beats_glance` and `every_night_winnable` passing when changing a night.
- Keep a frame under ~3,500 vertices on the busiest night in both languages (`LIGHTS_ON_PROFILE=1` or the vertex count a capture prints): draw shapes through `src/gfx.rs`, not raylib's shape functions, and do not animate font sizes.
- After changing text, run `scripts/fonts.py` and check it reports no missing characters for the body font.
- Regenerate the Store art with `./scripts/dev.sh shots` when a screen it shows changes.

## Gizlet rules

- `gizlet.toml` describes the app for the Store and devices, as the [format specification](https://github.com/gizlet/gizlet/blob/main/docs/gizlet-toml.md) defines. Keep `id`, the package targets, and the save layout compatible with released versions.
- Every push to `main` publishes the development release `<version>-dev.<run number>` through CI, to the Store's dev channel. The tag `v<version>` on a commit in `main` publishes the stable release; after it, open a pull request that raises `version`. Keep `version` plain, without a `-` or `+` suffix, and change it only after a stable release or for an agreed release.
- Design for the R36S: a 640×480 screen, every screen usable with the D-pad, A, and B, and keyboard equivalents on desktop. Confirm and back follow the Launcher's A/B setting in `GIZLET_SWAP_AB`.
- Read the keyboard and controllers through gizlet/device-input (gizlet/skill's `references/desktop-input.md`), which applies the player's mapping everywhere. Do not add a key table of the app's own, and do not read keys in the browser build.
- Keep saves and app state under `GIZLET_SAVE_DIR`. Choose localized text from `GIZLET_LANG`.
- Ship only code and assets the project may redistribute. Record each third-party asset in `ASSETS.md` and keep the license notices of copied code.
- Keep `README.md` and this file current when commands, controls, structure, or rules change.

Started with [gizlet/skill](https://github.com/gizlet/skill) at 2f76ee1. Use its migration guide to adopt newer conventions.
