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
  GNOME 时钟旁的桌面灵动岛，能控制音乐、暂存文件、查看系统状态。<br>
  <sub>Ubuntu 24.04 LTS · GNOME Shell 46 · Wayland · Rust + GTK 4</sub>
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong> &nbsp; / &nbsp;
  <a href="#日常怎么用">日常怎么用</a> · <a href="#快速开始">快速开始</a> · <a href="#选一种喜欢的展开方式">外观与动效</a> · <a href="docs/guide.zh-CN.md">使用指南</a>
</p>

<p align="center">
  <a href="https://github.com/jience/ripplebar/releases"><img src="https://img.shields.io/badge/Download-Ubuntu%20DEB-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white" alt="前往 GitHub Releases 下载 Ubuntu DEB 安装包"></a>
</p>

<p align="center">
  <img src="docs/assets/clock.gif" width="768" alt="鼠标悬停在 GNOME 时钟上，水波展开，露出专辑封面、进度条和播放按钮。移开后播放器收回顶栏。"><br>
  <sub>动图使用 RippleBar 实际绘制代码，桌面顶栏和指针为模拟场景。界面以简体中文为主。</sub>
</p>

## 日常怎么用

### 跨屏复制 PDF，目标文件夹还没打开怎么办？

1. 按 <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> 打开[文件暂存区](docs/assets/shelf.png)，把 `Trip.pdf` 拖进去。
2. 松开鼠标，去右屏打开目标文件夹。用单屏时，也可以切换到另一个工作区。
3. 从暂存区把 PDF 拖到目标文件夹，复制一份。点卡片上的 **×** 就能移除暂存项，原文件仍在左屏的目录里。

<p align="center">
  <img src="docs/assets/shelf-demo.gif" width="768" alt="双屏拖放演示。Trip.pdf 从左屏进入暂存区，再被拖到右屏，左侧原文件仍在。"><br>
  <sub>模拟双屏拖放过程。目标应用需要支持文件拖放。</sub>
</p>

**准备邮件附件时也能用。** 从不同目录把报价单、照片和压缩包拖进暂存区，关掉面板专心写邮件。写完再打开面板，把文件逐个拖到邮件的附件区。

### 边写文档边听歌

| 场景 | 直接这样做 |
| :--- | :--- |
| 写文档时想重听一句 | 悬停时钟，往回拖动进度条。移开鼠标，播放器自动收起。 |
| 电话响了，想马上暂停 | 中键点击时钟，或在单行布局中点时间右侧的音波。 |
| 想回到正在播放的歌单 | 在单行布局中点时间左侧的封面，唤起支持此操作的播放器。 |
| 只想查一下下周的日期 | 左键点时间，照常打开 GNOME 日历。如果经常误触播放器，可在 **交互** 里调长悬停延迟。 |

切歌、暂停和进度跳转取决于播放器提供的 MPRIS 控制能力。灰色按钮表示当前操作不可用。

### 开会、共享屏幕和通勤

| 共享屏幕时隐藏消息正文 | 换到更亮的会议室时调节屏幕 |
| :--- | :--- |
| ![开启隐私模式前的示例通知，含姓名和消息正文](docs/assets/notification.png) | ![使用亮度键时，灵动岛显示屏幕亮度为 68%](docs/assets/brightness.png) |
| 图中是普通通知。开启 **提醒 → 隐藏通知详情** 后，岛上只显示应用名和通用提示。原生横幅与通知中心仍按 GNOME 设置显示。 | 按键盘亮度键查看百分比，连续按键会更新同一条提示。显示器实体按键如果绕过 GNOME，就不会触发提示。 |

- **微信或钉钉只闪图标时**，开启 **提醒 → 微信和钉钉托盘提醒**。检测到持续闪烁后，点提示打开对应应用，右键可提前收起。[了解托盘提醒的限制](docs/guide.zh-CN.md#微信和钉钉的群消息与私聊提醒)
- **准备加入语音会议时**，把默认音频输出切换到耳机，在灵动岛上核对设备名，再按音量键确认音量。
- **带笔记本离开工位时**，拔掉电源可看到电池供电提示。回到工位开始充电或电量充满时，也会短暂提示。

### 查看系统负载，安排双屏布局

- **视频会议卡顿时**，右键点时钟，选择 **系统监控**，对照 CPU 曲线、内存占用和上下行速度。网速需要两次采样，刚打开时可能先显示“—”。
- **上传大文件时**，打开 **外观 → 空闲时显示系统摘要**，点摘要查看实时上下行速度。这里显示整机网速，单个文件的进度仍在上传应用里查看。
- **想让灵动岛留在右屏时**，在 **外观 → 显示器** 里选对应接口。拔掉外接屏会回到主屏，重新接入后恢复选择。没有 GNOME 时钟的副屏使用双行布局。

## 快速开始

**Ubuntu 24.04（amd64）推荐使用 DEB 安装，无需 Rust。** 在 [Releases](https://github.com/jience/ripplebar/releases) 的 **Assets** 中下载 `_amd64.deb` 文件。在下载目录执行以下命令，版本号以实际文件名为准。

```bash
sudo apt install ./island-notch_0.4.0_amd64.deb
```

安装后注销并重新登录 Wayland 会话，然后[启用灵动岛](#启用灵动岛)。

<details>
<summary><strong>想先试用，或只为当前用户安装？展开查看源码方式</strong></summary>

### 从源码试用或安装

需要 **Rust 1.85+**、Cargo 和 GTK 4 运行库。已安装 DEB 的用户无需重复安装。可以用下方命令克隆仓库，或选择 **Code → Download ZIP** 下载源码，解压后进入包含 `Cargo.toml` 的目录。

```bash
git clone https://github.com/jience/ripplebar.git
cd ripplebar
```

**先试用，再安装。** 下面的命令会打开带示例数据的独立播放器，不会安装或启用 GNOME 扩展。在终端按 <kbd>Ctrl</kbd> + <kbd>C</kbd> 退出。

```bash
cargo run --release --locked --offline -- --standalone-demo
```

**把灵动岛放进顶栏。** 运行用户级安装脚本，然后注销并重新登录 Wayland 会话，让 GNOME 识别新扩展。

```bash
bash scripts/install.sh
```

</details>

### 启用灵动岛

重新登录后，启用 RippleBar 并打开设置。

```bash
gnome-extensions enable island@local
gnome-extensions prefs island@local
```

**试试悬停时钟。** 关闭设置窗口，把鼠标停在时间上。没有音乐播放时会展开系统监控，移开后自动隐藏。

想用示例歌曲体验水波动效？DEB 用户可以运行 `island --demo`，体验后用 `island --end-demo` 退出。源码用户在项目根目录运行时，把 `island` 换成 `target/release/island`。[排查方法](docs/guide.zh-CN.md#构建与检查)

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
