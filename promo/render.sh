#!/bin/bash
# Render demo data through the product's drawing modules in a disposable tree.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target dist/launch
work=$(mktemp -d "$PWD/target/promo.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
cp -R src "$work/"
mkdir "$work/extension"
cp extension/strings.tsv "$work/extension/"
cp promo/film.rs "$work/src/draw/"
printf '\ninclude!("film.rs");\n' >> "$work/src/draw/preview.rs"
cat > "$work/src/movie.rs" <<'RS'
mod art;
mod chat;
mod dashboard;
mod draw;
mod hub;
mod i18n;
mod inbox;
mod launcher;
mod lyrics;
mod model;
mod monitor;
mod native;
mod reminders;
mod spectrum;
mod tools;
mod usage;
mod weather;
fn main() -> std::io::Result<()> { draw::preview::film() }
RS
rustc --edition=2024 -O -A dead_code "$work/src/movie.rs" -o "$work/render"
case "${1:-}" in
    --raw) "$work/render" ;;
    --stills) "$work/render" --stills ;;
    ""|--web)
        crf=16
        suffix=""
        if [[ "${1:-}" == "--web" ]]; then crf=22; suffix=-web; fi
        "$work/render" | ffmpeg -hide_banner -loglevel error -y -f rawvideo -pixel_format bgra \
            -video_size 1920x1080 -framerate 30 -i - -an -c:v libx264 -pix_fmt yuv420p \
            -preset veryfast -tune zerolatency -g 60 -crf "$crf" -movflags +faststart \
            "dist/launch/ripplebar-0.4.0${suffix}.mp4" ;;
    *) echo "Usage: bash promo/render.sh [--stills|--raw|--web]" >&2; exit 2 ;;
esac
