# RippleBar · Release checks / 发布验收

**Primary target / 主要目标** Ubuntu 24.04 amd64 · GNOME Shell 46 · Wayland

## Local checks / 本地检查

Run the commands in the repository root. Keep account data and screenshots containing real messages out of the repository.
在项目根目录执行。不要提交真实消息、剪贴板内容或账号信息。

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
G_DEBUG=fatal-warnings cargo test --locked --offline
for file in extension/*.js; do node --check --input-type=module < "$file" || exit 1; done
for file in tests/{banners,cities,config,desktop,preferences,system,weather}.js; do gjs -m "$file" || exit 1; done
python3 tests/usage.py
/usr/bin/python3 tests/release.py
node --experimental-vm-modules tests/clock.mjs
node --experimental-vm-modules tests/extension.mjs
node --experimental-vm-modules tests/session.mjs
cargo test --locked --offline frame_schedule -- --nocapture
cargo test --locked --offline playback_pause_frame_count -- --nocapture
bash scripts/package.sh
gjs -m tests/preview.js
bash tests/gtk-smoke.sh
```

The last check needs Xvfb, xauth, dbus-run-session, GTK 4 and libadwaita. It runs in temporary directories. It cannot validate Wayland placement.
最后一项使用独立的临时配置和虚拟显示器，还需在真实 Wayland 会话检查定位。

The pause test samples five seconds at 60 and 120 Hz with both clock layouts and animations on and off. Expect zero continuous frame requests from the pause alone. A one-shot timer still expires the player, and unrelated animations can request frames.
暂停测试按 60 Hz 和 120 Hz 模拟 5 秒，覆盖两种时钟布局和动画开关。单独等待暂停到期时，连续逐帧请求应为 0。到期时仍会唤醒一次，其他动画可独立请求绘制。

For offline motion previews, run `bash scripts/preview-effects.sh` with ImageMagick installed. Inspect `dist/effects/fusion.gif` (Soft, 55% speed) and `dist/effects/panels.gif` (Balanced, 65% speed). Both use sample data.
安装 ImageMagick 后运行 `bash scripts/preview-effects.sh`。检查上述两段示例动图，分别演示双岛分合、通知返回（柔和，55% 速度）及首页和面板切换（均衡，65% 速度）。

## Live GNOME session / 真机测试

- [ ] Select Summon on demand with HDMI-2 as primary and DP-2 at a different scale. Hover over the secondary edge and primary clock during playback. Move an open shelf with the shortcut and check the selection, page and size on both screens. 选择按需唤出，在缩放不同的两块屏幕上测试播放期间副屏顶部和主屏时钟唤出，快捷键迁移已打开的文件暂存，检查选择、页码及尺寸。
- [ ] Unplug the destination during dwell, change the primary display and reconnect. Try fullscreen on either screen, file and window drags, a privacy-protected share and the native calendar. 停留期间拔屏、切换主屏再接回，分别核对两屏全屏、文件和窗口拖拽、隐私共享与原生日历交互。
- [ ] Hover over the clock, leave mid-animation, then return. Compare all three profiles, 50% and 200% speed, light motion and system animations off. 悬停时钟，展开到一半移开再返回，分别检查三档手感、50% 和 200% 速度、轻量动画与系统关闭动画。
- [ ] With Adaptive and Twin Islands enabled, start and reset a timer during playback. Verify that the open gap passes clicks through at mixed scales. Turn off fluid transitions and check that the two cards still work. 自适应主题开启双岛并行，在播放中启动和重置计时器。混合缩放下确认分开后的缝隙可点击桌面，关闭流体过渡后仍能各自操作。
- [ ] Interrupt a pinned player or dashboard with a test notification. Dismiss it, switch tabs and start screen sharing. Verify no message text reappears. 用测试通知打断固定的播放器或首页，关闭通知后切换面板并开始屏幕共享，检查消息文字不再出现。
- [ ] In Dashboard, drag a card within a page and across the page switch. Cancel a drag outside the panel. Repeat on a scaled secondary display and verify the timer still toggles separately. 在首页测试页内和跨页拖动、岛外松手取消，在缩放副屏重复操作，确认专注按钮仍可单独暂停和继续。
- [ ] Keep preferences open, feature a card, move one with Shift+↑/↓ and restore a saved preset. Check keyboard focus, widget order, disabled data sources and changes after signing back in. 设置窗口打开时右键指定主卡，按 Shift+↑/↓ 移动，恢复已存方案。核对键盘焦点、卡片顺序、关闭的数据源及重新登录后的保存结果。
- [ ] Filter five images and a document across pages, pin one image, select all images and remove the selection. Undo and verify order, pins and file contents. 用五张图片和一份文档测试跨页筛选，固定一张图片，全选图片后批量移除。撤销后核对顺序、固定项和原件内容。
- [ ] Drag a local batch in and out, cancel it and test a portal source. Check counts when available, no preview details while sharing and copy-only drops. 测试本地多文件拖入、拖出、取消和门户来源。核对可用时的数量、共享时的隐私保护与仅复制行为。
- [ ] Compare a fresh installation with an older profile that only customized some tab positions. Verify hidden tools, keyboard order and saved looks after restart. 对比新安装与只修改过部分导航顺序的旧配置，重启后确认隐藏项、键盘顺序和已存外观方案。
- [ ] In Adaptive, start a timer and open Files, Music and Dashboard. Pause via the side button, open Focus from the rest of the card and verify clicks pass through the gap. 在自适应主题下开始专注并切换文件、音乐和概览，检查侧岛按钮暂停、卡片跳转和中间间隙穿透。
- [ ] Switch from Liquid Glass to Morning Mist and back while a panel is open. Test the file grid and list with four items, a folder, multiple pages and an external drop target. 打开面板时在液态玻璃和晨雾间切换，检查旧模糊层回收。用四个文件、文件夹、多页及跨窗口拖放对比网格和列表。
- [ ] With two players, choose a paused source, return to automatic selection and quit the chosen app. Switch tracks during a drag. Verify the new track keeps its position and volume. 在两个播放器间切换，选择暂停的来源、恢复自动选择、退出指定播放器。拖动中途切歌，核对新曲目的进度和音量。
- [ ] Use your own line-timed and word-timed LRC files. Check offset, artist-specific filenames, seeks, pause, screen sharing and reduced motion. 用自己的逐行、逐词 LRC 文件核对偏移、同名歌曲、拖动、暂停、共享及轻量动画。
- [ ] Compare Particles and Liquid waves in single and paired layouts. Verify changing styles leaves audio capture disabled until explicitly enabled. 检查粒子及液态波浪在单岛与双岛中的效果，确认切换样式不会自动开启采集。
- [ ] Enable history and send two apps the same test title and body. Repeat one alert, change its body and switch displays. Check that each app has a separate group and only the changed content adds a row. 开启通知回看，在两个应用中触发同名同内容的测试通知。重复发送、更新正文并切换屏幕，确认应用分组互不影响，重绘不增加记录。
- [ ] Try WeChat and DingTalk with an extended blink, a native banner before and after a blink, and a new alert after clearing. Check that declining badge counts never relight a cleared app. 验证微信与钉钉连续闪烁、系统横幅先后到达、清除后立即收到新消息，角标下降不应重新点亮已清除的应用。
- [ ] Snooze four alerts, reschedule one on the second page, cancel another, then clear history. Check the remaining queue through Do Not Disturb, lock and protected screen sharing. 安排四条稍后提醒，在第二页改期，取消另一条再清空回看。核对勿扰、锁屏及共享隐私保护后的队列、时间和脱敏内容。
- [ ] Open `island --dashboard`, change the card order, hide every card and reopen settings. Check the second group as a transfer completes. 用命令打开首页，调整排序、隐藏全部组件并重新打开设置。传输完成时检查第二组的点击与键盘焦点。
- [ ] Set Dashboard as the idle summary. Check clock clicks, the secondary display edge, music, notifications and private screen sharing. Verify a hidden monitor card stops sampling. 将首页设为空闲摘要，验证时钟点击、副屏唤出、音乐、消息和共享隐私，确认隐藏监控卡片后停止采样。
- [ ] Switch saved cities while preferences are open. Compare the next 24 hours and sun times against the city's local time. Verify Page Up and Page Down, reduced motion and disabling AQI. 设置窗口打开时切换已保存城市，对照当地时间检查逐小时预报和日出日落，检查双向翻页、轻量动画和关闭空气质量。
- [ ] Check the rain threshold with banners enabled, disabled and in Do Not Disturb. Verify a second refresh stays quiet after an accepted alert. 分别在允许通知、关闭通知和勿扰模式下测试降雨阈值，确认提醒出现后同城一小时内刷新不重复提示。
- [ ] On first launch, follow the hint into a panel, close it, then replay it from Interaction. Check that no banner, lock screen or sharing session gets an overlay. 跟随新手提示唤出并收起面板，在交互设置中重播，确认系统横幅、锁屏及共享时引导消失。
- [ ] Select each display on the map and compare Locate island and Test activation with the screen marker. Unplug the selected screen and check the fallback. 点击布局图中的显示器，对照定位、测试唤出与实际落屏，验证断线回退。
- [ ] Try an occupied shortcut and switch to an available one. Search for a nested setting with Ctrl+F and Enter in all five languages. 验证快捷键冲突和更换组合，切换五种语言后用 Ctrl+F 和回车跳转到折叠的设置项。
- [ ] Search for a city with several matches. Select a region and verify it after restarting. Test empty and partially configured AI overviews with Enter, pointer and a screen reader. 选择同名城市后重启，确认地点保持，验证 AI 空状态和部分接入时的回车、点击和读屏反馈。
- [ ] Compare CPU, frame cadence and power on the same display with an unread indicator, reduced motion, an expanded spectrum and a hidden island. The offline frame schedule only describes redraw requests. 在同一显示器上分别测试未读、轻量动画、频谱播放和完全隐藏的 CPU、帧率与功耗。离线调度测试仅统计绘制请求。
- [ ] Pause an automatically selected player for five seconds, then repeat and resume after four seconds. Try a pinned player and a manually selected player. Switch tracks quickly and verify the final cover. 自动选择音源时暂停 5 秒，确认到期收起。再次暂停并在第 4 秒恢复，确认不会误收起。检查固定和手选音源保持显示，快速切歌后显示最后一首的封面。

- [ ] Verify weather is off by default. Try a city name and the first saved GNOME city. Check Celsius, Fahrenheit, both clock layouts and `island --weather`. 确认天气默认关闭，测试手动输入和 GNOME 首个已保存城市、摄氏度与华氏度、两种时钟布局及命令行入口。
- [ ] Check cached data after a failed weather refresh, recovery, city changes, lock and privacy-protected sharing. 验证断网刷新后的缓存标记、恢复联网、切换城市、锁屏和共享隐私保护。
- [ ] With the Adaptive theme, start focus during playback. Confirm the expanded player keeps its colors and selected spectrum style beside the timer. 在自适应主题下播放音乐并开始专注，确认双岛展开后播放器保留原有配色和频谱样式。
- [ ] In both glass themes, switch windows and workspaces and enter and exit Overview. Check text and buttons stay clear even when the island size is unchanged. 分别在流光玻璃和液态玻璃下切换窗口及工作区，进入再退出概览，确认静止时文字和按钮也不会被模糊层遮住。
- [ ] Switch between fixed display, pointer and focused window. Test a brief crossing, negative monitor coordinates, mixed scales and unplugging the active display. 验证三种位置策略、短暂跨屏、负坐标、分数缩放和热插拔。
- [ ] Confirm the magnetic halo never intercepts calendar clicks. Check tone, blur, highlight and pinning while playing, pausing and receiving an alert. 检查磁吸光晕、日历点击、玻璃质感、模糊、高光及播放暂停和通知期间的固定状态。
- [ ] Test all five spectrum styles on a known output. Check the PipeWire graph on sink change, pause, collapse, lock, sharing and exit. Verify there is no microphone link. 验证五种频谱，在切换输出、暂停、收起、锁屏、共享和退出时检查音频连接，确认没有连接麦克风。
- [ ] Snooze a sample notification, cancel another and check post-lock redaction. Clear local indicators and check that no chat action was invoked. 验证延后、取消和锁屏脱敏，确认清除本地呼吸灯不会触发聊天操作。
- [ ] Launch an installed application from the island. Reorder six icons, restart the extension and confirm GNOME favorites are unchanged. 检查应用启动、拖动排序和重启后的顺序，确认 GNOME 收藏夹不变。

- [ ] Repeat the clock, calendar, grouped notification fallback, media keys, preferences and multi-display checks on GNOME 47 and 48 before promoting their experimental support. GNOME 47 和 48 仍需分别实测时钟、日历、分组通知回退、多媒体键、设置与多屏。
- [ ] Verify live preview, custom colors, day/night switching, saved presets, AI dual windows and low balance alerts. 验证实时预览、取色、明暗切换、外观方案、双额度和低余额提醒。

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

**Stable release opt-in.** A `vX.Y.Z` tag must match Cargo.toml. Adding a matching `.github/release-notes/<tag>.md` to the tagged commit opts into automatic publication as Latest. Include the tag and exact DEB filename in the reviewed notes. Missing notes produce a draft. Empty, symlinked or mismatched notes fail packaging. The workflow tests GTK, checks the DEB metadata and checksums, then downloads and verifies the published files. Version bumps require no workflow changes.

**正式版按标签发布。** `vX.Y.Z` 标签必须与 Cargo.toml 一致。在打标签的提交中加入 `.github/release-notes/<标签>.md` 即选择自动发布为 Latest，说明中须包含标签和准确的 DEB 文件名。未提供说明时保留草稿，空文件、符号链接或内容不匹配则停止。工作流执行 GTK 启动测试、包元数据与校验和检查，发布后重新下载验证。无需逐版修改工作流。

**Retry an unpublished stable tag.** After fixing the build environment on `main`, open **Actions → Release → Run workflow**. Select `main` and enter the existing tag, such as `v2.0.0`. The workflow checks out the tag and runs the full test suite before publishing. If a release already exists, inspect its assets first.

**重试尚未发布的正式标签。** 在 `main` 修复构建环境后，打开 **Actions → Release → Run workflow**。选择 `main`，填写已有标签，例如 `v2.0.0`。工作流会检出原标签的源码和说明，完整测试后再发布。若该版本已发布，请先检查已有附件。

**Public preview opt-in.** A tag matching `vX.Y.Z-rc.N` publishes a pre-release after CI if the tagged commit includes a nonempty `.github/release-previews/<tag>.md`. Review that file before pushing. This path leaves the latest stable release unchanged.

**预览版发布。** 推送 `vX.Y.Z-rc.N` 标签时，如果该提交包含非空的 `.github/release-previews/<标签>.md`，CI 通过后会按这份说明发布预览版，保留原有的最新稳定版。推送前请检查说明。
