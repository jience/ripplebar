# RippleBar · Launch copy / 发布文案

[Repository · 项目](https://github.com/jience/ripplebar) · [Downloads · 下载](https://github.com/jience/ripplebar/releases) · [Demo timeline · 视频分镜](README.md)

**Before posting / 发布前**

- Pick one community and adapt the wording to its rules. Disclose that you maintain the project. The demo uses the app renderer with sample data and staged desktop interactions.
- 先核对社区规则，再用自己的话介绍项目。视频里的灵动岛由产品代码绘制，指针、桌面和拖放使用模拟场景。别把视频称作真实桌面录屏。
- Test the public links in a signed-out window. For installation posts, point to the release list and the amd64 package. The interface is primarily in Simplified Chinese.
- 确认公开下载地址可用。鼓励试用后描述操作体验，不组织拉票，不索取聊天截图或完整日志。

## Reddit · r/GNOME_Extensions

Post extension showcases in [r/GNOME_Extensions](https://www.reddit.com/r/GNOME_Extensions/submit/). The [r/gnome moderator announcement](https://www.reddit.com/r/gnome/comments/1yjp7h1/gnome_extensions_posts/) redirects extension posts there. Check the [current rules](https://www.reddit.com/r/GNOME_Extensions/about/rules/) and select the appropriate flair. Attach the demo only if video posts are available.

请在 r/GNOME_Extensions 发帖，按发帖页要求选择 Flair。若不支持视频，可改用文字帖并链接到仓库首页的动图。下方只复制标题和正文，发帖前按实际体验调整。

**Title**

RippleBar adds music controls and a temporary file shelf to the GNOME 46 clock

**Post**

I maintain RippleBar, a GNOME Shell extension paired with a Rust and GTK 4 app. I used Codex to help build it.

Hover over the clock to seek or skip a track. Click the time and you still get the calendar.

I use two monitors, so I also added a file shelf. Press **Super + Shift + I**, drop in a file, switch to the other screen and drag it out to copy it.

It currently targets Ubuntu 24.04 with GNOME 46 on Wayland. Most UI labels are in Simplified Chinese. The demo uses RippleBar’s renderer with a simulated desktop and pointer.

I’m curious about the 150 ms hover delay. If you try it, does the player open by accident when you go to click the calendar?

[Source and English instructions](https://github.com/jience/ripplebar) · [DEB downloads](https://github.com/jience/ripplebar/releases)

## Reddit · Linux

Check [r/linux rules](https://www.reddit.com/r/linux/about/rules). Use a separate technical discussion only if the community welcomes it.

**Title**

Building a clock-anchored GTK 4 window on GNOME Wayland

**Post**

I maintain RippleBar, a Rust desktop app that opens a media player below GNOME’s clock. The most interesting problem was getting two different surfaces to behave like a single control.

A small Shell extension positions the Wayland window. Rust draws the notch with Cairo and computes the pointer input region from the same outline. That lets the transparent corners pass clicks through to the window below. A short grace period lets the pointer travel from the clock to the player.

The current target is GNOME 46 on Ubuntu 24.04. I’d particularly appreciate reports from mixed-scale dual monitors. If the notch is off-center, which display is primary, where is the dock, and what are the two scale factors?

[Source](https://github.com/jience/ripplebar) · [Architecture and setup](https://github.com/jience/ripplebar/blob/main/docs/guide.md)

## Reddit · Desktop showcase

Check [r/unixporn rules](https://www.reddit.com/r/unixporn/about/rules). For a desktop showcase, use a real screenshot of your actual setup, with private notifications hidden. Describe the theme, icons, wallpaper and display arrangement you actually used. The promotional clip is a rendered demo, so keep it separate from a genuine desktop screenshot.

**Suggested title**

[GNOME] A clock that unfolds into a music player

**Project note**

I built the clock integration with Rust, GTK 4 and a GNOME Shell extension. The compact layout keeps the cover and waveform on either side of the time. The stacked layout leaves the song title visible underneath. [RippleBar source](https://github.com/jience/ripplebar)

## Hacker News · Author checklist

Write your own submission and comments. The [HN guidelines](https://news.ycombinator.com/newsguidelines.html) prohibit generated or AI-edited text in comments. See the [Show HN guidelines](https://news.ycombinator.com/showhn.html) before submitting.

- Use the project URL. Make the demo command and download easy to find.
- 亲自讲一个技术取舍，例如为何同时需要 Rust 窗口和 GNOME 扩展，或输入区域如何跟随反向圆弧。
- 标明适配范围和中文界面。说明哪些场景已在真机验证，哪些只有模拟测试。不要邀请他人投票。

## V2EX · 分享创造

发布前查看 [V2EX FAQ](https://www.v2ex.com/faq)，按版块要求调整。

**标题**

给 Ubuntu 的时钟加了个播放器，顺手解决了双屏拖文件的问题

**正文**

用两块屏幕时，有两个小动作容易打断思路。一个是听歌时想回放刚才那几秒，另一个是拖着文件找被挡住的目标窗口。

于是做了 RippleBar（涟漪岛）。鼠标移到时间上，播放器会沿着水波展开，移开后收回去。直接点时间还是系统日历。按 Super + Shift + I 还能打开临时文件架，把文件先放上去，切换窗口后再拖出来。清空列表不会删除原件。

项目用 Rust、GTK 4 和 GNOME Shell 扩展实现，现在适配 Ubuntu 24.04、GNOME 46、Wayland。主要界面是简体中文。附件是用产品代码渲染的交互演示。

想请同样用 GNOME 的朋友试着点一下日历。播放器会不会展开得太快？如果方便，也请说一下你使用的缩放比例。

- [项目源码](https://github.com/jience/ripplebar)
- [中文说明](https://github.com/jience/ripplebar/blob/main/README.zh-CN.md)
- [安装包](https://github.com/jience/ripplebar/releases)

## 掘金 · 技术分享

**标题**

Rust + GTK 4 做桌面灵动岛，怎么让它对齐 GNOME 时钟？

**正文**

最早我把灵动岛放在显示器正中间。接上第二块屏幕后才发现，时钟的中心和屏幕的中心可能有偏差。GNOME 顶栏会考虑工作区的位置，左侧 Dock 就可能影响时钟的位置。

现在由扩展读取时钟文字的实际坐标。Rust 程序保持透明窗口的尺寸稳定，由 Cairo 绘制变化中的外形，再用同一套轮廓计算接收鼠标事件的区域。这让播放器展开时可以覆盖桌面，同时让透明边角下方的窗口继续响应点击。

另一个细节发生在鼠标穿过顶栏下沿时。指针从 Shell 进入 GTK 窗口，中间可能短暂离开两边的命中区。程序给这段移动留了缓冲，避免按钮还没点到，播放器就缩回去了。

代码入口是 [时钟交互](https://github.com/jience/ripplebar/blob/main/extension/clock.js)、[窗口定位](https://github.com/jience/ripplebar/blob/main/extension/extension.js) 和 [Rust 输入区域](https://github.com/jience/ripplebar/blob/main/src/app.rs)。适配环境为 Ubuntu 24.04、GNOME 46、Wayland。[下载和试用](https://github.com/jience/ripplebar/releases)

## 哔哩哔哩 · 视频

**标题**

给 Ubuntu 时钟加上灵动岛，22 秒看完切歌、跨屏拖文件和四种动效

**简介**

这是我做的 RippleBar（涟漪岛）。悬停时钟控制音乐，点击时间照常打开日历。按 Super + Shift + I 可暂存文件，在另一块屏幕上拖出副本。

- 00:00 悬停时钟
- 00:03 切换歌曲
- 00:06 微信未读提醒
- 00:09 双屏文件暂存
- 00:13 音量和亮度
- 00:16 四种展开动效
- 00:19 项目地址

适配 Ubuntu 24.04、GNOME 46、Wayland。视频使用实际界面渲染代码和示例数据，桌面、指针和文件移动为模拟演示。

[源码](https://github.com/jience/ripplebar) · [下载](https://github.com/jience/ripplebar/releases)

**标签建议**　Ubuntu / GNOME / Linux 桌面 / Rust / 桌面美化 / 效率工具

## 少数派 · 体验分享

**标题**

我把 Ubuntu 顶栏时钟变成了双屏工作时的文件中转站

**正文**

假设你从左屏的文件管理器里选中一份 PDF，才发现右屏要接收它的窗口还没打开。你可能得先松手，切过去找窗口，再回到左屏找一次文件。

用 RippleBar 时，可以先按 Super + Shift + I，把 PDF 放进暂存区。准备好另一块屏幕的目标文件夹后，直接拖出副本。暂存区只记住原文件的位置，最多保留 40 项。它适合临时中转，重命名原文件或退出程序后，再去找它就可能找不到了。

平常我把它收在时钟旁。悬停时能切歌，点击仍然看日历。想要更安静的桌面，也可以关闭动画或隐藏消息详情。

我目前把它做成了适用于 Ubuntu 24.04、GNOME 46、Wayland 的小工具。[中文使用说明](https://github.com/jience/ripplebar/blob/main/README.zh-CN.md) · [下载](https://github.com/jience/ripplebar/releases)

## Short captions · 短文案

**English**

Hover for music. Click for your calendar. I built RippleBar for GNOME 46 on Wayland. It also holds files while you switch windows. See the 22-second rendered demo and try it on Ubuntu 24.04.

https://github.com/jience/ripplebar

**中文**

鼠标移到时钟上切歌，点击时间看日历，双屏之间还能暂存文件。这是我用 Rust 做的 RippleBar 涟漪岛。22 秒看完主要交互，适配 Ubuntu 24.04、GNOME 46 和 Wayland。

https://github.com/jience/ripplebar
