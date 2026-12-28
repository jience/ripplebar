# RippleBar 1.0 · Release checks / 发布验收

**Candidate / 候选版** `1.0.0-rc.1` · Ubuntu 24.04 amd64 · GNOME Shell 46 · Wayland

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
- [ ] Open preferences from the gear. Switch languages, themes and animations. Check all tabs at 85% and 120%. 从齿轮打开原设置窗口，检查五种语言、三种主题及两档缩放边界。
- [ ] Test shortcut focus, keyboard navigation and Escape. Ordinary hover must leave focus with the other application. 检查键盘操作和焦点回到原窗口，确认透明区可穿透。
- [ ] Drag multiple files, preview, pin, clear and undo. Verify copies and intact originals across screens. Check screenshot opt-in with a dedicated directory. 验证多文件拖放、固定、撤销、原件保留和专用截图目录。
- [ ] Confirm clipboard and history are off on a fresh install. Test dummy text and PNG, exclusions, expiry, locking and screen sharing. 检查默认关闭、排除列表、过期清理、锁屏和共享屏幕时的隐私。
- [ ] Test normal, urgent and actionable banners, hover, tray-only chat hints and Do Not Disturb. Confirm GNOME fallback. 验证普通、紧急、操作类通知以及微信和钉钉托盘提示。
- [ ] Run a short focus session. Pause, resume and stop. Verify the previous system notification setting is restored on exit. 验证专注计时、结束提示与免打扰恢复。
- [ ] Use two MPRIS players. Verify capability-dependent controls, local lyrics and volume. Test audio routing, battery and Bluetooth disconnection with a spare device. 测试播放器切换、本地歌词及真实音频设备。
- [ ] Test a local calendar and HTTPS meeting link. Observe a real browser download, launcher progress and an OBEX transfer where available. 验证本地日程、会议链接、不同下载来源和蓝牙传输。
- [ ] Test manual AI data and configured sources separately. Check expiry, 7/30-day switching and threshold behavior. 验证 AI 手动数据、来源接入、过期和提醒。
- [ ] Disable and re-enable the extension. Confirm no stale overlays, captured shortcuts or clipboard listeners. 禁用再启用后检查残留、快捷键及监听器。

## Release / 发布

**Public preview opt-in.** A tag matching `vX.Y.Z-rc.N` publishes a pre-release after CI if the tagged commit includes a nonempty `.github/release-previews/<tag>.md`. Review that file before pushing. This path leaves the latest stable release unchanged. All other tags use the draft flow below.

**预览版发布。** 推送 `vX.Y.Z-rc.N` 标签时，如果该提交包含非空的 `.github/release-previews/<标签>.md`，CI 通过后会按这份说明发布预览版，保留原有的最新稳定版。推送前请检查说明。其他标签仍按下方草稿流程处理。

Keep this candidate separate from the final version. Use an annotated candidate tag for a preview. After live validation, refresh the Rust package and lockfile versions together, replace the candidate wording in the guides and changelog, rebuild and run CI on the final commit. Push the corresponding version tag only on the verified commit. The release workflow creates a draft with the DEB and SHA256SUMS. Review both files and the release notes before publishing.

候选版和稳定版分别打标签。真机验收后同步更新 Cargo.toml、Cargo.lock、指南和更新日志，重新打包并验证最终提交。发布工作流会创建草稿，核对 DEB、校验文件和发行说明后再正式发布。
