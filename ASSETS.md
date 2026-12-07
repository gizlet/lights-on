# Assets

The houses, the street, the light-bulb mascot, the meters and every other picture are drawn in code (`src/draw.rs`); the sounds are synthesized at start-up (`src/sound.rs`). The only third-party assets are fonts, subset by `scripts/fonts.py` to the characters in `src/`, and embedded in the binary.

| File | Font | Author | Source | License |
| --- | --- | --- | --- | --- |
| `assets/fonts/NotoSansSC-Bold-subset.otf` | Noto Sans SC Bold | Adobe and Google | [notofonts/noto-cjk](https://github.com/notofonts/noto-cjk), via gizlet/overeaten's GB2312 subset | SIL Open Font License 1.1, `assets/licenses/NotoSansSC-OFL.txt` |
| `assets/fonts/ZCOOLKuaiLe-subset.ttf` | ZCOOL KuaiLe | Liu Bingke, ZCOOL | [google/fonts `ofl/zcoolkuaile`](https://github.com/google/fonts/tree/main/ofl/zcoolkuaile), downloaded 2026-12-07 | SIL Open Font License 1.1, `assets/licenses/ZCOOLKuaiLe-OFL.txt` |
| `assets/fonts/DSEG7Classic-Bold.ttf` | DSEG7 Classic Bold | Keshikan | [dseg 0.46.0](https://github.com/keshikan/DSEG) | SIL Open Font License 1.1, `assets/licenses/DSEG-OFL.txt` |

On Gizlet OS images that ship Gizlet Sans, the body text uses `GizletSans-Bold.ttf` from `GIZLET_FONT_DIR` instead of the bundled Noto Sans SC.

Code adapted from [gizlet/overeaten](https://github.com/gizlet/overeaten) (MIT, © 2026 gizlet): `src/gfx.rs`, `src/input.rs`, the build and packaging scripts and the web shell in `web/`.
