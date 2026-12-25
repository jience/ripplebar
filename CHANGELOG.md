# Changelog · 更新日志

[Releases · 版本下载](https://github.com/jience/ripplebar/releases) · [Roadmap · 路线图](ROADMAP.md)

## [Unreleased · 未发布](https://github.com/jience/ripplebar/compare/v0.4.0...main)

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
