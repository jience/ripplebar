<h1 align="center">
  <img src="docs/assets/ripplebar.svg" width="56" height="56" alt=""><br>
  RippleBar · 涟漪岛
</h1>

<p align="center">
  <a href="https://github.com/jience/ripplebar/stargazers"><img src="https://img.shields.io/github/stars/jience/ripplebar?style=flat-square&amp;color=ffb454&amp;logo=github" alt="GitHub Star 数"></a>
  <a href="https://github.com/jience/ripplebar/forks"><img src="https://img.shields.io/github/forks/jience/ripplebar?style=flat-square&amp;color=58a6ff" alt="GitHub Fork 数"></a>
  <a href="https://github.com/jience/ripplebar/releases"><img src="https://img.shields.io/github/v/release/jience/ripplebar?include_prereleases=true&amp;style=flat-square&amp;color=42d392" alt="最新版本，含预览版"></a>
  <img src="https://img.shields.io/badge/Ubuntu-24.04-E95420?style=flat-square&amp;logo=ubuntu&amp;logoColor=white" alt="Ubuntu 24.04">
  <img src="https://img.shields.io/badge/Rust-1.85%2B-CE422B?style=flat-square&amp;logo=rust" alt="Rust 1.85 或更新版本">
</p>

<p align="center">
  <strong>悬停切歌，点击看日历。</strong><br>
  用 Rust 和 GTK 4 打造的 GNOME 桌面灵动岛，就在系统时钟旁。
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong> &nbsp; / &nbsp;
  <a href="#快速开始">快速开始</a> · <a href="docs/guide.zh-CN.md">使用指南</a>
</p>

<p align="center">
  <a href="https://github.com/jience/ripplebar/releases"><img src="https://img.shields.io/badge/Download-Ubuntu%20DEB-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white" alt="前往 GitHub Releases 下载 Ubuntu DEB 安装包"></a>
</p>

<p align="center">
  <img src="docs/assets/clock.gif" width="768" alt="鼠标悬停在 GNOME 时钟上，水波展开，露出专辑封面、进度条和播放按钮。移开后播放器收回顶栏。"><br>
  <sub>动图使用 RippleBar 实际绘制代码，桌面顶栏和指针为模拟场景。界面以简体中文为主。</sub>
</p>

**Ubuntu 24.04 LTS · GNOME Shell 46 · Wayland**

写东西时听到一首喜欢的歌，抬眼就能看到时钟旁的专辑封面。鼠标移过去，歌名、进度条和播放按钮随水波展开，不用切换窗口就能重听刚才那一段。移开鼠标，播放器收回顶栏。点击时间，照常打开 GNOME 日历。

## 快速开始

**Ubuntu 24.04（amd64）推荐使用 DEB 安装。** 在 [Releases 页面](https://github.com/jience/ripplebar/releases)的 **Assets** 中下载以 `_amd64.deb` 结尾的文件。在下载目录执行以下命令，版本号以实际文件为准，无需安装 Rust。

```bash
sudo apt install ./island-notch_0.4.0_amd64.deb
```

安装后注销并重新登录 Wayland 会话，然后[启用灵动岛](#启用灵动岛)。DEB 和下方的用户级源码安装方式任选其一。

### 从源码试用或安装

在仓库页面选择 **Code → Download ZIP** 下载并解压源码，或直接克隆仓库。在包含 `Cargo.toml` 的目录打开终端。需要 **Rust 1.85 或更新版本**、Cargo 和 Ubuntu GNOME 桌面上的 GTK 4 运行库。

**先试用，再安装。** 下面的命令会打开带示例数据的独立播放器，不会安装或启用 GNOME 扩展。在终端按 <kbd>Ctrl</kbd> + <kbd>C</kbd> 退出。

```bash
cargo run --release --locked --offline -- --standalone-demo
```

**把灵动岛放进顶栏。** 运行用户级安装脚本，然后注销并重新登录 Wayland 会话，让 GNOME 识别新扩展。

```bash
bash scripts/install.sh
```

### 启用灵动岛

重新登录后，启用 RippleBar 并打开设置。

```bash
gnome-extensions enable island@local
gnome-extensions prefs island@local
```

**没看到灵动岛？** 默认空闲时它会隐藏。把鼠标移到时间上即可查看系统状态，或按 <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> 打开文件暂存。也可以[用示例歌曲体验时钟动效](docs/guide.zh-CN.md#音乐和通知)，或查看[排查方法](docs/guide.zh-CN.md#构建与检查)。

## 日常怎么用

| 跨窗口、跨屏幕传文件 | 调节音量和亮度 |
| :--- | :--- |
| ![暂存面板里的四个示例文件](docs/assets/shelf.png) | ![灵动岛显示屏幕亮度为 68%](docs/assets/brightness.png) |
| 把文件或文件夹拖进暂存区，切到另一块屏幕或工作区，再把需要的文件拖出来复制。清空列表不会删除原件。 | 按下音量键或亮度键，数值就出现在顶栏下方。切换耳机或接入电源时也会短暂提示，随后恢复音乐界面。 |

- **控制音乐。** 中键点击时钟即可播放或暂停。悬停后可切歌、拖动进度条，具体取决于播放器支持的 MPRIS 功能。
- **查看通知。** 消息到达时暂时接替播放器。你可以隐藏通知详情，也可以让 GNOME 继续显示原生横幅。
- **查看系统状态。** 按需查看 CPU、内存和网络上下行速度，也可以让摘要常驻顶栏。
- **选择显示器。** 跟随系统主屏，或固定在指定屏幕上。拔掉外接显示器后，灵动岛会自动回到主屏。

## 选一种喜欢的展开方式

在设置的 **外观 → 时钟与灵动岛** 中，选择[**单行融合**](docs/assets/clock.gif)可以让封面和音波分列时间两侧。想一直看到歌名，可以选择[**双行融合**](docs/assets/stacked.gif)，让歌名留在时钟下方。

**点击预览动效** &nbsp; [水波涟漪](docs/assets/clock.gif) · [极光流动](docs/assets/aurora.gif) · [星尘迸发](docs/assets/sparks.gif) · [弹性果冻](docs/assets/jelly.gif)

喜欢安静的桌面，可以选择“仅展开”或关闭动画。RippleBar 也会遵循系统动画设置。

## 兼容性与隐私

- 当前适配 **GNOME Shell 46 和 Wayland**。其他 GNOME 版本及 X11 暂不在支持范围内。
- 文件暂存最多保留 **40 项本地引用**，程序退出后清空。移动或重命名原文件可能导致引用失效。
- 在线专辑封面可以关闭。音波是装饰动画，不使用麦克风。微信和钉钉只有托盘信号时，只能提示应用有未读消息，无法识别群名或发件人。
- 为兼容已有安装，程序命令仍是 `island`，扩展标识仍是 `island@local`。

[配置示例](config.ini) · [升级](docs/guide.zh-CN.md#从旧版本升级) · [卸载](docs/guide.zh-CN.md#卸载) · [构建与测试](docs/guide.zh-CN.md#构建与检查)

---

**如果你想把 RippleBar 留在每天都用的桌面上，欢迎点一颗 Star ★。**

[反馈问题](https://github.com/jience/ripplebar/issues/new?template=bug_report.yml) · [功能建议](https://github.com/jience/ripplebar/issues/new?template=feature_request.yml) · [参与贡献](CONTRIBUTING.md) · [路线图](ROADMAP.md) · [更新日志](CHANGELOG.md) · [安全反馈](SECURITY.md)
