# RippleBar 1.2 · Release checks / 发布验收

**Release / 正式版** `1.2.0` · Ubuntu 24.04 amd64 · GNOME Shell 46 · Wayland

## Local checks / 本地检查

Run the commands in the repository root. Keep account data and screenshots containing real messages out of the repository.
在项目根目录执行。不要提交真实消息、剪贴板内容或账号信息。

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
G_DEBUG=fatal-warnings cargo test --locked --offline
for file in extension/*.js; do node --check --input-type=module < "$file" || exit 1; done
for file in tests/{banners,config,desktop,preferences,system}.js; do gjs -m "$file" || exit 1; done
python3 tests/usage.py
node --experimental-vm-modules tests/clock.mjs
node --experimental-vm-modules tests/extension.mjs
bash scripts/package.sh
bash tests/gtk-smoke.sh
```

The last check needs Xvfb, xauth, dbus-run-session, GTK 4 and libadwaita. It runs in temporary directories. It cannot validate Wayland placement.
最后一项使用独立的临时配置和虚拟显示器，还需在真实 Wayland 会话检查定位。

## Live GNOME session / 真机测试

Record the GNOME version, display layout and results. Use either a user install or a DEB. Do not mix them. For a user install run `bash scripts/update.sh`, save your work, sign out and back in. Keep the backup path printed by the updater.
记录桌面版本、显示布局及结果。已有用户级安装请运行 `bash scripts/update.sh`，记下备份路径，保存工作后注销并重新登录。请勿混装 DEB。

- [ ] Verify clock and calendar on HDMI-2 with DP-2 on the left. Hotplug and swap primary screens at mixed scaling. 确认主屏时钟、日历、负坐标、热插拔和混合缩放。
- [ ] Switch languages, themes and animations. Check all tabs at 85% and 160%, plus presets, compact views and notifications. 切换五种语言、主题和动画，检查三档预设、85% 和 160% 边界、收起和通知尺寸。
- [ ] Set different sizes for HDMI-2 and DP-2. Check reconnect, primary fallback, small displays, mixed scaling and pointer targets. 分别设置两块屏幕，检查拔插、回退主屏、小屏适配、分数缩放与点击位置。
- [ ] Start a focus timer during playback. Swap the cards and receive a notification. Check the gaps, player buttons and Vinyl dial. 播放期间开启专注计时，交换双岛并接收消息，检查透明区、播放按钮和黑胶旋钮。
- [ ] Test shortcut focus, keyboard navigation and Escape. Ordinary hover must leave focus with the other application. 检查键盘操作和焦点回到原窗口，确认透明区可穿透。
- [ ] Drag multiple files, preview, pin, clear and undo. Verify copies and intact originals across screens. Check screenshot opt-in with a dedicated directory. 验证多文件拖放、固定、撤销、原件保留和专用截图目录。
- [ ] Confirm clipboard and history are off on a fresh install. Test dummy text and PNG, exclusions, expiry, locking and screen sharing. 检查默认关闭、排除列表、过期清理、锁屏和共享屏幕时的隐私。
- [ ] Test normal, urgent and actionable banners, hover, tray-only chat hints and Do Not Disturb. Confirm GNOME fallback. 验证普通、紧急、操作类通知以及微信和钉钉托盘提示。
- [ ] Run a short focus session. Pause, resume and stop. Verify the previous system notification setting is restored on exit. 验证专注计时、结束提示与免打扰恢复。
- [ ] Use two MPRIS players. Verify capability-dependent controls, local lyrics and volume. Test audio routing, battery and Bluetooth disconnection with a spare device. 测试播放器切换、本地歌词及真实音频设备。
- [ ] Test a local calendar and HTTPS meeting link. Observe a real browser download, launcher progress and an OBEX transfer where available. 验证本地日程、会议链接、不同下载来源和蓝牙传输。
- [ ] Check automatic and manual values separately. Verify that switching back preserves saved values and imports. Check 7/30-day history and threshold alerts. 切换自动获取和手动填写，核对手动值、导入记录、7/30 天趋势和提醒。
- [ ] Compare Codex limits and DeepSeek balance with the signed-in services. Test keyring access, offline recovery, lock and screen sharing. 对照账号检查 Codex 额度和 DeepSeek 余额，验证密钥环、断网恢复、锁屏与共享。
- [ ] Test Claude Code and Gemini CLI before and after enabling the hooks. Confirm the original status line still works, turns count once and disabling restores prior behavior. 检查 Claude Code 原状态行、Gemini CLI 单次计数及关闭接入后的行为。
- [ ] Disable and re-enable the extension. Confirm no stale overlays, captured shortcuts or clipboard listeners. 禁用再启用后检查残留、快捷键及监听器。

## Release / 发布

**v1.2.0** is approved for publication as Latest. The tag must match Cargo.toml, include `.github/release-notes/v1.2.0.md` and pass CI, including GTK startup. The workflow verifies the package, publishes the release, then downloads and checks the public assets. Other stable tags still create drafts for manual review.

**v1.2.0** 已获正式发布授权。标签必须与 Cargo.toml 一致，提交中需包含 `.github/release-notes/v1.2.0.md`。CI 和 GTK 启动检查通过后，工作流校验安装包、发布为 Latest，并重新下载安装包和校验文件检查。其他正式版标签仍创建草稿，供人工审核。

**Public preview opt-in.** A tag matching `vX.Y.Z-rc.N` publishes a pre-release after CI if the tagged commit includes a nonempty `.github/release-previews/<tag>.md`. Review that file before pushing. This path leaves the latest stable release unchanged.

**预览版发布。** 推送 `vX.Y.Z-rc.N` 标签时，如果该提交包含非空的 `.github/release-previews/<标签>.md`，CI 通过后会按这份说明发布预览版，保留原有的最新稳定版。推送前请检查说明。
