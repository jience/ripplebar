# RippleBar 使用指南

[返回首页](../README.zh-CN.md) · [English guide](guide.md)

RippleBar 面向 Ubuntu 24.04、GNOME Shell 46 和 Wayland。Rust 程序通过 GTK4、Cairo 和 Pango 绘制界面，GNOME 扩展负责启动程序、定位和时钟交互。以下命令默认在项目根目录执行。为了兼容已有安装，程序名仍为 `island`，扩展标识为 `island@local`。

## 安装

两种方式任选一种，避免同时存在两份同名扩展。

**当前用户安装**需要 Rust 1.85 或更新版本、Cargo 和 Ubuntu 24.04 桌面运行库。在项目根目录执行

```bash
./scripts/install.sh
```

**系统安装**适用于已有 amd64 安装包的用户。源码不附带安装包，可按下文的构建步骤生成。若文件保存在其他位置，请替换下面的路径。

```bash
sudo apt install ./dist/island-notch_1.1.0_amd64.deb
```

首次安装后，GNOME 如果尚未识别新扩展，请注销并重新登录 Wayland 会话。启用后扩展会随登录启动，无需另加启动项。

```bash
gnome-extensions enable island@local
gnome-extensions info island@local
```

空闲时灵动岛完全隐藏。正常模式由扩展启动，单独启动主程序不会获得顶部定位权限，等待桥接超时后会退出。

## 从旧版本升级

如果旧版通过 `scripts/install.sh` 安装，请在 v1.1.0 项目根目录执行 `bash scripts/update.sh`。脚本会先备份旧版，再更新用户级主程序和扩展，保留个人配置。升级后请保存工作，注销并重新登录一次。通过 apt 安装的用户请使用新版 DEB 包升级。

## 时钟融合和悬停动效

运行 `gnome-extensions prefs island@local`，在“外观 → 时钟与灵动岛”切换布局和动效，修改后自动生效。

**自适应** 是新安装的默认主题。升级会保留原有主题选择。想体验新界面，可将「主题」改为「自适应」或「黑胶」。

- 收起时，时钟附近的细线显示已知的播放进度。悬停后，播放器铺满当前封面，左侧暗部保留歌名、歌词和控制按钮。没有封面时使用渐变背景。
- 开启 **双岛并行** 后，音乐与专注同时运行会显示两个小岛。点计时卡进入专注页，点侧卡的封面回到播放器。侧卡底部仍能切歌和暂停。打开其他工具时，侧卡优先保留专注计时，其次是播放器。
- 消息到达时，点通知本身执行通知操作。点旁边的音乐卡或计时卡可以暂停或继续对应任务。关闭并行后恢复单岛。开启共享隐私保护并检测到共享时，隐藏侧卡。
- **黑胶** 使用唱片和数码显示。滚轮在专注旋钮上每格增减一分钟，点击旋钮加五分钟。需要看到收起的小唱片时选择双行布局。关闭动画或启用轻量动画可以停止转盘。

- **A · 单行融合**为默认布局。播放时，原生时钟左侧显示封面，右侧显示音波。点击封面可请求支持此操作的播放器显示窗口，点击音波切换播放。未读小提示、暂存数量和可选系统摘要也会使用时钟两侧的空间。
- **B · 双行融合**在时钟下方保留歌名和封面。两款布局都跟随原生时钟的中心位置。若选中的副屏没有 GNOME 时钟，自动沿用 B，在副屏顶部通过音乐岛本身展开。
- 鼠标停留在时钟上约 150 毫秒会唤出播放器。空闲时显示系统监控，有未读小提示时可点击打开聊天应用。指针向下进入面板后可继续操作，移开后自动收起。点击时间仍打开日历，右键打开工具，中键可播放或暂停。
- **水波涟漪**从指针落点扩散，**极光流动**显示青紫色带，**星尘迸发**使用暖色粒子，**弹性果冻**让宽度和高度错开回弹。“仅展开”保留普通过渡。可独立关闭时钟悬停，也可关闭动画。系统禁用动画时不播放动效。

在项目目录运行 `./scripts/preview-effects.sh` 可生成 `dist/effects/compare.gif` 及五个单独的预览文件，编码需要 ImageMagick。动图中的顶栏和指针是模拟场景，灵动岛使用程序的状态机和 Cairo 绘制代码。

## 文件暂存与系统监控

按 **Super + Shift + I** 打开或收起工具面板。也可以右键点击时钟或音乐岛。点击文字标签或滚动切换工具。齿轮继续打开同一个 GNOME 扩展设置窗口。

```bash
target/release/island --files
target/release/island --monitor
target/release/island --ai
target/release/island --settings
target/release/island --close
```

系统安装后可把 `target/release/island` 换成 `island`。

### 文件暂存

1. 从文件管理器选中一个或多个本地文件或文件夹，拖到已打开的面板或可见的音乐岛。
2. 点卡片多选，从任意已选卡片拖出整组。未选卡片只拖出一项。应用只请求复制，接收方必须支持文件拖放。
3. 悬停在卡片上，点右上角出现的 × 移除单项。清空会保留固定项，撤销可恢复最近移除的一批引用。原文件不会被移动或删除。

每页 4 项，上限 40 项。普通引用在退出时清空。主动固定的文件路径会写入本机，改名或移动后需重新拖入。图片预览限受支持的 4 MiB 以内文件，常见文本文件可预览前六行，其他格式显示文件路径和扩展名。不接受远程 URL。

### 系统监控

面板每秒采样一次，显示 CPU 总使用率及最近 40 个采样点、内存占用、网络上下行速率。CPU 和网速需要两次连续采样，数据缺失时显示“—”。网速汇总系统接口计数，排除回环和常见容器网桥。VPN 等虚拟接口可能导致重复统计。

默认关闭面板后停止采样。选择 **外观 → 空闲显示 → 系统监控** 可在无其他活动时看到摘要。

## 桌面工具

在 **设置 → 功能 → 导航顺序** 中用数字排序，0 表示隐藏。最多四项时全部直达，超过四项时前三项常驻，其他工具收进「更多」。选择后，「更多」会显示当前工具名称，点旁边的箭头可再次展开。全部隐藏时保留文件入口。

用快捷键打开面板后，按 **M** 展开菜单，方向键选择，Enter 打开，Esc 返回原面板。**外观** 可更改主题及动画，**交互** 可更改快捷键和默认面板。下列命令也可使用源码目录中的 `target/release/island`。

| 面板 | 日常操作 |
| --- | --- |
| `island --focus` | 默认专注 25 分钟、休息 5 分钟，支持暂停、加时、结束及手动开始下一段。专注时长按本地日期累计。可选联动免打扰和结束提示音。 |
| `island --clipboard` | 在「功能」中开启。最多 20 条文本或 PNG，单条上限 8192 个字符或 2 MiB。点击复制回系统，星标保留到锁屏、清空或退出。未加星默认保留 15 分钟。 |
| `island --inbox` | 在「提醒」开启通知回看。最多 30 条，默认保留 30 分钟。同一标题一分钟内聚合，10 秒内相同预览去重。×N 是收到的提示次数，不能代表真实未读条数。 |
| `island --music` | 点击播放器选择或取消指定。星标在本地收藏歌名与艺人。点击音波打开此页。滚轮在播放器上调音量，在工具面板上切换工具。音量、循环和随机播放依赖 MPRIS。启用本地歌词后读取 `~/.config/island/lyrics/歌名.lrc`，仅使用你提供的文件。 |
| `island --agenda` | 可直接设 15 分钟提醒。开启本地日历后填入 .ics 绝对路径并确认，读取今天的单次事件及待办。点击事件打开 HTTPS 会议链接或系统日历，勾选待办只在本次运行生效。暂不展开重复规则。 |
| `island --devices` | 点击系统音频输出行切换设备。可开启蓝牙连接状态和低电量提醒，设备提供电量时显示百分比，× 可断开连接。 |
| `island --transfers` | 开启传输显示后读取应用主动报告的启动器进度、下载目录中的 .part 和 .crdownload 文件变化，以及 BlueZ OBEX 传输事件。未知总量时只显示已知大小和速率。文件管理器和浏览器的可见性取决于其信号，打开目录按钮指向默认下载目录。 |

**键盘** 使用快捷键打开面板后，Tab 或左右方向键切换工具，上下选择，Enter 操作，PageUp / PageDown 翻页，Esc 收起。文件页支持空格预览、Delete 移除引用、Ctrl+C 复制已选路径、Ctrl+Z 撤销。剪贴板用 Ctrl+F 搜索，S 收藏。音乐页空格播放或暂停，N / P 切歌，+ / − 调音量。

**隐私** 剪贴板、通知回看、日历、截图暂存、蓝牙和传输监控默认关闭。截图暂存会收集指定目录内新建的相应图片，请指定专用目录。剪贴板和通知历史只驻留内存，锁屏时清除。桌面报告新的屏幕共享会话后，默认清除这些记录并隐藏岛上的通知详情。共享前仍应检查 GNOME 原生通知。敏感类型和常见密码管理器过滤无法覆盖全部应用，可设置排除列表或关闭记录。固定路径、收藏、计时统计和主动启用的面板记忆保存在 `~/.local/state/island/`，可用 XDG_STATE_HOME 指定其他位置。卸载保留用户数据。

## 音乐和通知

新版 `--demo` 通过 GApplication 将请求发送到扩展管理的窗口，使用 GNOME 主显示器的顶栏坐标。演示期间媒体控制只影响示例，右键切换示例通知。真实播放器仍会更新，系统通知仍可接替演示。运行 `target/release/island --end-demo` 恢复实时内容。

- 用支持 MPRIS 的播放器播放歌曲。鼠标停留约 150 毫秒展开，移开 400 毫秒收起。暂停后保留 5 秒。
- 在音乐岛上按鼠标中键即可播放或暂停，无需等它展开。通知、系统提示和正在拖动的进度条都不会响应这个手势。
- 可以点击上一首、播放或暂停、下一首，拖动进度条调整位置。灰色按钮表示播放器未提供对应能力。进度跳转需要时长、有效曲目标识和可定位权限。
- 同时播放时优先显示最近开始播放的播放器。音波是随播放状态变化的装饰动画，不采集声音。
- GNOME 展示普通横幅时灵动岛接替播放界面，点击触发原通知的默认动作。钉钉和微信的常驻消息、带操作按钮的消息也可以在岛上预览。点击带按钮的预览会展开原生横幅，由你选择操作。
- 紧急、强制展开以及其他应用的常驻和带按钮通知由 GNOME 显示。灵动岛遵循系统免打扰设置，不能接收应用自行绘制的弹窗或只有应用内未读标记的消息。
- 可用 `/usr/bin/python3 scripts/doctor.py --notifications` 检测系统通知、扩展状态和绘制回执。脚本仅查看消息头，测试期间请避免其他通知干扰。
- 可用 `notify-send 'RippleBar' '测试通知'` 验证普通横幅，用 `notify-send -u critical 'RippleBar' '紧急通知测试'` 验证系统横幅。
- 全屏、锁屏、概览期间隐藏。请在桌面上确认窗口未挡住透明区下方的按钮，输入焦点能回到原应用。多显示器或分数缩放时需检查主屏切换和顶栏对齐。

## 微信和钉钉的群消息与私聊提醒

微信或钉钉没有发送系统通知时，RippleBar 会分别检查两款应用的托盘状态、图标连续变化和桌面未读角标。群消息与私聊共用这条提醒路径。仅有托盘信号时，RippleBar 只显示对应应用有未读提醒，无法判断群名、发件人或消息条数。它不会读取聊天记录。左键打开对应应用，右键提前收起。

单次普通图标变化不会触发。连续闪烁合并成一次，等待约 750 毫秒给原生横幅优先权。两款应用同时触发时，第一条显示约 4 秒后轮到另一条。其他普通通知出现时，新提醒可短暂等待，超过 15 秒会丢弃。单独的提醒通常显示 10 秒，若托盘仍在闪烁，空闲时保留小提示，停止闪烁约 2.2 秒后隐藏。小提示让位于音乐、其他通知和系统提示。系统免打扰、关闭对应应用横幅、锁屏或全屏时不显示。若红点只画在聊天窗口内部而没有桌面信号，RippleBar 无法感知。

接收消息前后各运行一次 `target/release/island --chat-status` 可对比两款应用的信号计数，原命令 `--wechat-status` 也可用。计数仅保存在内存中。还可运行 `/usr/bin/python3 scripts/check-wechat.py` 独立检测两款应用的托盘事件。

## 系统提示

- 用键盘调整音量、静音或屏幕亮度时，主屏顶部显示图标、数值和进度条。连续调节会刷新同一条提示，最后一次操作后约 1.5 秒恢复。音量超过 100% 时显示增强数值。
- 仅接替 GNOME 发出的全局和主屏提示。副屏专属提示、麦克风、键盘背光和其他类型仍交给系统。通过显示器实体按键直接调亮度时，GNOME 可能收不到事件。
- 收到通知或出现全屏应用时优先遵循系统行为。灵动岛忙于处理手势，或者 250 毫秒内未回执时，音量和亮度提示回到 GNOME。
- 切换至耳机或从耳机切回其他默认输出设备时显示设备名。仅配对蓝牙耳机而未切换音频输出不会触发。电脑有主电池时，开始充电、切换到电池供电和充满电会触发提示。设备提示约 2.4 秒后收起。

## 可视化设置

点击工具面板的“设置”，或执行 `gnome-extensions prefs island@local`。更改自动保存并实时生效。

- **外观 → 界面语言** 默认跟随系统，支持简体中文、繁体中文、英语、日语、韩语，未支持的语言回退到英语。只切换 RippleBar 的文案，保留 GNOME 时钟格式、通知原文、文件名和曲名。
- **AI** 可选择服务、概览布局、空闲摘要、提醒阈值和手动用量。恢复默认设置会重置手动值，保留外部用量记录。
- **外观**可指定一块显示器或跟随系统主屏，调整整体尺寸、不透明度、底部圆角、光晕和动画。所选显示器断开时回退到主屏，重新接入后恢复。
- **交互**可调整悬停与收起延迟、中键控制、在线封面和全局快捷键。底部提供恢复默认设置按钮。
- **提醒**可控制灵动岛横幅、消息详情、微信和钉钉托盘提醒、音量与亮度、音频输出和充电提示。隐藏详情只影响灵动岛的显示，系统通知中心和原生横幅继续遵循 GNOME 设置。

首次更改时自动生成 `~/.config/island/config.ini`，也支持手动编辑。完整示例见 [config.ini](../config.ini)，系统安装时样例位于 `/usr/share/doc/island-notch/config.ini`。旧版配置的未知项会保留。

```ini
[Island]
glow=0.60
online=true
levels=true
devices=true
```

光晕范围为 0 到 1。封面来自播放器提供的本地文件或 HTTPS 链接，限 4 MiB。在线封面通过系统 curl 加载，设置 `online=false` 可关闭。无封面时使用音符。通知文字通过会话总线定向发给已核对进程身份的窗口，不写入历史文件。

设置 `levels=false` 可恢复原生音量和亮度提示。设置 `devices=false` 可关闭耳机和电池提示。两项默认开启，旧配置无需修改。

## AI 用量

打开 GNOME 扩展的 **设置 → AI**，为需要的服务开启 **自动获取**。它会关闭该服务的手动填写并保留原值。打开 **更多 → AI 用量** 或运行 `island --ai`，点服务查看数据来源、更新时间和历史。自动获取需要 Python 3，默认关闭。

| 服务 | 启用后如何更新 | 面板显示 |
| --- | --- | --- |
| ChatGPT | 登录 [Codex CLI](https://developers.openai.com/codex/app-server/)。启用时查一次，之后每 5 分钟刷新。支持 nvm 安装。 | Codex 当前额度，主窗口不可用时尝试周额度。无法统计 ChatGPT 网页对话。 |
| Claude | 重启 [Claude Code](https://code.claude.com/docs/en/statusline) 并发送消息。 | 优先显示五小时额度，其次是周额度或网关支出额度。没有额度字段时单独标明上下文占用。 |
| Gemini | 重启 [Gemini CLI](https://geminicli.com/docs/hooks/reference/)。每次 AfterAgent 触发记一轮。 | 本机轮次占每日目标的比例。默认每天 50 轮，可调整。这是自设目标。 |
| DeepSeek | 在 **保存或更新 API 密钥** 中输入密钥，点击应用后启用。也可使用 GNOME 会话中的 `DEEPSEEK_API_KEY`，环境变量优先。每 5 分钟刷新。 | [可用余额](https://api-docs.deepseek.com/api/get-user-balance/)，单位为人民币或美元。余额取当天最后一次读数，无百分比提醒。 |

Claude 和 Gemini 的开关会修改各自用户目录下的 `settings.json`，保留已有命令式状态行和其他钩子。仅支持标准 JSON。关闭开关会移除本工具安装的接入，建议卸载前先关闭。已自行配置 `island-usage` 的用户可继续使用下方本地记录模式，避免重复统计。

DeepSeek 密钥经 `secret-tool` 保存到系统密钥环。如缺少该命令，安装 `libsecret-tools`。关闭自动获取时保留密钥，执行 `secret-tool clear application ripplebar provider deepseek` 可删除。锁屏或按隐私设置暂停共享期间会暂停 Codex 和 DeepSeek 轮询。查询失败时可点相应刷新按钮重试，超过一小时的在线读数不再显示。CLI 钩子仅在对应服务开启时记录，和网络轮询独立运行。

在 **外观 → 空闲显示** 中选择 AI 或轮播。点趋势图切换 7 天和 30 天，较早的记录无法追溯补齐。可为每个服务调整顺序及阈值，独立阈值为 0 时使用全局阈值（默认 80%）。开启用量提醒后，来源记录过期时也会提醒。缺失数据不会当作零。工具不会自动登录任何服务。

关闭 **自动获取** 后，可选择 **手动填写** 或使用本地记录。手动值持续有效，关闭手动填写后会读本地记录。选择 **刷新 Codex 额度** 可以单次查询。

### 接入本地记录

以下操作按需选择，辅助工具需要 Python 3。DEB 安装后可直接使用 `island-usage`。源码安装后可在项目根目录运行 `scripts/island-usage`，或在终端中先设置搜索路径。

```bash
export PATH="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/island@local:$PATH"
```

| 服务 | 数据来源与接入方式 |
| --- | --- |
| Claude | 在已有的 [Claude Code 状态行脚本](https://code.claude.com/docs/en/statusline) 内，将同一份标准输入 JSON 传给 `island-usage claude`，继续保留原状态行输出。默认读五小时窗口，可加 `--weekly`。缺少对应的 `rate_limits` 时保留上次记录。 |
| ChatGPT | 使用已登录的 [Codex CLI](https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md)，运行 `island-usage codex` 刷新一次。加 `--watch` 每五分钟查询一次，Ctrl+C 停止。加 `--weekly` 读取可用的周窗口。只代表 Codex 额度，不能推断 ChatGPT 网页对话用量。 |
| Gemini | 在 [Gemini CLI](https://geminicli.com/docs/hooks/reference/) 的 AfterAgent 钩子中调用 `island-usage gemini --limit 50`。每次触发记一轮，50 是自设每日目标。钩子环境中请写可执行文件绝对路径。 |
| DeepSeek | 将每次最终 [API 响应](https://api-docs.deepseek.com/quick_start/token_usage/) 的 JSON 传给 `island-usage tokens deepseek --limit 100000` 统计每日 Token，或用下面的命令累计实际支出。 |

```bash
# 仅在实际支出 0.25 元时执行一次，月预算为 30 元
island-usage add deepseek 0.25 --unit cny --limit 30
```

通用命令支持 `claude`、`chatgpt`、`gemini`、`deepseek`。每个服务仅保留一种统计方式，切换计量单位会替换该服务的记录。额度记录取每日峰值，增量记录按日累加，重复导入会重复计数。请求和 Token 每日重置，人民币或美元预算每月重置，均按 UTC 结算。额度按来源提供的时间过期。

面板打开或启用摘要、提醒时，每 5 秒读取本地汇总。自动记录和导入记录分别保存在 `${XDG_STATE_HOME:-$HOME/.local/state}/island/` 下的 `Claude.auto` 和 `Claude.usage` 等文件中。汇总只保存数值、时间和计量单位，不保存对话或密钥。

## 构建与检查

项目直接绑定 Ubuntu 24.04 的 GTK4、GLib/GIO、Cairo、GdkPixbuf 和 Pango 运行库。通过系统动态库的版本名链接，Cargo 不需要下载依赖。接口定义集中在 `src/native.rs`。在 Ubuntu 24.04 的 GNOME 桌面上执行

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
G_DEBUG=fatal-warnings cargo test --locked --offline
gjs -m tests/banners.js
gjs -m tests/system.js
gjs -m tests/config.js
node --experimental-vm-modules tests/clock.mjs
./scripts/package.sh
```

打包脚本用 dpkg-deb 生成本机架构的安装包，并输出静态渲染图到 `dist/previews/`。测试使用实际 GLib 数据类型、计时器和 Cairo 绘制路径。测试模拟了 Shell 消息托盘、音频输出和电源事件，仍需在 GNOME 会话确认完整交互。

**预览方式**。前两条命令控制已启用的灵动岛。未安装扩展时可用第三条命令打开独立演示窗口，该窗口由桌面自由放置。第四条命令可在无显示器环境生成透明 PNG。

```bash
target/release/island --demo
target/release/island --end-demo
target/release/island --standalone-demo
target/release/island --render dist/previews --glow 0.6
```

**排查**可使用 `gnome-extensions info island@local` 检查状态，使用 `journalctl --user -b -g 'Island|island@local'` 查看错误。扩展只支持 GNOME 46。若程序退出，扩展会恢复原生横幅，重新启用扩展可重启程序。

## 卸载

用户级安装执行 `./scripts/uninstall.sh`。脚本只移除带本项目安装标记的文件，保留配置。

系统安装执行

```bash
gnome-extensions disable island@local
sudo apt remove island-notch
```
