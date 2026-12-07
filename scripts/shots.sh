#!/usr/bin/env bash
# Renders the Store art from the game itself: screenshots at 1280×960, the cover at 1920×1080 and
# the icon at 512×512, through the capture mode in src/main.rs. On a Retina Mac a window renders at
# twice its size, so the window sizes are halved there.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release
scale=1
if [[ $(uname) == Darwin ]] && system_profiler SPDisplaysDataType 2>/dev/null | grep -q Retina; then scale=2; fi
save=$(mktemp -d)
shot() { # file scene night width height [lang]
  rm -rf "$save"/*
  GIZLET_LANG=${6:-zh} GIZLET_SAVE_DIR="$save" LIGHTS_ON_UNLOCK=1 LIGHTS_ON_WINDOW="$(($4 / scale))x$(($5 / scale))" \
    LIGHTS_ON_CAPTURE="$PWD/store/$1" LIGHTS_ON_SCENE="$2" LIGHTS_ON_NIGHT="$3" ./target/release/lights-on
}
shot night.png night 1 1280 960
shot trip.png trip 1 1280 960
shot smoke.png smoke 3 1280 960
shot result.png result 1 1280 960
shot title.png title 1 1280 960
shot cover.png cover 1 1920 1080
shot icon.png icon 1 512 512
rm -rf "$save"
