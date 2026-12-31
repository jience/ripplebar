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
  A Dynamic Island for the GNOME clock. Keep music controls and a focus timer in view. Snooze a message without leaving your work.<br>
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
  <img src="docs/assets/ripplebar-en.gif" width="888" alt="A music spectrum and focus timer sit side by side. A message arrives below them. The pointer snoozes it for ten minutes, then hovers over the clock to reveal the player again."><br>
  <sub>RippleBar v1.9.0 · <a href="docs/assets/daily/en/weather.png">Weather</a> · <a href="docs/assets/daily/en/duet-player.png">Player and timer</a> · <a href="docs/assets/daily/en/duet-three.png">Snooze a message</a> · <a href="docs/assets/clock.gif">Ripple effect</a></sub>
</p>

## What you can do

Right-click the clock on the primary display or press <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> to open the panel. **Right-click the panel header to close it on any display.** Left-click the gear for settings.

**No clock on your second display?** Move the pointer to the center of the top edge on the display hosting the island. Pause for 260 ms to open the panel. Move away to close it or click an empty area to keep it open. [Adjust the gesture](docs/guide.md#top-edge-on-a-secondary-display)

**Can’t find the island?** RippleBar highlights the entry point on first launch. Press <kbd>Ctrl</kbd> + <kbd>F</kbd> in preferences and search for **Locate island** to see the [display map](docs/assets/daily/en/display-map.png) and test activation. If the shortcut is taken, pick another under **Interaction → Panel and shortcut**. [Preferences and introduction](docs/guide.md#preferences)

In v1.9.0, Files, Focus and Inbox come first by default. Open **More** for the other tools, or scroll to switch between them.

| Put your favorite tools first | Launch apps from the clock |
| :--- | :--- |
| [![The More menu with Weather and Dashboard among the available tools](docs/assets/daily/en/more.png)](docs/assets/daily/en/more.png) | [![Six apps in the Liquid Glass launcher, including Files and Web](docs/assets/daily/en/liquid-launcher.png)](docs/assets/daily/en/liquid-launcher.png) |
| Under **Features → Navigation order**, give a tool a lower number to move it up, or set it to 0 to hide it. [Keyboard controls](docs/guide.md#desktop-tools) | Open **More → Quick launcher** to use GNOME favorites or choose up to six apps. Drag icons to reorder them just in RippleBar. |

<sub>Click a screenshot to enlarge it. RippleBar renders the island with sample data, a simulated desktop and a simulated pointer.</sub>

### Preview the 2.0 design

**These layouts and motion controls are in the [2.0 development build](#try-or-install-from-source).** The stable download remains v1.9.0. Under **Appearance → Theme and appearance**, choose **Adaptive** to switch between Ink and Twin Islands as tasks change, or **Morning Mist** for light, translucent cards.

| Ink · Focus timer | Morning Mist · Weather and agenda | Twin Islands · Two tasks side by side |
| :--- | :--- | :--- |
| [![Ink dashboard with a large circular focus timer](docs/assets/daily/en/ink-dashboard.png)](docs/assets/daily/en/ink-dashboard.png) | [![Morning Mist dashboard with a weather card and agenda](docs/assets/daily/en/mist-dashboard.png)](docs/assets/daily/en/mist-dashboard.png) | [![Twin Islands with the dashboard and a separate focus timer](docs/assets/daily/en/twin-dashboard.png)](docs/assets/daily/en/twin-dashboard.png) |
| Pause or resume focus from the dial. | See the temperature and your next meeting together. | Check the next event without covering the countdown. |

Under **Appearance → Motion and effects → Motion profile**, choose **Balanced** (default), **Soft** or **Snappy**. Turn off **Fluid transitions for dual islands** to keep the side-by-side layout without the blending effect.

The new defaults put **Overview**, **Music** and **Files** first. Saved navigation orders stay in place. The shortcut still opens Files by default. [Try the layouts and adjust the controls](docs/guide.md#try-the-20-design)

In **Features → Dashboard**, choose **Spotlight** to give one card more room, or try one of these layouts.

| Grid · Compare four cards | Compact · See up to seven at once |
| :--- | :--- |
| [![Equal-size dashboard cards arranged in two columns](docs/assets/daily/en/dashboard-grid.png)](docs/assets/daily/en/dashboard-grid.png) | [![A compact two-column dashboard with all available cards on one page](docs/assets/daily/en/dashboard-compact.png)](docs/assets/daily/en/dashboard-compact.png) |

Drag a card onto another to reorder it. Right-click a card to feature it in Spotlight, or right-click the panel header to close. Save up to five layouts for different tasks. [Reorder cards and save presets](docs/guide.md#customize-overview)

### See what’s happening while you focus

Open **More → Dashboard** in v1.9.0 or run `island --dashboard`. In this example, your focus timer has 18 minutes left, your download is at 76% and design review starts in 22 minutes. With **Smart ordering** on, meetings get priority 15 minutes before they start.

| Glance at your progress | Check your next meeting |
| :--- | :--- |
| [![Focus timer, download progress and temperature below the clock](docs/assets/daily/en/dashboard-summary.png)](docs/assets/daily/en/dashboard-summary.png) | [![Dashboard with a focus countdown, transfer progress, weather and the next meeting](docs/assets/daily/en/dashboard.png)](docs/assets/daily/en/dashboard.png) |
| Choose **Appearance → Idle display → Dashboard**. Stacked mode shows up to three values. Inline mode shows one on each side of the clock. | Hover over the clock to expand the dashboard. Click a card to open its panel. Click **Next group** to see more cards. |

Choose and reorder cards under **Features → Dashboard**. Set **Interaction → Panel and shortcut → Default panel** to **Dashboard** to open it with <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd>. [Customize the dashboard](docs/guide.md#dashboard)

### Check the forecast and your next meeting

| Do you need an umbrella? | How long until the next call? |
| :--- | :--- |
| [![Shanghai at 23°C with a three-day forecast, an 85% chance of rain tomorrow, humidity and wind](docs/assets/daily/en/weather.png)](docs/assets/daily/en/weather.png) | [![Design review, a task to send notes and lunch in Agenda, with a 15-minute countdown](docs/assets/daily/en/agenda.png)](docs/assets/daily/en/agenda.png) |
| Under **Features → Weather**, enter a city, press Enter and enable online weather. If several cities match, choose a region under **City matches**. Select **Appearance → Idle display → Weather** to see the forecast on hover. | Enable **Read a local calendar** under **Features → Desktop integration** and enter the absolute path to your `.ics` file. Open **More → Agenda** and click a meeting to open its HTTPS link. |

Open **More → Weather** or run `island --weather`. Weather is off by default. Once enabled, it updates every 30 minutes via [Open-Meteo](https://open-meteo.com/en/docs). Leave the city blank to use the first saved city in GNOME Weather.

Save up to five cities and switch between them in the panel. Under **Features → Weather**, turn on precipitation alerts to get a heads-up if rain is likely in the next hour. [Weather settings and privacy](docs/guide.md#weather)

| Pick a dry hour for your walk | Check sunset before heading out |
| :--- | :--- |
| [![Six hours of temperature and precipitation forecasts](docs/assets/daily/en/weather-hourly.png)](docs/assets/daily/en/weather-hourly.png) | [![Sunrise, sunset and the US Air Quality Index](docs/assets/daily/en/weather-details.png)](docs/assets/daily/en/weather-details.png) |
| Click **Hourly**, then **Next 6 h** to explore the next 24 hours. | Click **Details** after the fourth page. Optional US AQI data comes from [CAMS ENSEMBLE / Open-Meteo](https://open-meteo.com/en/docs/air-quality-api). |

### Copy a PDF across screens, even if the target folder is closed

Press <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> to open the shelf and drop `Trip.pdf` onto it. Let go of the mouse, open the destination folder on your other monitor, then drag the PDF from the shelf into the folder. This also works across workspaces on a single display.

<p align="center">
  <img src="docs/assets/shelf-demo.gif" width="768" alt="Trip.pdf lands on the shelf on the left display, then a copy appears on the right display while the original stays in place."><br>
  <sub>The original stays on the left. A copy lands on the right. The receiving app must accept file drops.</sub>
</p>

| Open the shelf | Attach files to an email |
| :--- | :--- |
| [![An empty shelf with an arrow marking where to drop files and folders](docs/assets/daily/en/files.png)](docs/assets/daily/en/files.png) | [![The shelf holds a trip itinerary, a beach photo, a spreadsheet and a ZIP archive](docs/assets/daily/en/files-full.png)](docs/assets/daily/en/files-full.png) |
| Drop in files or folders from different locations. Close the shelf while you write. Your items stay on the shelf. | Select several cards and drag them into your draft together. Hover over a card and click **×** to remove it. The original file stays in place. |

**[Current source build](#try-or-install-from-source) only.** Need the PDF and spreadsheet without the photos? Click the item count on the shelf, choose **Document** and press <kbd>Ctrl</kbd> + <kbd>A</kbd> to select every document across all pages. Drag a selected item into your email. The stacked icon shows how many items you’re copying. [Filter files and undo removals](docs/guide.md#file-categories)

Want the island on the right display? Pick that monitor under **Appearance → Placement**. You can also set **Display behavior** to follow the pointer or active window. Displays without the GNOME clock use the stacked layout.

**In the 2.0 development build**, choose **Summon on demand**. Pause at the top center of a secondary display to bring the island over. Hover over the primary clock to bring it back. To move an open file shelf with its current page and selection, move the pointer to the destination and press <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd>.

### Keep listening without switching windows

| Inline · Music beside the clock | Stacked · Song title below the clock |
| :--- | :--- |
| [![Album art, a mint waveform and a thin progress line around the clock](docs/assets/daily/en/inline.png)](docs/assets/daily/en/inline.png) | [![A compact island below the clock shows album art, the track title and a waveform](docs/assets/daily/en/stacked.png)](docs/assets/daily/en/stacked.png) |
| Click the cover to bring a supported player forward. Click the waveform to pause or resume. | See the track title while music plays. When a call comes in, middle-click the clock to pause. |

Left-click the time to open the GNOME calendar. If the player pops up too soon, increase the hover delay under **Interaction**.

### Hover for playback controls or right-click to check system activity

| Replay a line you missed | Find out why a video call is stuttering |
| :--- | :--- |
| [![Expanded player with cover art, a seek bar and previous, pause and next buttons](docs/assets/daily/en/music.png)](docs/assets/daily/en/music.png) | [![System Monitor showing a CPU graph, 40% memory usage and live download and upload speeds](docs/assets/daily/en/monitor.png)](docs/assets/daily/en/monitor.png) |
| Hover over the clock and drag the seek bar back. Move away to collapse the player. Controls depend on your player’s MPRIS support. Unavailable buttons appear dimmed. | Right-click the clock and choose **More → Monitor**. Compare CPU history, memory use and network speeds. A dash may appear until the second network sample arrives. |

Choose **Appearance → Idle display → Monitor** to check system-wide transfer rates. Open Transfers to see supported downloads and Bluetooth jobs.

### Follow the words or switch players

Drag the seek bar to preview a line or switch which player the island controls. These previews use original sample text and simulated playback, with no audio.

| Find the line you missed | Music player and browser open together? |
| :--- | :--- |
| [![Synced local lyrics with a timed phrase highlighted](docs/assets/daily/en/music-lyrics.png)](docs/assets/daily/en/music-lyrics.png) | [![Music sources and volume controls](docs/assets/daily/en/music-sources.png)](docs/assets/daily/en/music-sources.png) |
| Enable **Show local LRC lyrics** under **Interaction → Playback**. RippleBar highlights timed words in enhanced LRC files and estimates progress between lines in plain LRC files. [Add your own file](docs/guide.md#local-lyrics) | Open **More → Playback** in v1.9.0 or click the album cover in the 2.0 album view. Pick a player without starting playback. Click it again to return to automatic selection. [Music shortcuts](docs/guide.md#music-controls) |

Turn on **Live music spectrum** under **Interaction → Playback**. Choose **Particles** or **Liquid waves** under **Spectrum style** to see the display react to system audio.

| Particles | Liquid waves |
| :--- | :--- |
| [![Particles responding to the spectrum bands](docs/assets/daily/en/spectrum-particles.png)](docs/assets/daily/en/spectrum-particles.png) | [![Layered liquid waves in the expanded player](docs/assets/daily/en/spectrum-liquid.png)](docs/assets/daily/en/spectrum-liquid.png) |

### Focus while writing and collect snippets for later

| Focus timer | Clipboard |
| :--- | :--- |
| [![Countdown with today's focus time](docs/assets/daily/en/focus.png)](docs/assets/daily/en/focus.png) | [![In-memory clipboard with favorites](docs/assets/daily/en/clipboard.png)](docs/assets/daily/en/clipboard.png) |
| Pause, extend or take a break. Inline mode puts the countdown beside the clock when idle. | Enable history in Settings. Click an item to copy it back, then paste into your destination. |

### Check AI usage and reset times

| Four services at a glance | Five-hour and weekly limits |
| :--- | :--- |
| [![Claude context, Codex limits, Gemini daily turns and DeepSeek balance](docs/assets/daily/en/ai-auto.png)](docs/assets/daily/en/ai-auto.png) | [![Codex usage details with two reset times and a seven-day trend](docs/assets/daily/en/ai-windows.png)](docs/assets/daily/en/ai-windows.png) |
| Turn on **Automatic updates** for the services you use in **Settings → AI**. Open **More → AI usage** to see the results. Manual values and imported records stay available. | Click a service to see both reset times when the provider reports them. Click the chart to switch between 7 and 30 days. |

Track Claude Code context usage, Codex limits, daily Gemini CLI turns and your [DeepSeek API balance](docs/assets/daily/en/ai-balance.png). Choose **Settings → AI → Sync status → Refresh all** to refresh connected Codex and DeepSeek accounts. You can also set a low-balance alert for DeepSeek. [Connect a service](docs/guide.md#ai-usage)

### Come back to a message later

Ten minutes left in a meeting? Click **10 min later** at the bottom of the [notification](docs/assets/daily/en/notice-later.png). You can snooze a message even with notification history off.

Open **Inbox** or run `island --inbox` to review alerts by app and reschedule individual reminders.

| Catch up by app | Meeting running late? |
| :--- | :--- |
| [![Inbox shows the latest alert and history count for each app](docs/assets/daily/en/inbox.png)](docs/assets/daily/en/inbox.png) | [![Snoozed alerts in order of their next reminder](docs/assets/daily/en/inbox-later.png)](docs/assets/daily/en/inbox-later.png) |
| Enable **Recent notification history** under **Alerts → Notifications**. In **By app**, pick an app to review its messages. ×3 means three saved alerts. | Open **Snoozed** and choose a reminder. Select **5 min later** to get another five minutes from now, or cancel it if you’ve already replied. |

History stays in memory and clears on lock. Clearing history keeps your snoozed reminders. [How Inbox handles duplicates and privacy](docs/guide.md#inbox)

### Hide message details while sharing your screen

| Details visible | Details hidden |
| :--- | :--- |
| [![A Telegram notification shows the sender’s name and an invitation to watch the sunset](docs/assets/daily/en/notification.png)](docs/assets/daily/en/notification.png) | [![The same notification shows only Telegram and a generic new message alert](docs/assets/daily/en/private.png)](docs/assets/daily/en/private.png) |

**Alerts → Notifications → Hide details while sharing** is on by default. When GNOME reports screen sharing, the island shows just the app name and a generic alert. GNOME’s own banners and notification history keep their settings.

### When WeChat or DingTalk only flashes its tray icon

| WeChat unread alert | DingTalk unread alert |
| :--- | :--- |
| [![A WeChat alert invites you to click to open WeChat](docs/assets/daily/en/wechat.png)](docs/assets/daily/en/wechat.png) | [![A DingTalk alert invites you to click to open DingTalk](docs/assets/daily/en/dingtalk.png)](docs/assets/daily/en/dingtalk.png) |

Enable **Alerts → Notifications → WeChat and DingTalk tray alerts**. When a tray icon flashes or its unread count increases, click the alert to open the app or right-click to dismiss it. The optional unread light beside the clock glows green for WeChat and blue for DingTalk. Tray signals alone reveal neither the message text nor whether it came from a group or a direct chat. [How tray alerts work](docs/guide.md#notifications-and-devices)

### In a meeting or on the move

| Choose an audio output before a call | See which downloads have finished |
| :--- | :--- |
| [![Audio devices showing the selected headphones, built-in speakers and Bluetooth earbud battery level](docs/assets/daily/en/devices.png)](docs/assets/daily/en/devices.png) | [![Two transfers in progress and one completed download](docs/assets/daily/en/transfers.png)](docs/assets/daily/en/transfers.png) |
| Go to **More → Audio devices** and click the speakers or headphones. Enable Bluetooth alerts under **Features → Desktop integration** for battery levels on supported devices. | Turn on transfer progress under **Features → Desktop integration**. Open **More → Transfers** to check supported downloads and Bluetooth jobs. Click **Downloads** to open the folder. |

| Turn down the volume before a call | Adjust to a brighter room |
| :--- | :--- |
| [![A blue volume bar reads 42%](docs/assets/daily/en/volume.png)](docs/assets/daily/en/volume.png) | [![A yellow screen brightness bar reads 68%](docs/assets/daily/en/brightness.png)](docs/assets/daily/en/brightness.png) |
| Press a volume key to see the level. Repeated presses update the same indicator. | Press a brightness key to see the percentage. Physical monitor buttons that bypass GNOME won’t trigger it. |

| Check your audio output | Plug in your laptop |
| :--- | :--- |
| [![The output device has switched to Studio Headphones](docs/assets/daily/en/headphones.png)](docs/assets/daily/en/headphones.png) | [![A green battery indicator shows the laptop charging at 82%](docs/assets/daily/en/charging.png)](docs/assets/daily/en/charging.png) |
| Switch the default audio output to your headphones and confirm the device name in the island. | See the battery level when charging starts. A brief alert also appears when you unplug or the battery fills up. |

## Quick start

**Ubuntu 24.04 on amd64?** Download the [v1.9.0 DEB](https://github.com/jience/ripplebar/releases/download/v1.9.0/island-notch_1.9.0_amd64.deb) and [SHA256SUMS](https://github.com/jience/ripplebar/releases/download/v1.9.0/SHA256SUMS) into one folder. Verify and install from there. No Rust toolchain is required. For a previous per-user installation, [update from source](docs/guide.md#update-or-remove).

```bash
sha256sum --check SHA256SUMS && sudo apt install ./island-notch_1.9.0_amd64.deb
```

Log out and back into Wayland, then [enable the extension](#enable-ripplebar). [What changed in 1.9](docs/guide.md#new-in-19)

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

**Adaptive** is the default theme. Turn on the live spectrum under **Interaction → Playback** and choose a style such as gradient bars, a wave or a ring. Choose English, 简体中文, 繁體中文, 日本語 or 한국어 under **Appearance → Language**.

In **Appearance**, [preview a scene](docs/assets/daily/appearance.png), pick colors from the cover, choose separate light and dark themes and save your own presets. Set a different size on each display. [Configure appearance and sizing](docs/guide.md#preferences)

| Liquid Glass with gradient bars | Adaptive with a wave and focus timer |
| :--- | :--- |
| [![Liquid Glass with a colorful spectrum and pin button](docs/assets/daily/en/spectrum-bars.png)](docs/assets/daily/en/spectrum-bars.png) | [![Adaptive player with a wave spectrum and a focus countdown on the right](docs/assets/daily/en/duet-player.png)](docs/assets/daily/en/duet-player.png) |
| Choose **Liquid Glass** under **Appearance → Theme and appearance** to change the finish and blur. Click the pin to keep the player open. | Start a focus session while music plays. The timer appears next to the player, with the spectrum still visible. Click the timer to bring it forward. |

| Give the cover more room | Put a record on |
| :--- | :--- |
| [![Liquid Glass showing the album cover and track details](docs/assets/daily/en/liquid-player.png)](docs/assets/daily/en/liquid-player.png) | [![Vinyl player with a turntable, orange digits and tactile buttons](docs/assets/daily/en/vinyl-player.png)](docs/assets/daily/en/vinyl-player.png) |
| Turn off the spectrum to give the album cover and track details more space. | Choose **Vinyl** for a rotating record and tactile buttons. Scroll over the focus dial to adjust the time. |

Turn off **Dual islands** in Appearance to keep one panel. The sunset illustration is used for the demo. Live playback uses your player's own artwork.

Choose [**Inline**](docs/assets/clock.gif) to keep the cover and waveform beside the time, or [**Stacked**](docs/assets/stacked.gif) to keep the song title visible below it. Switch layouts under **Appearance → Clock and island**.

**Preview a hover effect** &nbsp; [Ripple](docs/assets/clock.gif) · [Aurora](docs/assets/aurora.gif) · [Sparks](docs/assets/sparks.gif) · [Jelly](docs/assets/jelly.gif)

You can also choose a plain reveal or switch animations off. RippleBar respects the desktop animation setting.

## Compatibility and privacy

- RippleBar v1.9.0 targets **GNOME 46 on Wayland**. Support for GNOME 47 and 48 is experimental. X11 is unsupported.
- The shelf holds up to **40 local references**. Only pinned paths persist across sessions. Clipboard history, recent alerts, screenshot collection and calendar access default to off.
- Online cover art is optional. Lyrics come only from your local files. The clock waveform is decorative. The optional live spectrum analyzes system audio output while the player is expanded. It uses no microphone input and saves no audio.
- Online weather sends your search to Open-Meteo and uses only the selected city’s rounded coordinates for forecasts. Enabling US AQI sends the same coordinates to Open-Meteo’s air quality service. RippleBar never requests device location.
- The executable is named `island` and the extension ID is `island@local` for compatibility with existing installs.

[Configuration](config.ini) · [Update or remove](docs/guide.md#update-or-remove) · [Build and test](docs/guide.md#build-and-test)

---

**If RippleBar earns a spot on your desktop, please give it a star ★ on GitHub.**

[Report a bug](https://github.com/jience/ripplebar/issues/new?template=bug_report.yml) · [Suggest a feature](https://github.com/jience/ripplebar/issues/new?template=feature_request.yml) · [Contribute](CONTRIBUTING.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Security](SECURITY.md)
