#!/bin/bash
# Update a known per-user installation without replacing local customizations.
set -euo pipefail
cd "$(dirname "$0")/.."
dest="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/island@local"
case "${1:-}" in
    ""|--demo|--no-restart) ;;
    *) echo "usage: $0 [--demo|--no-restart]" >&2; exit 2 ;;
esac
if [[ -L "$dest" || ! -f "$dest/.island-user-install" || ! -x "$dest/island" || -L "$dest/island" ]]; then
    echo '未找到由 scripts/install.sh 安装的主程序，未修改任何文件。' >&2
    exit 1
fi
# Stage imports before the entry point. Only replace known released modules.
changed=()
for file in clock.js config.js system.js banners.js prefs.js metadata.json extension.js; do
    if [[ "$file" =~ ^(system|config|prefs|clock)\.js$ && ! -e "$dest/$file" && ! -L "$dest/$file" ]]; then
        changed+=("$file")
        continue
    fi
    if [[ -f "$dest/$file" && ! -L "$dest/$file" ]]; then
        if cmp -s "extension/$file" "$dest/$file"; then continue; fi
        case "$file:$(sha256sum < "$dest/$file" | cut -d' ' -f1)" in
            metadata.json:43448d085a5a6892b2cd4efc4af3fe6659d5cd594a20962dc8d0689cfa755efd|\
            extension.js:2cab81f50491cdb245e67dca5997ae30f912f2ae6d71579616d19bd9deaea4ce|\
            config.js:4571cf535cc02b3474f532538b83e78578b81d202df2220ee9ccf372d353f28e|\
            prefs.js:984988a271bcf8e18cab2194be38e230401d0975d35a2d97ff7f469dbeb4813b|\
            metadata.json:eb815a48844a7a83b26df4edacfdb66d3746dae67edef37fe9160603adf96999|\
            extension.js:3e9c431b33a79f8c82f048ffda9d88e09d51975bf029b32e333d9b8aa70e868c|\
            extension.js:4db68d142824c0df19b309e0311969733864b3fba66b0fd365044b19c33f6461|\
            system.js:da2425ae7eaa2cda4152c1523a02233ae4b72b78c49e56e60104541591d1bf3a|\
            metadata.json:a4f0dcfa211cb27bbf757c8bf1f20688947aa1db624502c795a7fcabced0224d|\
            banners.js:70fe7d4b7fedaf3a18f7c202bf9064a86b35c06e369ca6f7b0389b188a1775cb|\
            banners.js:da6bd08e552a47f4997e23ff6ee7014a5fd7239501f9622128bdde63e5858500)
                changed+=("$file")
                continue ;;
        esac
    fi
    echo "发现未知或已编辑的 $file，已保留现有安装。" >&2
    exit 1
done
cargo build --locked --offline --release
stage=$(mktemp -d "$dest/.update.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
install -m 755 target/release/island "$stage/island"
if (( ${#changed[@]} )) || ! cmp -s "$dest/island" "$stage/island"; then
    backup=$(mktemp -d "$PWD/target/island-backup.XXXXXXXX")
    cp -p "$dest"/{island,extension.js,banners.js,metadata.json} "$backup/"
    for file in system.js config.js prefs.js clock.js; do
        if [[ -e "$dest/$file" ]]; then cp -p "$dest/$file" "$backup/"; fi
    done
    echo "旧版已备份到 $backup"
    for file in "${changed[@]}"; do install -m 644 "extension/$file" "$stage/$file"; done
    for file in "${changed[@]}"; do mv -T "$stage/$file" "$dest/$file"; done
    mv -T "$stage/island" "$dest/island"
fi
if (( ${#changed[@]} )); then
    echo '灵动岛扩展已更新。请保存工作，注销并重新登录 GNOME Wayland 以加载新模块。'
    exit 0
fi
if [[ "${1:-}" == --no-restart ]]; then exit 0; fi

has_owner() {
    gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
        --method org.freedesktop.DBus.NameHasOwner io.github.island.Notch | grep -q true
}
gnome-extensions disable island@local
for ((i=0; i<50; i++)); do
    if ! has_owner; then break; fi
    sleep 0.1
done
gnome-extensions enable island@local
if ! gdbus wait --session --timeout 8 io.github.island.Notch; then
    echo '未检测到主程序，请检查扩展状态。' >&2
    /usr/bin/python3 scripts/doctor.py
    exit 1
fi
if [[ "${1:-}" == --demo ]]; then
    "$dest/island" --demo
    echo '已请求在主屏演示。在项目目录运行 target/release/island --end-demo 退出。'
fi
