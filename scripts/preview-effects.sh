#!/bin/bash
# Encode the Rust-rendered GTK motion studies as looped, shared-palette GIFs.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --offline --locked --release
command -v convert >/dev/null || { echo '预览编码需要 ImageMagick。' >&2; exit 1; }
mkdir -p dist/effects
frames=$(mktemp -d target/clock-preview.XXXXXXXX)
trap 'rm -rf -- "$frames"' EXIT
target/release/island --render-effects "$frames"
export MAGICK_THREAD_LIMIT=1
export MAGICK_TEMPORARY_PATH="$frames"
encode() {
    local key=$1
    local path="$frames/$key"
    local samples=("$path"/{005,017,020,022,026,029,032,035,041,058,076}.png)
    if [[ $key == panels ]]; then samples+=("$path"/{065,090,101,114}.png); fi
    convert "${samples[@]}" -append +dither -colors 255 -unique-colors "$path/palette.png"
    convert -delay 4 -loop 0 "$path"/???.png +dither -remap "$path/palette.png" -layers OptimizeFrame "dist/effects/$key.gif"
}
for key in ripple aurora sparks jelly stacked fusion panels; do
    encode "$key"
done
mkdir -p "$frames/compare"
for frame in "$frames"/ripple/???.png; do
    f=${frame##*/}
    convert \( "$frames/ripple/$f" "$frames/aurora/$f" +append +repage \) \( "$frames/sparks/$f" "$frames/jelly/$f" +append +repage \) -append -resize 1152x +repage "$frames/compare/$f"
done
encode compare
