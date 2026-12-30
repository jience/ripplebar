#!/bin/bash
# Install the per-user extension and its private Rust executable together.
set -euo pipefail
cd "$(dirname "$0")/.."
root="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions"
dest="$root/island@local"
if [[ -e "$dest" || -L "$dest" ]]; then
    echo "目标已存在，未覆盖。请先检查 $dest" >&2
    exit 1
fi
cargo build --locked --offline --release
mkdir -p "$root"
stage=$(mktemp -d "$root/.island.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
install -m 755 target/release/island "$stage/island"
install -m 755 scripts/island-usage "$stage/"
install -m 644 extension/{extension.js,desktop.js,weather.js,cities.js,displays.js,search.js,session.js,guidance.js,banners.js,system.js,config.js,appearance.js,prefs.js,clock.js,metadata.json,i18n.js,strings.tsv} "$stage/"
touch "$stage/.island-user-install"
mv -T --no-clobber "$stage" "$dest"
if [[ -e "$stage" ]]; then exit 1; fi
echo "已安装到 $dest"
if [[ "${1:-}" == "--no-enable" ]]; then exit 0; fi
if gnome-extensions info island@local >/dev/null 2>&1; then
    gnome-extensions enable island@local
else
    echo '请注销并重新登录 GNOME Wayland，然后运行 gnome-extensions enable island@local'
fi
