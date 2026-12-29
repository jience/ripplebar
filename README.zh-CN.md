<h1 align="center">
  <img src="docs/assets/ripplebar.svg" width="56" height="56" alt=""><br>
  RippleBar · 涟漪岛
</h1>

<p align="center">
  <a href="https://github.com/jience/ripplebar/stargazers"><img src="https://img.shields.io/github/stars/jience/ripplebar?style=flat-square&amp;color=ffb454&amp;logo=github" alt="GitHub Star 数"></a>
  <a href="https://github.com/jience/ripplebar/forks"><img src="https://img.shields.io/github/forks/jience/ripplebar?style=flat-square&amp;color=58a6ff" alt="GitHub Fork 数"></a>
  <a href="https://github.com/jience/ripplebar/releases/latest"><img src="https://img.shields.io/github/v/release/jience/ripplebar?style=flat-square&amp;color=42d392" alt="最新稳定版"></a>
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
  <a href="#快速开始">快速开始</a> · <a href="docs/guide.zh-CN.md">使用指南</a>
</p>

<p align="center">
  <a href="https://github.com/jience/ripplebar/releases"><img src="https://img.shields.io/badge/Download-Ubuntu%20DEB-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white" alt="前往 GitHub Releases 下载 Ubuntu DEB 安装包"></a>
</p>

<p align="center">
  <img src="docs/assets/clock.gif" width="768" alt="鼠标悬停在 GNOME 时钟上，水波展开，露出专辑封面、进度条和播放按钮。移开后播放器收回顶栏。"><br>
  <sub>灵动岛由 RippleBar 实际绘制，顶栏和指针为模拟场景。可在「设置 → 外观 → 界面语言」选择简体中文、繁體中文、English、日本語或 한국어。</sub>
</p>

## 日常怎么用

**1.4 新功能** · 在时钟旁固定播放器、跟随活动窗口换屏、延后消息提醒，或直接打开六个常用应用。[查看八项新功能](docs/guide.zh-CN.md#14-新功能)

| 液态玻璃与实时频谱 | 快捷启动器 |
| --- | --- |
| [![播放器渐变柱状频谱](docs/assets/daily/spectrum-bars.png)](docs/assets/daily/spectrum-bars.png) | [![灵动岛中的六个常用应用](docs/assets/daily/liquid-launcher.png)](docs/assets/daily/liquid-launcher.png) |

> 按 **Super + Shift + I** 打开面板，默认显示「文件」「专注」「消息」，其余工具在「更多」里。滚轮或 Tab 可切换全部已启用的工具。[查看导航设置](docs/guide.zh-CN.md#桌面工具) · [查看「更多」菜单](docs/assets/daily/more.png)

<sub>点击效果图可查看大图。灵动岛由 RippleBar 实际绘制，桌面、消息和系统数据为模拟示例。</sub>

### 跨屏复制 PDF，目标文件夹还没打开怎么办？

按 <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> 打开暂存区，把 `Trip.pdf` 拖进去。松开鼠标，去右屏打开目标文件夹，再把 PDF 从暂存区拖过去。单屏切换工作区时也可以这样做。

<p align="center">
  <img src="docs/assets/shelf-demo.gif" width="768" alt="双屏拖放演示。Trip.pdf 从左屏进入暂存区，再被拖到右屏，左侧原文件仍在。"><br>
  <sub>左屏保留原件，右屏得到副本。目标应用需要支持文件拖放。</sub>
</p>

| 打开暂存区 | 凑齐邮件附件 |
| :--- | :--- |
| [![空暂存区显示向下箭头，提示可拖入文件或文件夹](docs/assets/daily/files.png)](docs/assets/daily/files.png) | [![暂存区里并排放着旅行计划、海边照片、清单和压缩包四张卡片](docs/assets/daily/files-full.png)](docs/assets/daily/files-full.png) |
| 从不同目录拖入文件或文件夹。关掉面板去写邮件，暂存项还在。 | 点选多张卡片，一起拖进附件区。悬停卡片后点 **×** 只移除暂存项，原件仍在。 |

想让灵动岛留在右屏？在 **外观 → 显示器** 中选择对应接口。拔掉外接屏会回到主屏，重新接入后恢复选择。没有 GNOME 时钟的副屏使用双行布局。

### 边写文档边听歌

| 单行 · 封面和音波融入时钟 | 双行 · 一眼看到歌名 |
| :--- | :--- |
| [![顶栏时钟两侧显示封面和薄荷绿音波，下方有一条细进度线](docs/assets/daily/inline.png)](docs/assets/daily/inline.png) | [![时钟下方的小岛显示封面、歌名《落日航线》和音波](docs/assets/daily/stacked.png)](docs/assets/daily/stacked.png) |
| 点左侧封面唤起支持此操作的播放器，点右侧音波暂停或继续。 | 播放时，歌名显示在时间下方。电话响了，用鼠标中键点击时钟即可暂停。 |

左键点击时间，照常打开 GNOME 日历。经常误触播放器的话，可以在 **交互** 里调长悬停延迟。

### 悬停控制播放，右键查看系统负载

| 想重听刚才那一句 | 视频会议突然卡顿 |
| :--- | :--- |
| [![展开的播放器显示专辑封面、播放进度和上一首、暂停、下一首按钮](docs/assets/daily/music.png)](docs/assets/daily/music.png) | [![系统监控显示 CPU 曲线、40% 内存占用和实时下载、上传速度](docs/assets/daily/monitor.png)](docs/assets/daily/monitor.png) |
| 悬停时钟，往回拖动进度条。移开鼠标，播放器自动收起。可用操作取决于播放器的 MPRIS 支持，灰色按钮表示暂不可用。 | 右键点时钟，选择 **更多 → 系统监控**，对照 CPU 曲线、内存占用和上下行速度。网速需要两次采样，刚打开时可能先显示“—”。 |

上传大文件时，选择 **外观 → 空闲显示 → 系统监控**，点摘要查看整机网速。支持的下载和蓝牙任务还可以在「传输」中查看。

### 写作时专注，整理资料时回看剪贴板

| 专注计时 | 剪贴板 |
| :--- | :--- |
| [![专注倒计时和今日统计](docs/assets/daily/focus.png)](docs/assets/daily/focus.png) | [![内存剪贴板及收藏按钮](docs/assets/daily/clipboard.png)](docs/assets/daily/clipboard.png) |
| 可暂停、加时或开始休息。单行模式下，空闲时在系统时钟旁显示倒计时。 | 在设置中主动开启。点击一条记录复制回系统，再到目标窗口粘贴。 |

### 查看 AI 用量

按 <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd>，选择 **更多 → AI 用量**。在 **设置 → AI** 中选择布局、显示顺序和提醒阈值，点趋势图切换 7 天或 30 天记录。常驻摘要在 **外观 → 空闲显示** 中选择。

为需要的服务开启 **自动获取**，查看 Claude Code 和 Codex 额度、Gemini CLI 每日对话轮次、DeepSeek API 余额。原有的手动值和导入记录都会保留。[接入用量来源](docs/guide.zh-CN.md#ai-用量)

当来源同时提供两个窗口时，可以[同时查看五小时与每周额度](docs/assets/daily/ai-windows.png)。点击 **↻** 即可刷新已接入的 Codex 和 DeepSeek，也可以在 **设置 → AI** 设置 DeepSeek 低余额提醒。

<p align="center">
  <img src="docs/assets/daily/ai-auto.png" width="560" alt="AI 用量概览，示例展示 Claude 上下文占用、Codex 额度、Gemini 轮次与 DeepSeek 余额">
</p>

### 共享屏幕时隐藏消息详情

| 平时 · 显示通知详情 | 共享屏幕 · 隐藏通知详情 |
| :--- | :--- |
| [![普通通知显示林夏发来的消息“今晚一起去看日落吗？”](docs/assets/daily/notification.png)](docs/assets/daily/notification.png) | [![隐藏详情后，灵动岛只显示 Telegram 和“收到一条新通知”](docs/assets/daily/private.png)](docs/assets/daily/private.png) |

共享前开启 **提醒 → 隐藏通知详情**，岛上就只显示应用名和通用提示。GNOME 原生横幅和通知中心仍按系统设置显示。

### 微信和钉钉只有托盘图标在闪？

| 微信未读提醒 | 钉钉未读提醒 |
| :--- | :--- |
| [![微信图标旁显示“有未读提醒，点击打开微信”](docs/assets/daily/wechat.png)](docs/assets/daily/wechat.png) | [![钉钉图标旁显示“有未读提醒，点击打开钉钉”](docs/assets/daily/dingtalk.png)](docs/assets/daily/dingtalk.png) |

开启 **提醒 → 微信和钉钉托盘提醒**。检测到图标持续闪烁或未读角标变化时，岛上会提示有未读消息。左键点击打开应用，右键收起。仅凭托盘信号无法区分群聊和私聊，也无法显示正文。[了解托盘提醒的限制](docs/guide.zh-CN.md#微信和钉钉的群消息与私聊提醒)

### 开会和通勤

| 入会前调低音量 | 换到更亮的会议室 |
| :--- | :--- |
| [![音量提示显示蓝色进度条，音量为 42%](docs/assets/daily/volume.png)](docs/assets/daily/volume.png) | [![屏幕亮度提示显示黄色进度条，亮度为 68%](docs/assets/daily/brightness.png)](docs/assets/daily/brightness.png) |
| 按音量键查看百分比，连续按键会更新同一条提示。 | 按键盘亮度键查看亮度。绕过 GNOME 的显示器实体按键不会触发提示。 |

| 确认声音从耳机播放 | 带笔记本回到工位 |
| :--- | :--- |
| [![默认音频输出切换到 Studio Headphones 耳机](docs/assets/daily/headphones.png)](docs/assets/daily/headphones.png) | [![电池图标旁显示正在充电，当前电量为 82%](docs/assets/daily/charging.png)](docs/assets/daily/charging.png) |
| 把默认音频输出切换到耳机，在岛上核对设备名称。 | 接上电源开始充电时查看电量。拔掉电源或电量充满时也会短暂提示。 |

## 快速开始

**Ubuntu 24.04（amd64）推荐使用 DEB 安装，无需 Rust。** 将 [v1.4.0 安装包](https://github.com/jience/ripplebar/releases/download/v1.4.0/island-notch_1.4.0_amd64.deb) 和 [SHA256SUMS](https://github.com/jience/ripplebar/releases/download/v1.4.0/SHA256SUMS) 下载到同一个目录，在该目录执行以下命令。已通过源码脚本安装的用户请[从源码升级](docs/guide.zh-CN.md#从旧版本升级)。

```bash
sha256sum --check SHA256SUMS && sudo apt install ./island-notch_1.4.0_amd64.deb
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

RippleBar 1.4 默认使用 **自适应** 主题。在 **设置 → 外观 → 主题与外观** 中选择[液态玻璃](docs/assets/daily/liquid-player.png)，即可切换质感和调整模糊半径。实时频谱可在 **交互 → 音乐播放** 中单独开启。

在 **外观** 里可以[实时预览场景](docs/assets/daily/appearance.png)、从专辑封面取色、切换明暗主题和保存自定义方案。各显示器可以分别设置展开、收起和通知尺寸。

| 一边听歌一边专注 | 想要复古的播放器 |
| :--- | :--- |
| [![音乐主岛和专注计时侧卡](docs/assets/daily/duet-player.png)](docs/assets/daily/duet-player.png) | [![黑胶播放器、橙色数码管和实体风格按键](docs/assets/daily/vinyl-player.png)](docs/assets/daily/vinyl-player.png) |
| 点计时卡进入专注页，点侧卡的封面回到播放器。收到消息时，[通知单独显示](docs/assets/daily/duet-three.png)。 | 选择 **黑胶** 主题，播放时唱片随进度转动。专注页的旋钮支持滚轮加减时间。 |

想始终只显示一个面板，可在「外观」关闭 **双岛并行**。示例使用原创日落插画，实际播放时封面来自播放器。

在设置的 **外观 → 时钟与灵动岛** 中，选择[**单行融合**](docs/assets/clock.gif)可以让封面和音波分列时间两侧。想一直看到歌名，可以选择[**双行融合**](docs/assets/stacked.gif)，让歌名留在时钟下方。

**点击预览动效** &nbsp; [水波涟漪](docs/assets/clock.gif) · [极光流动](docs/assets/aurora.gif) · [星尘迸发](docs/assets/sparks.gif) · [弹性果冻](docs/assets/jelly.gif)

喜欢安静的桌面，可以选择“仅展开”或关闭动画。RippleBar 也会遵循系统动画设置。

## 兼容性与隐私

- v1.4.0 面向 **GNOME Shell 46 和 Wayland**，GNOME 47、48 为实验性支持。暂不支持 X11。
- 文件暂存最多保留 **40 项本地引用**，只有主动固定的路径会保留到下次启动。剪贴板、通知回看、自动收集截图和日历读取默认关闭。
- 在线专辑封面可以关闭。音波是装饰动画，不使用麦克风。微信和钉钉只有托盘信号时，只能提示应用有未读消息，无法识别群名或发件人。
- 为兼容已有安装，程序命令仍是 `island`，扩展标识仍是 `island@local`。

[配置示例](config.ini) · [升级](docs/guide.zh-CN.md#从旧版本升级) · [卸载](docs/guide.zh-CN.md#卸载) · [构建与测试](docs/guide.zh-CN.md#构建与检查)

---

**如果你想把 RippleBar 留在每天都用的桌面上，欢迎点一颗 Star ★。**

[反馈问题](https://github.com/jience/ripplebar/issues/new?template=bug_report.yml) · [功能建议](https://github.com/jience/ripplebar/issues/new?template=feature_request.yml) · [参与贡献](CONTRIBUTING.md) · [路线图](ROADMAP.md) · [更新日志](CHANGELOG.md) · [安全反馈](SECURITY.md)
