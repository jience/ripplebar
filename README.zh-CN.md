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
  GNOME 时钟旁的桌面灵动岛。听歌时看专注倒计时，忙起来就让消息稍后再提醒。<br>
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
  <img src="docs/assets/ripplebar-zh.gif" width="888" alt="音乐频谱与专注计时并排显示。新消息在下方展开，点击 10 分钟后，随后悬停时钟，水波再次展开播放器。"><br>
  <sub>RippleBar v1.9.0 · <a href="docs/assets/daily/weather.png">天气预报</a> · <a href="docs/assets/daily/duet-player.png">双岛与频谱</a> · <a href="docs/assets/daily/duet-three.png">稍后提醒</a> · <a href="docs/assets/clock.gif">水波展开</a></sub>
</p>

## 日常怎么用

在主屏右键点击时钟，或按 <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> 打开面板。**右键点击面板顶部即可收起，副屏同样可用。** 左键点击齿轮打开设置。

**副屏没有时钟？** 把鼠标移到灵动岛所在副屏的顶部中央，停留 260 毫秒即可唤出。移开鼠标自动收起，点击面板空白处可保持展开。[调整副屏手势](docs/guide.zh-CN.md#副屏顶部唤出)

**找不到灵动岛？** RippleBar 首次启动时会标出入口。在设置中按 <kbd>Ctrl</kbd> + <kbd>F</kbd> 搜「定位灵动岛」，查看[显示器布局图](docs/assets/daily/display-map.png)并测试唤出。快捷键被占用时，在 **交互 → 面板与快捷键** 换一个组合。[设置与引导](docs/guide.zh-CN.md#可视化设置)

v1.9.0 默认前三项是「文件」「专注」「消息」。打开「更多」找其他工具，或用滚轮切换。

| 把常用工具放到前面 | 从时钟启动应用 |
| :--- | :--- |
| [![更多菜单列出天气、智能首页等工具](docs/assets/daily/more.png)](docs/assets/daily/more.png) | [![液态玻璃主题下的快捷启动器，显示文件、浏览器等六个应用](docs/assets/daily/liquid-launcher.png)](docs/assets/daily/liquid-launcher.png) |
| 在 **功能 → 导航顺序** 调整位置，数字越小越靠前，设为 0 就能隐藏。[键盘操作](docs/guide.zh-CN.md#桌面工具) | 打开 **更多 → 快捷启动器**，直接使用 GNOME 收藏夹，或选择最多六个应用。拖动图标可单独调整岛内顺序。 |

<sub>点击图片可查看大图。灵动岛由 RippleBar 原生绘制，使用模拟桌面、指针和示例数据。</sub>

### 体验 2.0 新界面

**以下布局和动效仅限 [2.0 开发版](#从源码试用或安装)，稳定版下载仍为 v1.9.0。** 在 **外观 → 主题与外观** 选择「自适应」，墨影和双栖会随任务变化自动切换。喜欢浅色半透明卡片，可以单独选择「晨雾」。

| 墨影 · 专注倒计时 | 晨雾 · 天气与日程 | 双栖 · 计时留在旁边 |
| :--- | :--- | :--- |
| [![墨影首页用圆形表盘突出专注倒计时](docs/assets/daily/ink-dashboard.png)](docs/assets/daily/ink-dashboard.png) | [![晨雾首页用浅色卡片显示天气和日程](docs/assets/daily/mist-dashboard.png)](docs/assets/daily/mist-dashboard.png) | [![双栖在首页旁单独显示专注计时](docs/assets/daily/twin-dashboard.png)](docs/assets/daily/twin-dashboard.png) |
| 点表盘上的按钮暂停或继续专注。 | 先看气温，再确认下场会议。 | 查看下一项日程时，倒计时依然可见。 |

在 **外观 → 动画与特效** 将「动效手感」设为「均衡」（默认）、「柔和」或「迅捷」。关闭「双岛流体过渡」可去掉融合效果，仍能并排查看两项任务。

新版默认前三项是「概览」「音乐」「文件」，已保存的导航顺序会保留。快捷键仍默认打开文件暂存。[查看布局切换与操作说明](docs/guide.zh-CN.md#体验-20-界面)

在 **功能 → 智能首页** 选择「重点」突出一张主卡，也可以试试下面两种布局。

| 等分 · 并排比较四张卡片 | 紧凑 · 一页最多看七项 |
| :--- | :--- |
| [![等分布局用两列大小相同的卡片展示首页组件](docs/assets/daily/dashboard-grid.png)](docs/assets/daily/dashboard-grid.png) | [![紧凑布局将可用组件分成两列，集中显示在同一页](docs/assets/daily/dashboard-compact.png)](docs/assets/daily/dashboard-compact.png) |

把卡片拖到另一张卡片的位置即可排序。右键点击卡片可将它设为主卡，右键点击面板上沿仍可收起。常用布局最多可以保存 5 份。[调整卡片与保存方案](docs/guide.zh-CN.md#自定义概览)

### 专注还剩多久？下一场会议来得及吗？

在 v1.9.0 打开 **更多 → 智能首页** 或运行 `island --dashboard`。图中专注还剩 18 分钟，下载已完成 76%，设计评审 22 分钟后开始。开启「智能排序」后，会议开始前 15 分钟会优先显示日程。

| 看一眼当前进度 | 展开查看下一场会议 |
| :--- | :--- |
| [![时钟下方同时显示专注倒计时、下载进度和气温](docs/assets/daily/dashboard-summary.png)](docs/assets/daily/dashboard-summary.png) | [![智能首页同时显示专注倒计时、传输进度、天气和下一场会议](docs/assets/daily/dashboard.png)](docs/assets/daily/dashboard.png) |
| 将 **外观 → 空闲显示** 设为「智能首页」。双行模式最多显示三项，单行模式在时钟两侧各显示一项。 | 悬停时钟展开首页，点击卡片进入对应工具。点击底部「切换分组」可查看更多卡片。 |

在 **功能 → 智能首页** 选择卡片并调整顺序。把 **交互 → 面板与快捷键 → 默认面板** 设为「智能首页」，以后按 <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> 就能直达。[自定义智能首页](docs/guide.zh-CN.md#智能首页)

### 出门前看天气，顺手确认下一场会议

| 今天要带伞吗？ | 离下一场会议还有多久？ |
| :--- | :--- |
| [![上海天气示例，当前 23°C，明天降水概率为 85%，下方显示体感、湿度和风速](docs/assets/daily/weather.png)](docs/assets/daily/weather.png) | [![日程面板列出设计评审、发送纪要待办和午餐安排，右上角有 15 分钟倒计时](docs/assets/daily/agenda.png)](docs/assets/daily/agenda.png) |
| 在 **功能 → 天气** 输入城市，按回车并开启在线天气。遇到同名城市时，在 **城市候选** 中选择地区。把 **外观 → 空闲显示** 设为「天气」即可悬停查看三天预报。 | 在 **功能 → 桌面集成** 开启「读取本地日历」，填入 `.ics` 文件的绝对路径。打开 **更多 → 日程**，点击会议可打开附带的 HTTPS 链接。 |

打开 **更多 → 天气** 或运行 `island --weather`。天气默认关闭，开启后每 30 分钟通过 [Open-Meteo](https://open-meteo.com/en/docs) 更新。城市留空时使用 GNOME 天气中保存的首个城市。

最多可保存 5 个城市，在面板内直接切换。在 **功能 → 天气** 开启「未来一小时降水提醒」，出门前就能收到可能降雨的提示。[天气设置和隐私](docs/guide.zh-CN.md#天气)

| 散步选个不下雨的时段 | 出发前看看几点日落 |
| :--- | :--- |
| [![逐小时预报展示六小时内的温度曲线和降水概率](docs/assets/daily/weather-hourly.png)](docs/assets/daily/weather-hourly.png) | [![天气详情展示日出、日落时间和美国空气质量指数](docs/assets/daily/weather-details.png)](docs/assets/daily/weather-details.png) |
| 点击「逐小时」，再点「下 6 小时」，分四页查看未来 24 小时的预报。 | 第四页后点击「详情」。可选的美国 AQI 数据来自 [CAMS ENSEMBLE / Open-Meteo](https://open-meteo.com/en/docs/air-quality-api)。 |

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

**仅限[当前源码版](#从源码试用或安装)。** 只想把 PDF 和表格发给同事？点暂存区的文件计数，选择「文档」，按 <kbd>Ctrl</kbd> + <kbd>A</kbd> 跨页选中全部文档。从任一已选项拖到邮件附件区，叠放图标上的数字会显示这次复制的项数。[筛选文件与撤销移除](docs/guide.zh-CN.md#文件分类)

想让灵动岛留在右屏？在 **外观 → 显示位置** 选择显示器。也可以把 **跨屏跟随** 设为跟随鼠标或活动窗口。没有 GNOME 时钟的副屏使用双行布局。

**2.0 开发版** 还可以选择「按需唤出」。把鼠标停在左屏顶部中央即可唤出，回到右侧主屏时悬停时钟即可带回。想把已经打开的文件面板一起带走，在目标屏按 <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd>，本次选择和页码都会保留。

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

### 拖进度找歌词，切换正在控制的播放器

拖动进度条即可预览对应位置的歌词。多个播放器同时开着时，可以选择要控制的那一个。下图使用原创示例文字和模拟播放数据，预览不播放音频。

| 想找刚才听到的那一句 | 音乐和浏览器同时开着？ |
| :--- | :--- |
| [![动态歌词按本地文件中的时间标记高亮当前字词](docs/assets/daily/music-lyrics.png)](docs/assets/daily/music-lyrics.png) | [![音乐来源列表和音量控制](docs/assets/daily/music-sources.png)](docs/assets/daily/music-sources.png) |
| 在 **交互 → 音乐播放** 开启「显示本地 LRC 歌词」。增强 LRC 按字词时间高亮，普通 LRC 根据相邻行时间估算进度。[添加自己的歌词文件](docs/guide.zh-CN.md#本地歌词) | v1.9.0 打开 **更多 → 音乐播放**，2.0 开发版在专辑视图点封面，即可选择要控制的播放器。切换不会自动播放，再点一次已选播放器可恢复自动选择。[音乐快捷键](docs/guide.zh-CN.md#音乐控制) |

在 **交互 → 音乐播放** 开启「实时音乐频谱」，将「频谱样式」设为「粒子」或「液态波浪」，就能看到它们随系统输出的声音变化。

| 粒子 | 液态波浪 |
| :--- | :--- |
| [![粒子随不同频段的强度变化](docs/assets/daily/spectrum-particles.png)](docs/assets/daily/spectrum-particles.png) | [![展开的播放器中叠加多层液态波浪](docs/assets/daily/spectrum-liquid.png)](docs/assets/daily/spectrum-liquid.png) |

### 写作时专注，整理资料时回看剪贴板

| 专注计时 | 剪贴板 |
| :--- | :--- |
| [![专注倒计时和今日统计](docs/assets/daily/focus.png)](docs/assets/daily/focus.png) | [![内存剪贴板及收藏按钮](docs/assets/daily/clipboard.png)](docs/assets/daily/clipboard.png) |
| 可暂停、加时或开始休息。单行模式下，空闲时在系统时钟旁显示倒计时。 | 在设置中主动开启。点击一条记录复制回系统，再到目标窗口粘贴。 |

### 查看 AI 用量和额度重置时间

| 四项服务，一眼看完 | 分开查看五小时和每周额度 |
| :--- | :--- |
| [![AI 用量概览，展示 Claude 上下文、Codex 额度、Gemini 每日轮次和 DeepSeek 余额](docs/assets/daily/ai-auto.png)](docs/assets/daily/ai-auto.png) | [![Codex 详情分别显示五小时和每周额度、重置倒计时以及近七天趋势](docs/assets/daily/ai-windows.png)](docs/assets/daily/ai-windows.png) |
| 在 **设置 → AI** 为需要的服务开启自动获取，打开 **更多 → AI 用量** 查看。已有的手动数据和导入记录会保留。 | 点开服务卡片。来源提供两种额度时，可以分别查看重置时间。点趋势图切换近 7 天和 30 天记录。 |

各服务显示的指标不同，包括 Claude Code 上下文占用、Codex 额度、Gemini CLI 每日对话轮次和 [DeepSeek API 余额](docs/assets/daily/ai-balance.png)。在 **设置 → AI → 同步状态 → 刷新全部** 可手动更新已接入的 Codex 和 DeepSeek，也可以为 DeepSeek 设置低余额提醒。[接入用量来源](docs/guide.zh-CN.md#ai-用量)

### 忙完再回消息

会议还剩十分钟？在[通知底部](docs/assets/daily/notice-later.png)点 **10 分钟后**。即使没开启通知回看，也能让消息稍后再提醒。

打开「消息」或运行 `island --inbox`，在消息中心按应用回看通知，或为单条提醒改期。

| 按应用找回错过的消息 | 会议延长了怎么办？ |
| :--- | :--- |
| [![消息中心按应用展示最新通知和回看条数](docs/assets/daily/inbox.png)](docs/assets/daily/inbox.png) | [![稍后提醒按到期时间排列，显示每条提醒的剩余时间](docs/assets/daily/inbox-later.png)](docs/assets/daily/inbox-later.png) |
| 在 **提醒 → 消息通知** 开启「通知回看」。在「按应用」里点开一个应用，逐条查看通知。×3 表示有三条回看记录。 | 打开「稍后提醒」，点选要调整的那一条。选择「5 分钟后」就从现在起再等五分钟，已经回复的可以直接取消。 |

回看记录仅保存在内存中，锁屏时清空。清空回看会保留稍后提醒。[了解消息去重与隐私保护](docs/guide.zh-CN.md#消息中心)

### 共享屏幕时隐藏消息详情

| 平时 · 显示通知详情 | 共享屏幕 · 隐藏通知详情 |
| :--- | :--- |
| [![普通通知显示林夏发来的消息“今晚一起去看日落吗？”](docs/assets/daily/notification.png)](docs/assets/daily/notification.png) | [![隐藏详情后，灵动岛只显示 Telegram 和“收到一条新通知”](docs/assets/daily/private.png)](docs/assets/daily/private.png) |

**提醒 → 消息通知 → 共享屏幕时隐藏详情** 默认开启。GNOME 报告屏幕共享后，岛上只显示应用名和通用提示。原生横幅和通知中心仍按系统设置显示。

### 微信和钉钉只有托盘图标在闪？

| 微信未读提醒 | 钉钉未读提醒 |
| :--- | :--- |
| [![微信图标旁显示“有未读提醒，点击打开微信”](docs/assets/daily/wechat.png)](docs/assets/daily/wechat.png) | [![钉钉图标旁显示“有未读提醒，点击打开钉钉”](docs/assets/daily/dingtalk.png)](docs/assets/daily/dingtalk.png) |

开启 **提醒 → 消息通知 → 微信和钉钉托盘提醒**。图标持续闪烁或未读角标数字增加时，左键点击提示打开应用，右键收起。开启「未读呼吸灯」后，时钟旁的绿灯代表微信，蓝灯代表钉钉。仅凭托盘信号无法区分群聊和私聊，也无法显示正文。[了解托盘提醒的限制](docs/guide.zh-CN.md#微信和钉钉的群消息与私聊提醒)

### 开会和通勤

| 入会前选好声音输出 | 下载结束了没？ |
| :--- | :--- |
| [![音频设备列表显示当前耳机、内置扬声器和蓝牙耳机电量](docs/assets/daily/devices.png)](docs/assets/daily/devices.png) | [![传输面板中两项任务正在进行，一项已完成](docs/assets/daily/transfers.png)](docs/assets/daily/transfers.png) |
| 打开 **更多 → 音频设备**，点击扬声器或耳机切换输出。在 **功能 → 桌面集成** 开启蓝牙提醒后，支持的设备还会显示电量。 | 在 **功能 → 桌面集成** 开启下载和传输进度。打开 **更多 → 传输** 查看支持的下载和蓝牙任务，点「下载目录」找文件。 |

| 入会前调低音量 | 换到更亮的会议室 |
| :--- | :--- |
| [![音量提示显示蓝色进度条，音量为 42%](docs/assets/daily/volume.png)](docs/assets/daily/volume.png) | [![屏幕亮度提示显示黄色进度条，亮度为 68%](docs/assets/daily/brightness.png)](docs/assets/daily/brightness.png) |
| 按音量键查看百分比，连续按键会更新同一条提示。 | 按键盘亮度键查看亮度。绕过 GNOME 的显示器实体按键不会触发提示。 |

| 确认声音从耳机播放 | 带笔记本回到工位 |
| :--- | :--- |
| [![默认音频输出切换到 Studio Headphones 耳机](docs/assets/daily/headphones.png)](docs/assets/daily/headphones.png) | [![电池图标旁显示正在充电，当前电量为 82%](docs/assets/daily/charging.png)](docs/assets/daily/charging.png) |
| 把默认音频输出切换到耳机，在岛上核对设备名称。 | 接上电源开始充电时查看电量。拔掉电源或电量充满时也会短暂提示。 |

## 快速开始

**Ubuntu 24.04（amd64）推荐使用 DEB 安装，无需 Rust。** 将 [v1.9.0 安装包](https://github.com/jience/ripplebar/releases/download/v1.9.0/island-notch_1.9.0_amd64.deb) 和 [SHA256SUMS](https://github.com/jience/ripplebar/releases/download/v1.9.0/SHA256SUMS) 下载到同一个目录，在该目录执行以下命令。已通过源码脚本安装的用户请[从源码升级](docs/guide.zh-CN.md#从旧版本升级)。

```bash
sha256sum --check SHA256SUMS && sudo apt install ./island-notch_1.9.0_amd64.deb
```

安装后注销并重新登录 Wayland 会话，然后[启用灵动岛](#启用灵动岛)。[查看 1.9 版更新](docs/guide.zh-CN.md#19-更新)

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

默认主题是 **自适应**。在 **交互 → 音乐播放** 开启实时频谱，可选渐变柱状、波浪、环形等样式。在 **外观 → 界面语言** 选择简体中文、繁體中文、English、日本語或 한국어。

在 **外观** 里可以[实时预览场景](docs/assets/daily/appearance.png)、从专辑封面取色、切换明暗主题和保存自定义方案。各显示器可以分别设置展开、收起和通知尺寸。

| 液态玻璃与渐变频谱 | 自适应双岛与波浪频谱 |
| :--- | :--- |
| [![液态玻璃播放器中的渐变柱状频谱和固定按钮](docs/assets/daily/spectrum-bars.png)](docs/assets/daily/spectrum-bars.png) | [![自适应播放器保留波浪频谱，右侧独立显示专注倒计时](docs/assets/daily/duet-player.png)](docs/assets/daily/duet-player.png) |
| 在 **外观 → 主题与外观** 选择液态玻璃，调整质感和模糊半径。点图钉让播放器保持展开。 | 播放音乐时开始专注计时，计时卡会在播放器旁展开，实时频谱继续显示。点击计时卡进入专注页。 |

| 想让封面更醒目 | 喜欢复古的按键 |
| :--- | :--- |
| [![液态玻璃播放界面和专辑封面](docs/assets/daily/liquid-player.png)](docs/assets/daily/liquid-player.png) | [![黑胶播放器、橙色数码管和实体风格按键](docs/assets/daily/vinyl-player.png)](docs/assets/daily/vinyl-player.png) |
| 关闭频谱后，播放器会把空间留给封面和曲目信息。 | 选择 **黑胶** 主题，播放时唱片随进度转动。专注页的旋钮支持滚轮加减时间。 |

想始终只显示一个面板，可在「外观」关闭 **双岛并行**。示例使用原创日落插画，实际播放时封面来自播放器。

在设置的 **外观 → 时钟与灵动岛** 中，选择[**单行融合**](docs/assets/clock.gif)可以让封面和音波分列时间两侧。想一直看到歌名，可以选择[**双行融合**](docs/assets/stacked.gif)，让歌名留在时钟下方。

**点击预览动效** &nbsp; [水波涟漪](docs/assets/clock.gif) · [极光流动](docs/assets/aurora.gif) · [星尘迸发](docs/assets/sparks.gif) · [弹性果冻](docs/assets/jelly.gif)

喜欢安静的桌面，可以选择“仅展开”或关闭动画。RippleBar 也会遵循系统动画设置。

## 兼容性与隐私

- v1.9.0 面向 **GNOME Shell 46 和 Wayland**，GNOME 47、48 为实验性支持。暂不支持 X11。
- 文件暂存最多保留 **40 项本地引用**，只有主动固定的路径会保留到下次启动。剪贴板、通知回看、自动收集截图和日历读取默认关闭。
- 在线封面可关闭，歌词只读取你提供的本地文件。时钟旁的音波是装饰动画。可选的实时频谱在播放器展开时分析系统音频输出，不使用麦克风，也不保存音频。
- 在线天气会向 Open-Meteo 发送手动搜索的城市名，仅用当前城市的近似坐标查询预报。开启美国 AQI 后会向 Open-Meteo 空气质量服务另发一份相同的坐标。RippleBar 不请求设备定位。
- 为兼容已有安装，程序命令仍是 `island`，扩展标识仍是 `island@local`。

[配置示例](config.ini) · [升级](docs/guide.zh-CN.md#从旧版本升级) · [卸载](docs/guide.zh-CN.md#卸载) · [构建与测试](docs/guide.zh-CN.md#构建与检查)

---

**如果你想把 RippleBar 留在每天都用的桌面上，欢迎点一颗 Star ★。**

[反馈问题](https://github.com/jience/ripplebar/issues/new?template=bug_report.yml) · [功能建议](https://github.com/jience/ripplebar/issues/new?template=feature_request.yml) · [参与贡献](CONTRIBUTING.md) · [路线图](ROADMAP.md) · [更新日志](CHANGELOG.md) · [安全反馈](SECURITY.md)
