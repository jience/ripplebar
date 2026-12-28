# Changelog · 更新日志

[Releases · 版本下载](https://github.com/jience/ripplebar/releases) · [Roadmap · 路线图](ROADMAP.md)

## [Unreleased · 未发布](https://github.com/jience/ripplebar/compare/v1.0.0-rc.1...main)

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
