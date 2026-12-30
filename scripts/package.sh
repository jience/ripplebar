#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --offline --release
arch=$(dpkg --print-architecture)
version=$(target/release/island --help | awk 'NR==1 { print $2 }')
# Debian compares a tilde before the corresponding final version.
version=${version/-rc./\~rc.}
mkdir -p dist
stage=$(mktemp -d target/package.XXXXXXXX)
trap 'rm -rf -- "$stage"' EXIT
chmod 0755 "$stage"
ext="$stage/usr/share/gnome-shell/extensions/island@local"
install -d "$stage/DEBIAN" "$stage/usr/bin" "$ext" "$stage/usr/share/doc/island-notch"
install -m 755 target/release/island "$stage/usr/bin/island"
install -m 755 scripts/island-usage "$stage/usr/bin/"
install -m 644 extension/{extension.js,desktop.js,weather.js,cities.js,displays.js,search.js,session.js,guidance.js,banners.js,system.js,config.js,appearance.js,prefs.js,clock.js,metadata.json,i18n.js,strings.tsv} "$ext/"
docs="$stage/usr/share/doc/island-notch"
install -m 644 config.ini "$docs/"
# Ship the two offline manuals without bundling the GitHub animation gallery.
for lang in '' '.zh-CN'; do
    sed -e '/](\.\.\/README/d' -e 's|\.\./config.ini|config.ini|g' "docs/guide${lang}.md" > "$docs/README${lang}.md"
done
cat > "$stage/DEBIAN/control" <<EOF
Package: island-notch
Version: $version
Architecture: $arch
Section: gnome
Priority: optional
Maintainer: RippleBar local build <island@localhost>
Depends: gnome-shell (>= 46), gnome-shell (<< 49), gir1.2-adw-1 (>= 1.4), gir1.2-gtk-4.0, libgtk-4-1 (>= 4.12), libglib2.0-0t64, libgdk-pixbuf-2.0-0, libcairo2, libpango-1.0-0, libpangocairo-1.0-0, libc6, libgcc-s1
Recommends: curl, python3, libsecret-tools, pipewire-bin, wireplumber, gir1.2-soup-3.0, gir1.2-gweather-4.0
Description: RippleBar music controls, notifications and file shelf for GNOME 46
 Includes a Rust GTK4 application and a GNOME Shell Wayland extension.
 Enable island@local after logging in again.
EOF
dpkg-deb --build --root-owner-group "$stage" "dist/island-notch_${version}_${arch}.deb"
target/release/island --render dist/previews
