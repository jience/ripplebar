#!/bin/bash
set -euo pipefail
dest="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/island@local"
if [[ -L "$dest" || ! -f "$dest/.island-user-install" ]]; then
    echo "未找到本脚本安装的扩展，未删除任何文件。" >&2
    exit 1
fi
if [[ "${1:-}" != "--no-disable" ]] && gnome-extensions info island@local >/dev/null 2>&1; then
    gnome-extensions disable island@local
fi
rm -f -- "$dest"/{.island-user-install,island,island-usage,extension.js,desktop.js,weather.js,cities.js,displays.js,search.js,session.js,guidance.js,banners.js,system.js,config.js,appearance.js,prefs.js,clock.js,metadata.json,i18n.js,strings.tsv}
rmdir -- "$dest"
echo '已卸载，保留用户配置。'
