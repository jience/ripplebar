# Changelog · 更新日志

[Releases · 版本下载](https://github.com/jience/ripplebar/releases) · [Roadmap · 路线图](ROADMAP.md)

## [Unreleased · 未发布](https://github.com/jience/ripplebar/compare/v2.0.0...main)

## [2.0.0](https://github.com/jience/ripplebar/releases/tag/v2.0.0) · 2026-12-31

- **Performance · 性能** — Playback pauses and hover delays now use a single wake-up timer. Album art loads without polling, and switching tracks discards outdated results. Fixed a leaked icon file reference and reduced drawing work for glows and Twin Islands. 音乐暂停后的 5 秒保留期和悬停延迟改为定时唤醒。封面加载完成后直接通知界面，切歌时丢弃旧结果。修复图标文件引用泄漏，减少光晕和双岛分合的绘制开销。
- **Multiple displays · 多屏唤出** — Summon the island at the clock, a secondary display’s top edge or the pointer using your shortcut. Bring an open tool across without losing your place. Pointer follow now has its own delay and pauses during drags. 新增「按需唤出」，可通过主屏时钟、副屏顶部或快捷键跨屏使用灵动岛。用快捷键带走已打开的工具时保留当前页面。跟随鼠标支持调整停留时间，拖拽期间暂停移动。
- **Motion · 动效** — Choose Balanced, Soft or Snappy. Twin Islands can flow apart and rejoin, and you can turn that effect off while keeping both cards. Switching panels or returning from a notification reveals the current content without replaying the previous message. 新增均衡、柔和、迅捷三档手感。双岛分合时带有流体过渡，可独立关闭。切换面板、首页翻页和通知结束后按当前内容过渡，不会重放上条消息。
- **Dashboard layouts · 首页布局** — Pick Spotlight, Grid or Compact, drag cards across pages and right-click a card to feature it. Save up to five local presets without changing data sources. 支持重点、等分和紧凑布局，跨页拖动排序，右键设置主卡。最多保存五份本地方案，应用时保留数据源设置。
- **File shelf · 文件暂存** — Filter by type and select across pages. Batch removal keeps pinned references, and Undo restores the original order. Drag previews use cached thumbnails and counts when available. 新增按类型筛选、跨页全选、批量移除及按原顺序撤销。批量移除保留固定项，拖放预览按可用数据展示缩略图与数量。
- **Adaptive layout · 自适应布局** — Ink puts a focus dial beside the essentials. Twin Islands keeps the timer on a separate card while you work with another tool. Click the side button to pause or resume. 墨影单岛以专注表盘为主，双栖将计时器移到侧岛，切换任务时也能暂停和继续。
- **Morning Mist · 晨雾** — Choose a light theme with translucent surfaces, illustrated weather, a record sleeve and a file list. It can follow the system light setting. 新增独立浅色主题，搭配天气插画、唱片封套与文件列表，支持跟随系统明暗模式。
- **Navigation and files · 导航与文件** — Overview, Music and Files come first on a fresh setup. Existing custom orders are preserved. The shelf shows type icons and the total size of selected files when known. 新安装默认显示概览、音乐和文件，保留旧版自定义顺序。暂存区按类型绘制图标，可显示已选文件的总大小。

## [1.9.0](https://github.com/jience/ripplebar/releases/tag/v1.9.0) · 2026-12-30

- **Synced lyrics · 动态歌词** — Highlight timed words in enhanced LRC files and estimate progress between ordinary line timestamps. Local files only. 支持本地增强 LRC 的字词高亮和换行过渡，普通 LRC 在相邻行之间估算进度，拖动时同步预览。
- **Music sources · 播放器切换** — Select the player to control without starting it. Drag volume, preview seeks and switch between shuffle and repeat modes when supported. 可切换控制对象，保留各播放器的播放状态。按播放器能力提供拖动音量、进度预览、随机与循环控制。
- **Artwork and spectrum · 封面与频谱** — The compact player shows the artist and progress. Album colors blend across track changes. Two new visualizers, Particles and Liquid waves, use the existing opt-in system output. 迷你播放器补充艺人和进度，切歌时封面色彩平滑过渡。新增粒子和液态波浪频谱，系统输出采集仍默认关闭。

## [1.8.0](https://github.com/jience/ripplebar/releases/tag/v1.8.0) · 2026-12-30

- **Inbox · 消息中心** — Browse recent alerts by app, expand a group and clear its history independently. History remains opt-in and in memory. 回看按应用分组，同标题、不同正文的通知逐条保留，支持单独清除一组。回看仍需主动开启，记录仅保存在内存中。
- **Duplicate alerts · 通知去重** — Repeated renders of a GNOME notification no longer add history entries. A matching WeChat or DingTalk banner takes precedence over a tray hint. 修复重绘重复记录和托盘连续闪烁时重复提醒的问题，微信、钉钉的系统通知优先于同一应用的托盘提示。
- **Snoozed alerts · 稍后提醒** — See pending reminders in time order. Reschedule one for 5, 10 or 30 minutes from now, or cancel it without affecting the others. 稍后提醒按到期时间排列，可单独改期或取消。清空回看和清除本地提示均保留待提醒队列。

## [1.7.0](https://github.com/jience/ripplebar/releases/tag/v1.7.0) · 2026-12-30

- **Dashboard · 智能首页** — Open `island --dashboard` to see up to seven cards. Meetings starting within 15 minutes, countdowns, active focus sessions and transfers move up automatically. 新增七种首页卡片，优先显示 15 分钟内的日程、倒计时、进行中的专注和传输。
- **Clock · 综合摘要** — Show two values beside the clock or three below it. Choose the default panel, turn off smart ordering or hide individual cards in preferences. 时钟两侧可显示两项摘要，下方悬浮时最多显示三项。可设为默认面板、关闭智能排序或单独隐藏组件。
- **Forecast · 天气预报** — Switch between five saved cities, browse the next 24 hours and see local sunrise and sunset. Weather animation respects reduced motion. 支持在最多五座已保存城市间切换，查看未来 24 小时预报与当地日出日落。天气背景动效遵循轻量动画设置。
- **Optional weather data · 可选天气数据** — Enable US AQI or a rain alert for the next hour separately. Both are off by default. 空气质量和未来一小时降雨提醒默认关闭，可分别开启。提醒遵循通知设置和系统免打扰。

## [1.6.0](https://github.com/jience/ripplebar/releases/tag/v1.6.0) · 2026-12-30

- **Displays · 多屏定位** — Click a display on the placement map, locate the island and try the highlighted entry point. 可点击布局图选屏，定位灵动岛并测试唤出，副屏支持在顶部中央悬停展开。
- **Preferences · 设置** — Replay the first-use guide, check for shortcut conflicts and search across pages with Ctrl+F. 支持重播首次引导、快捷键冲突提示、Ctrl+F 跨页搜索与跳转。
- **Weather · 天气** — Choose a region when city names match and retry failed forecasts after reconnecting. 支持选择同名城市所属地区，恢复联网后提前重试。
- **Interaction · 交互** — Right-click the panel header to close it, keep glass edges clear and use Enter to activate the same AI controls as a click. 统一工具栏并支持右键收起，修复玻璃边缘白线及 AI 用量键盘操作不一致的问题。
- **Rendering · 绘制** — Limit redraws for a lone unread pulse to 20 Hz while keeping player and transition animations on the frame clock. 仅未读灯在动画时以 20 Hz 重绘，保留播放器和过渡动画的刷新方式。

## [1.5.0](https://github.com/jience/ripplebar/releases/tag/v1.5.0) · 2026-12-30

- **Weather · 天气** — Check current conditions and a three-day forecast in the island or put the temperature beside the clock. Choose a city or use the first saved city in GNOME Weather. Online weather is off by default. 新增当前天气、三天预报和时钟温度摘要，可手动输入城市或使用 GNOME 天气中保存的首个城市，联网默认关闭。
- **Dual islands · 双岛并行** — Keep the Adaptive theme and live spectrum when the focus timer appears next to the player. 修复双栏展开后自适应主题样式改变、音乐频谱消失的问题。
- **Glass · 玻璃主题** — Keep the blur behind the controls when GNOME reorders windows. 修复切换窗口后流光玻璃和液态玻璃的模糊层遮挡文字和按钮的问题。
- **Previews · 效果预览** — Updated English and Chinese demos show weather, reminders, audio devices and transfers. 更新中英文首页动图和天气、提醒、音频设备、传输等功能示例。

## [1.4.0](https://github.com/jience/ripplebar/releases/tag/v1.4.0) · 2026-12-29

- **Desktop · 桌面** — Choose a fixed display, follow the pointer or follow the focused window. Pin the expanded player or a hover panel. 固定位置、跟随鼠标或活动窗口，支持临时固定播放器和悬停面板。
- **Appearance · 外观** — Liquid Glass with three finishes, magnetic clock feedback and an optional PipeWire output spectrum with bars, waves and rings. 液态玻璃、时钟磁吸与三种输出频谱，频谱默认关闭。
- **Messages · 消息** — Local WeChat and DingTalk indicators and session-only reminders after 5, 10 or 30 minutes. 微信与钉钉本地呼吸灯，支持在本次运行中延后提醒。
- **Quick launcher · 快捷启动器** — Launch or reorder up to six installed apps without changing GNOME favorites. 可启动、拖动排序最多六个应用，不改动系统收藏夹。

## [1.3.0](https://github.com/jience/ripplebar/releases/tag/v1.3.0) · 2026-12-28

- **Appearance · 外观** — Live previews, named presets, cover accents, system light/dark themes and independent per-display sizes. 实时预览、外观方案、封面取色、明暗主题和分屏尺寸。
- **Interaction · 交互** — Smoother panel, cover and dual-island transitions. Restore all ten navigation rows and preserve timer changes during configuration updates. 优化面板、封面与双岛过渡，恢复十项导航排序，调整外观不再重置待启动的计时。
- **AI usage · AI 用量** — Dual quota windows, sync status, refresh all and separate DeepSeek balance alerts in CNY and USD. 双额度窗口、同步状态、一键刷新与分币种低余额提醒。
- **Integration · 集成** — Coalesced input regions, experimental GNOME 47/48 support and version-independent release workflows. 合并输入区域，实验性适配 GNOME 47/48，发布流程自动识别标签版本。

## [1.2.0](https://github.com/jience/ripplebar/releases/tag/v1.2.0) · 2026-12-28

- **Automatic updates · 自动获取** — Turn on each service separately in Settings → AI. Existing manual values and imports are preserved. 在「设置 → AI」中按服务开启自动获取，保留原有手动值和导入记录。
- **Claude Code and Codex · 额度** — Use the Claude Code status line and the signed-in Codex CLI. Context usage has a separate label. ChatGPT shows Codex limits only. 通过 Claude Code 状态行和已登录的 Codex CLI 获取额度，上下文占用单独标注。ChatGPT 栏仅显示 Codex 额度。
- **Gemini and DeepSeek · 轮次与余额** — Track local Gemini CLI turns against a daily goal and check the DeepSeek API balance in CNY or USD. 统计本机 Gemini CLI 每日对话轮次，查看 DeepSeek API 人民币或美元余额。
- **Privacy · 隐私** — Online queries pause during screen lock and privacy-protected screen sharing. DeepSeek keys can be stored in the system keyring. 锁屏和启用隐私保护的屏幕共享期间暂停联网轮询，DeepSeek 密钥可存入系统密钥环。

## [1.1.0](https://github.com/jience/ripplebar/releases/tag/v1.1.0) · 2026-12-28

- **Navigation · 导航** — The first three tools stay visible when more than four are enabled. Open More or press M to reach the rest. 工具超过四个时，前三项常驻，其他工具收进「更多」。按 M 也能展开菜单。

- **Adaptive and Vinyl · 自适应与黑胶** — Compact clock progress, panoramic artwork, parallel music and timer cards, separate notifications and an optional record player theme. 时钟进度细线、全幅封面、音乐与专注双岛、独立消息卡片和可选的黑胶主题。
- **Interaction · 交互** — Click the side card to switch tasks. The gaps between islands let clicks pass through. 点击侧卡切换任务，岛体间的空隙保留给下方窗口。
- **Upgrades · 升级** — Preserve existing themes and recognize the published RC1 extension during per-user upgrades. 用户级安装可从 RC1 升级，保留已有主题选择和个人配置。

## [1.0.0-rc.1](https://github.com/jience/ripplebar/releases/tag/v1.0.0-rc.1) · Release candidate · 候选版

- Icon navigation, keyboard controls, three themes and one idle display selector. 图标导航、键盘操作、三套主题和统一的空闲显示设置。
- Focus timer, local calendar, media controls and a file shelf with multi-select, previews, pins and undo. 新增专注计时、本地日程、多播放器控制、文件多选、预览、固定和撤销。
- Optional clipboard history, alert grouping, screenshot collection, transfers and Bluetooth indicators. 剪贴板、通知回看、自动截图暂存、传输和蓝牙状态均可单独开启。
- Per-service AI thresholds, ordering and 7/30-day charts. 支持独立阈值、服务排序及 7 天和 30 天趋势图。
- Live GNOME 46 validation is pending. 尚待 GNOME 46 真机验收，未发布稳定版。

## [0.5.0](https://github.com/jience/ripplebar/releases/tag/v0.5.0)

- **Languages · 界面语言** — Choose the system default or one of five languages in the existing GNOME extension preferences. The system clock keeps its format.
  在原有 GNOME 扩展设置的「外观」页选择跟随系统、简体中文、繁体中文、英语、日语或韩语。系统时钟格式保持不变。
- **AI usage · AI 用量** — Open `island --ai` for a list or rings, seven-day history, optional idle summaries and threshold alerts.
  运行 `island --ai` 查看列表或圆环概览及近七天记录。空闲摘要和阈值提醒可在设置中开启。
- **Usage sources · 数据来源** — Enter percentages manually or use the optional `island-usage` helper with Claude Code, Codex, Gemini CLI and API clients. The ChatGPT entry reports Codex quota only.
  可手动填写用量，或通过 `island-usage` 接入 Claude Code、Codex、Gemini CLI 和 DeepSeek 等 API 客户端。ChatGPT 栏的自动数据仅代表 Codex 额度。

- Added release and repository badges plus a DEB installation path to both READMEs.
  中英文首页增加仓库徽章、下载入口和 DEB 安装步骤。
- Added CI for pushes and pull requests to `main`. Matching version tags trigger package verification and a release draft for manual review.
  增加主分支和 PR 检查。版本标签与项目版本一致时，自动校验安装包并创建发布草稿。
- Added contribution and security guidance, a roadmap, issue forms and a pull request template.
  新增贡献与安全反馈指南、路线图、问题表单和 PR 模板。

## [0.4.0](https://github.com/jience/ripplebar/releases/tag/v0.4.0) · 2026-12-25

First tagged version for Ubuntu 24.04 LTS, GNOME Shell 46 and Wayland.
首个带标签的版本，面向 Ubuntu 24.04 LTS、GNOME Shell 46 和 Wayland。

- **Clock · 时钟** — Inline and stacked layouts, four hover effects and native calendar access. 支持单行与双行布局、四种悬停动效和原生日历。
- **Media · 播放** — MPRIS controls, album colors and seeking when supported. 支持媒体控制、封面取色和可用时的进度跳转。
- **Files · 文件** — A temporary shelf for up to 40 local files and folders. 临时存放最多 40 个本地文件与文件夹引用。
- **Desktop · 桌面** — Notifications, WeChat and DingTalk tray hints, system activity, audio and brightness feedback. 支持通知、微信与钉钉托盘提示、系统监控、音量和亮度反馈。
- **Preferences · 设置** — Live appearance controls, privacy options and display selection. 可实时调整外观、通知隐私与目标显示器。

For package names, upgrade steps and compatibility limits, see the [user guide](docs/guide.md). 安装方式、升级步骤和兼容性限制见[中文指南](docs/guide.zh-CN.md)。
