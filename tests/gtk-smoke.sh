#!/bin/bash
# Real GTK widgets and the standalone Rust surface in an isolated Xvfb session.
# This checks construction and startup, not GNOME Shell positioning.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ "${1:-}" != --inside ]]; then
    exec dbus-run-session -- xvfb-run -a bash tests/gtk-smoke.sh --inside
fi
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
export XDG_CONFIG_HOME="$stage/config" XDG_DATA_HOME="$stage/data" XDG_STATE_HOME="$stage/state"
export GDK_BACKEND=x11 GTK_A11Y=none GSETTINGS_BACKEND=memory G_DEBUG=fatal-criticals GSK_RENDERER=cairo
cp extension/{appearance.js,i18n.js,config.js,session.js,displays.js,search.js,weather.js,cities.js,strings.tsv} "$stage"
ln -s "$PWD/target/release/island" "$stage/island"
# The extension base class only exists inside the GNOME extension preferences process.
sed '/^import {ExtensionPreferences}/c class ExtensionPreferences {}' extension/prefs.js > "$stage/prefs.js"
cp tests/fixtures/gtk-window.js "$stage"
gjs -m "$stage/gtk-window.js"
./target/release/island --standalone-demo --offline &
pid=$!
sleep 2
kill -0 "$pid"
kill -TERM "$pid"
wait "$pid"
echo "GTK startup and shutdown passed"
