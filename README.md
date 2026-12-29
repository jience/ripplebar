<h1 align="center">
  <img src="docs/assets/ripplebar.svg" width="56" height="56" alt=""><br>
  RippleBar
</h1>

<p align="center">
  <a href="https://github.com/jience/ripplebar/stargazers"><img src="https://img.shields.io/github/stars/jience/ripplebar?style=flat-square&amp;color=ffb454&amp;logo=github" alt="GitHub stars"></a>
  <a href="https://github.com/jience/ripplebar/forks"><img src="https://img.shields.io/github/forks/jience/ripplebar?style=flat-square&amp;color=58a6ff" alt="GitHub forks"></a>
  <a href="https://github.com/jience/ripplebar/releases/latest"><img src="https://img.shields.io/github/v/release/jience/ripplebar?style=flat-square&amp;color=42d392" alt="Latest stable release"></a>
  <img src="https://img.shields.io/badge/Ubuntu-24.04-E95420?style=flat-square&amp;logo=ubuntu&amp;logoColor=white" alt="Ubuntu 24.04">
  <img src="https://img.shields.io/badge/Rust-1.85%2B-CE422B?style=flat-square&amp;logo=rust" alt="Rust 1.85 or later">
</p>

<p align="center">
  <strong>Hover for music. Click for your calendar.</strong><br>
  A Dynamic Island for the GNOME clock. Control music, carry files between windows and check system activity.<br>
  <sub>Ubuntu 24.04 LTS · GNOME Shell 46 · Wayland · Rust + GTK 4</sub>
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a> &nbsp; / &nbsp;
  <a href="#quick-start">Quick start</a> · <a href="docs/guide.md">User guide</a>
</p>

<p align="center">
  <a href="https://github.com/jience/ripplebar/releases"><img src="https://img.shields.io/badge/Download-Ubuntu%20DEB-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white" alt="Download the Ubuntu DEB from GitHub Releases"></a>
</p>

<p align="center">
  <img src="docs/assets/clock.gif" width="768" alt="A pointer hovers over the GNOME clock. Blue ripples reveal album art, a seek bar and playback controls. Moving away folds them back into the top bar."><br>
  <sub>RippleBar’s renderer with a simulated desktop and pointer. Choose English, 简体中文, 繁體中文, 日本語 or 한국어 in Settings → Appearance → Language.</sub>
</p>

## What you can do

**New in 1.4** · Pin the player, follow the active display, snooze a message or launch one of six favorite apps from the clock. [Explore all eight features](docs/guide.md#new-in-14)

| Liquid Glass with live spectrum | Quick launcher |
| --- | --- |
| [![Player with gradient spectrum bars](docs/assets/daily/spectrum-bars.png)](docs/assets/daily/spectrum-bars.png) | [![Six favorite apps in the island](docs/assets/daily/liquid-launcher.png)](docs/assets/daily/liquid-launcher.png) |

> Press **Super + Shift + I** to open the panel. Files, Focus and Inbox appear by default. Find the other tools under **More**, or use the wheel or Tab to cycle through all enabled tools. [Customize navigation](docs/guide.md#desktop-tools) · [Preview the menu](docs/assets/daily/more.png)

<sub>Click a preview to see it full size. RippleBar renders the island on a simulated desktop with sample messages and system data.</sub>

### Copy a PDF across screens, even if the target folder is closed

Press <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> to open the shelf and drop `Trip.pdf` onto it. Let go of the mouse, open the destination folder on your other monitor, then drag the PDF from the shelf into the folder. This also works across workspaces on a single display.

<p align="center">
  <img src="docs/assets/shelf-demo.gif" width="768" alt="Trip.pdf lands on the shelf on the left display, then a copy appears on the right display while the original stays in place."><br>
  <sub>The original stays on the left. A copy lands on the right. The receiving app must accept file drops.</sub>
</p>

| Open the shelf | Attach files to an email |
| :--- | :--- |
| [![An empty shelf with an arrow marking where to drop files and folders](docs/assets/daily/files.png)](docs/assets/daily/files.png) | [![The shelf holds a trip itinerary, a beach photo, a spreadsheet and a ZIP archive](docs/assets/daily/files-full.png)](docs/assets/daily/files-full.png) |
| Drop in files or folders from different locations. Close the shelf while you write. Your items stay on the shelf. | Select several cards and drag them into your draft together. Hover over a card and click **×** to remove it. The original file stays in place. |

Want the island on the right display? Choose its connector under **外观 → 显示器** (Appearance → Display). RippleBar falls back to the primary screen when you unplug it and returns when you reconnect it. A display without the GNOME clock uses the stacked layout.

### Keep listening without switching windows

| Inline · Music beside the clock | Stacked · Song title below the clock |
| :--- | :--- |
| [![Album art, a mint waveform and a thin progress line around the clock](docs/assets/daily/inline.png)](docs/assets/daily/inline.png) | [![A compact island below the clock shows album art, the track title and a waveform](docs/assets/daily/stacked.png)](docs/assets/daily/stacked.png) |
| Click the cover to bring a supported player forward. Click the waveform to pause or resume. | See the track title while music plays. When a call comes in, middle-click the clock to pause. |

Left-click the time to open the GNOME calendar. If the player pops up too soon, increase the hover delay under **交互** (Interaction).

### Hover for playback controls or right-click to check system activity

| Replay a line you missed | Find out why a video call is stuttering |
| :--- | :--- |
| [![Expanded player with cover art, a seek bar and previous, pause and next buttons](docs/assets/daily/music.png)](docs/assets/daily/music.png) | [![System Monitor showing a CPU graph, 40% memory usage and live download and upload speeds](docs/assets/daily/monitor.png)](docs/assets/daily/monitor.png) |
| Hover over the clock and drag the seek bar back. Move away to collapse the player. Controls depend on your player’s MPRIS support. Unavailable buttons appear dimmed. | Right-click the clock and choose **More → Monitor**. Compare CPU history, memory use and network speeds. A dash may appear until the second network sample arrives. |

Choose **Appearance → Idle display → Monitor** to check system-wide transfer rates. Open Transfers to see supported downloads and Bluetooth jobs.

### Focus while writing and collect snippets for later

| Focus timer | Clipboard |
| :--- | :--- |
| [![Countdown with today's focus time](docs/assets/daily/focus.png)](docs/assets/daily/focus.png) | [![In-memory clipboard with favorites](docs/assets/daily/clipboard.png)](docs/assets/daily/clipboard.png) |
| Pause, extend or take a break. Inline mode puts the countdown beside the clock when idle. | Enable history in Settings. Click an item to copy it back, then paste into your destination. |

### Check AI usage

Press <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> and select **More → AI usage**. Set layouts, service order and alerts under **Settings → AI**. Click the chart to switch between 7 and 30 days. Choose an idle summary under **Appearance → Idle display**.

Turn on **Automatic updates** for the services you use. Track Claude Code and Codex limits, daily Gemini CLI turns and your DeepSeek API balance. Manual values and imported records stay available. [Connect a service](docs/guide.md#ai-usage)

When both windows are available, [see five-hour and weekly limits together](docs/assets/daily/ai-windows.png). Click **↻** to refresh connected Codex and DeepSeek accounts. Set a DeepSeek low-balance alert in **Settings → AI**.

<p align="center">
  <img src="docs/assets/daily/ai-auto.png" width="560" alt="AI usage overview with sample Claude context, Codex limits, Gemini turns and DeepSeek balance">
</p>

### Hide message details while sharing your screen

| Details visible | Details hidden |
| :--- | :--- |
| [![A Telegram notification shows the sender’s name and an invitation to watch the sunset](docs/assets/daily/notification.png)](docs/assets/daily/notification.png) | [![The same notification shows only Telegram and a generic new message alert](docs/assets/daily/private.png)](docs/assets/daily/private.png) |

Before sharing, enable **提醒 → 隐藏通知详情** (Hide notification details). The island shows only the app name and a generic alert. GNOME’s own banners and notification history keep their settings.

### When WeChat or DingTalk only flashes its tray icon

| WeChat unread alert | DingTalk unread alert |
| :--- | :--- |
| [![A WeChat alert invites you to click to open WeChat](docs/assets/daily/wechat.png)](docs/assets/daily/wechat.png) | [![A DingTalk alert invites you to click to open DingTalk](docs/assets/daily/dingtalk.png)](docs/assets/daily/dingtalk.png) |

Enable **提醒 → 微信和钉钉托盘提醒** (WeChat and DingTalk tray alerts). When RippleBar detects sustained flashing or an unread badge update, click the alert to open the app or right-click to dismiss it. Tray signals alone reveal neither the message text nor whether it came from a group or a direct chat. [How tray alerts work](docs/guide.md#notifications-and-devices)

### In a meeting or on the move

| Turn down the volume before a call | Adjust to a brighter room |
| :--- | :--- |
| [![A blue volume bar reads 42%](docs/assets/daily/volume.png)](docs/assets/daily/volume.png) | [![A yellow screen brightness bar reads 68%](docs/assets/daily/brightness.png)](docs/assets/daily/brightness.png) |
| Press a volume key to see the level. Repeated presses update the same indicator. | Press a brightness key to see the percentage. Physical monitor buttons that bypass GNOME won’t trigger it. |

| Check your audio output | Plug in your laptop |
| :--- | :--- |
| [![The output device has switched to Studio Headphones](docs/assets/daily/headphones.png)](docs/assets/daily/headphones.png) | [![A green battery indicator shows the laptop charging at 82%](docs/assets/daily/charging.png)](docs/assets/daily/charging.png) |
| Switch the default audio output to your headphones and confirm the device name in the island. | See the battery level when charging starts. A brief alert also appears when you unplug or the battery fills up. |

## Quick start

**Ubuntu 24.04 on amd64?** Download the [v1.4.0 DEB](https://github.com/jience/ripplebar/releases/download/v1.4.0/island-notch_1.4.0_amd64.deb) and [SHA256SUMS](https://github.com/jience/ripplebar/releases/download/v1.4.0/SHA256SUMS) into one folder. Verify and install from there. No Rust toolchain is required. For a previous per-user installation, [update from source](docs/guide.md#update-or-remove).

```bash
sha256sum --check SHA256SUMS && sudo apt install ./island-notch_1.4.0_amd64.deb
```

Log out and back into Wayland, then [enable the extension](#enable-ripplebar).

<details>
<summary><strong>Prefer a standalone demo or a per-user install? Build from source</strong></summary>

### Try or install from source

You’ll need **Rust 1.85+**, Cargo and the GTK 4 runtime. Skip this installation if you already installed the DEB. Clone the repository or use **Code → Download ZIP** and open the extracted folder containing `Cargo.toml`.

```bash
git clone https://github.com/jience/ripplebar.git
cd ripplebar
```

**Try it before installing.** This opens a standalone player with sample data. It leaves your GNOME extensions alone. Press <kbd>Ctrl</kbd> + <kbd>C</kbd> in the terminal to quit.

```bash
cargo run --release --locked --offline -- --standalone-demo
```

**Put it in the top bar.** Install for your user, then log out and back into a Wayland session so GNOME can discover the extension.

```bash
bash scripts/install.sh
```

</details>

### Enable RippleBar

After signing back in, enable RippleBar and open its settings.

```bash
gnome-extensions enable island@local
gnome-extensions prefs island@local
```

**Try the clock.** Close preferences and hover over the time. With no music playing, the system monitor opens and hides when you move away.

To try the ripple effect with a sample track after a DEB install, run `island --demo`. Run `island --end-demo` to return to live playback. [Demo from source](docs/guide.md#try-the-clock) · [Troubleshooting](docs/guide.md#troubleshooting)

## Make the clock yours

RippleBar 1.4 defaults to **Adaptive**. To try [Liquid Glass](docs/assets/daily/liquid-player.png), open **Settings → Appearance → Theme and appearance**. Choose a finish and adjust the background blur. The live spectrum is optional under **Interaction → Playback**.

In **Appearance**, [preview a scene](docs/assets/daily/appearance.png), pick colors from the cover, choose separate light and dark themes and save your own presets. Set a different size on each display. [Configure appearance and sizing](docs/guide.md#preferences)

| Listen during a focus session | Put a record on |
| :--- | :--- |
| [![Player beside a focus timer](docs/assets/daily/duet-player.png)](docs/assets/daily/duet-player.png) | [![Vinyl player with a turntable, orange digits and tactile buttons](docs/assets/daily/vinyl-player.png)](docs/assets/daily/vinyl-player.png) |
| Click the timer to bring it forward and the cover to return to the player. [Notifications appear separately](docs/assets/daily/duet-three.png). | Choose **Vinyl** for a rotating record and tactile buttons. Scroll over the focus dial to adjust the time. |

Turn off **Dual islands** in Appearance to keep one panel. The sunset illustration is used for the demo. Live playback uses your player's own artwork.

Choose [**Inline**](docs/assets/clock.gif) to keep the cover and waveform beside the time, or [**Stacked**](docs/assets/stacked.gif) to keep the song title visible below it. Switch layouts under **外观 → 时钟与灵动岛** in preferences.

**Preview a hover effect** &nbsp; [Ripple](docs/assets/clock.gif) · [Aurora](docs/assets/aurora.gif) · [Sparks](docs/assets/sparks.gif) · [Jelly](docs/assets/jelly.gif)

You can also choose a plain reveal or switch animations off. RippleBar respects the desktop animation setting.

## Compatibility and privacy

- RippleBar v1.4.0 targets **GNOME 46 on Wayland**. Support for GNOME 47 and 48 is experimental. X11 is unsupported.
- The shelf holds up to **40 local references**. Only pinned paths persist across sessions. Clipboard history, recent alerts, screenshot collection and calendar access default to off.
- Online cover art is optional. The waveform is decorative and uses no microphone input. WeChat and DingTalk tray hints can indicate unread activity, but they can’t identify a sender or group.
- The executable is named `island` and the extension ID is `island@local` for compatibility with existing installs.

[Configuration](config.ini) · [Update or remove](docs/guide.md#update-or-remove) · [Build and test](docs/guide.md#build-and-test)

---

**If RippleBar earns a spot on your desktop, please give it a star ★ on GitHub.**

[Report a bug](https://github.com/jience/ripplebar/issues/new?template=bug_report.yml) · [Suggest a feature](https://github.com/jience/ripplebar/issues/new?template=feature_request.yml) · [Contribute](CONTRIBUTING.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Security](SECURITY.md)
