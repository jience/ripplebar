# RippleBar user guide

[Back to the README](../README.md) · [简体中文指南](guide.zh-CN.md)

RippleBar targets Ubuntu 24.04 LTS, GNOME Shell 46 and a Wayland session. The Rust app draws the island using GTK 4, Cairo and Pango. A GNOME Shell extension starts the app, positions the window, and connects it to the clock and notification tray.

Commands below assume a terminal in the source folder. For a Debian installation, replace `target/release/island` with `island`. The existing executable, extension ID, configuration path and package name are preserved.

## Installation

Check your desktop first. Run these commands from a terminal inside your graphical session.

```bash
gnome-shell --version
echo "$XDG_SESSION_TYPE"
```

Choose one installation method. A user copy of the same extension can take precedence over a system copy.

### Install for your account

Use Rust 1.85 or later with Cargo. The build links directly to the system libraries and uses an offline Cargo build. The Bash installer prints its progress in Chinese.

```bash
bash scripts/install.sh
```

The installer puts the program and extension together in `~/.local/share/gnome-shell/extensions/island@local/` by default. If GNOME hasn’t picked it up yet, save your work and log out and back in. Then run the following commands.

```bash
gnome-extensions enable island@local
gnome-extensions info island@local
gnome-extensions prefs island@local
```

GNOME starts the program on login. Launching the bare executable separately does not give it the Shell connection needed to position its window.

### Install a Debian package

If you have a matching package, use its local path. The following example uses the amd64 package built by `scripts/package.sh`. The source archive does not contain this file.

```bash
sudo apt install ./dist/island-notch_0.5.0_amd64.deb
```

Sign back in and enable `island@local` as above.

## Try the clock

No music playing? With the extension enabled, start a sample track in the real clock window.

```bash
target/release/island --demo
```

Hover over the clock for about 150 milliseconds. Move down into the player to seek or change tracks. The player folds back after you leave for 400 milliseconds. The demo controls affect only sample data. Right-click the demo player to toggle a sample notification. To return to live media, run

```bash
target/release/island --end-demo
```

| Action | Result |
| --- | --- |
| Left-click the time | Open the GNOME calendar and notification history |
| Hover over the time | Reveal music controls, a pending chat hint, or the system monitor when idle |
| Click the cover in the top bar | Ask the active player to raise its window, if supported |
| Click the waveform or middle-click the clock | Toggle playback |
| Right-click the clock | Toggle the tools panel |
| <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | Toggle the tools panel even when the island is hidden |

Players must expose MPRIS controls. If several are playing, the most recently started one takes priority. The player stays visible for five seconds after pausing. Seeking requires a duration, a valid track ID and seek support. A disabled control means the player hasn't advertised that action.

## Preferences

Open **Settings** in the tools panel or run `gnome-extensions prefs island@local`. At the top of **Appearance**, choose System default, Simplified Chinese, Traditional Chinese, English, Japanese or Korean. Unsupported locales fall back to English. Changes apply immediately. The GNOME clock, file names, notification content and song titles keep their original language.

| Page | What to look for |
| --- | --- |
| 外观 · Appearance | Layout, hover effect, display, idle summary, size, opacity, corners, glow and animation |
| 交互 · Interaction | Shortcut, hover delays, middle-click, online cover art and restore defaults |
| 提醒 · Alerts | Notification privacy, chat hints, audio, brightness and power indicators |
| AI | Service visibility, layout, manual percentages, idle summary and usage alerts |

**单行融合 · Inline** places cover art and audio bars around the native clock. **双行融合 · Stacked** adds a second row for the title. You can choose Ripple, Aurora, Sparks, Jelly, or a plain reveal. Disable animation entirely in preferences or with the desktop animation setting.

The default display follows the system primary. Choose a connector such as DP-2 to pin the island. Without a native clock on the selected secondary display, RippleBar uses the stacked layout. Unplugging that display falls back to the primary. The island hides on the lock screen, in the overview, and while the target display is in full-screen mode.

Preferences are stored in `~/.config/island/config.ini` by default. See the [sample configuration](../config.ini). Existing keys in the `[Island]` group remain compatible. Set `online=false` to disable HTTPS artwork downloads. Remote covers use curl and are limited to 4 MiB. The waveform is decorative.

## Files and system activity

Open the shelf before dragging if the island is hidden.

```bash
target/release/island --files
target/release/island --monitor
target/release/island --ai
target/release/island --settings
target/release/island --close
```

Drop local files or folders on the open panel or visible music island. Switch to the destination window, then drag an item out. The receiving app must accept file drops. RippleBar requests a copy and never requests a move.

The shelf keeps four items per page and up to 40 references. Close the panel to keep them for later in the same session. Use **×** to remove a reference or **清空** to clear the list. Disabling the extension, logging out or quitting the app clears it. Remote URLs are unsupported.

The monitor samples once per second while visible. It shows the last 40 CPU samples, memory usage and network transfer rates. CPU and network rates need two readings. Missing values appear as a dash. Network totals exclude loopback and common container bridges. VPNs can cause double counting. Turn on **空闲时显示系统摘要** to keep a summary visible when idle.

## AI usage

Select **AI usage** in the tools panel or run `island --ai`. Choose a list or rings (default) in **Settings → AI**. Click a service for its usage, reset window and seven-day history when available. Turn on **Manual entry** to enter a percentage. It stays until changed. Turn it off to use local records. Restoring defaults resets manual entries and keeps imported records.

The idle summary and alerts are off by default. Valid AI data takes priority over the idle system summary when enabled. Alerts trigger on crossing the threshold (default 80%) and rearm below it. Missing and expired records are marked. RippleBar does not sign you in.

In **Settings → AI → ChatGPT**, turn off manual entry and click **Refresh Codex limits** for a one-time online query using the signed-in CLI. If the desktop session cannot find the CLI on its path, use the terminal command below.

### Connect local records

The optional Python 3 helper is installed as `island-usage` by the DEB. For source installs use `scripts/island-usage` from the checkout or add the extension directory to your shell path.

```bash
export PATH="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/island@local:$PATH"
```

| Service | What the helper measures |
| --- | --- |
| Claude | In your [Claude Code status line script](https://code.claude.com/docs/en/statusline), pass a copy of the JSON input to `island-usage claude`. Keep your normal status line output. The default window is five hours. Use `--weekly` for seven days. Missing rate limits leave the last record intact. |
| ChatGPT | Run `island-usage codex` with a signed-in [Codex CLI](https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md). Add `--watch` to refresh every five minutes until Ctrl+C, or `--weekly` for the weekly window when available. This measures Codex quota only. ChatGPT website activity is outside its scope. |
| Gemini | Run `island-usage gemini --limit 50` from a [Gemini CLI AfterAgent hook](https://geminicli.com/docs/hooks/reference/). Each invocation counts one turn toward a personal daily goal of 50. Use an absolute path in hooks. |
| DeepSeek | Pipe each final [API response](https://api-docs.deepseek.com/quick_start/token_usage/) into `island-usage tokens deepseek --limit 100000` for a daily token goal, or add actual expenses as below. |

```bash
# Run once for an actual ¥0.25 charge against a monthly budget of ¥30
island-usage add deepseek 0.25 --unit cny --limit 30
```

The generic commands accept `claude`, `chatgpt`, `gemini` and `deepseek`. Each service tracks one metric at a time. Changing units replaces that service’s record. Quota history records daily peaks. Other entries accumulate, so importing a response twice counts it twice. Requests and tokens reset daily, CNY and USD budgets monthly, all in UTC. Subscription quotas expire at the reported reset time.

The AI panel, summary or alerts read local totals every five seconds while active. Files such as `Claude.usage` under `${XDG_STATE_HOME:-$HOME/.local/state}/island/` store numeric totals, units and timestamps. The helper does not store chats or API keys. The Codex command uses the CLI’s network connection. The other adapters process only supplied data.

## Notifications and devices

Regular banners take priority over playback. Click one to invoke its default action. Critical and forced-expanded banners stay with GNOME. Most interactive and persistent notifications do too. WeChat and DingTalk previews can hand control back to the native banner so you can choose the appropriate action.

Privacy mode hides details in RippleBar. GNOME notification history and native fallbacks follow your system settings. Notification text travels over the session bus to the verified app process. RippleBar does not write its own message history.

If WeChat or DingTalk flashes its tray icon without a banner, RippleBar can show a generic unread hint. Tray signals do not identify a group, sender or message count. The indicator can miss activity that exists only inside the app. Click a hint to open the app or right-click to dismiss. The full hint normally lasts ten seconds. Continued blinking can leave a smaller badge visible until the icon settles.

Volume and display brightness indicators last about 1.5 seconds. Keys that change an external monitor directly may produce no GNOME event. Output changes involving headphones and laptop power transitions show for about 2.4 seconds. Set `levels=false` or `devices=false` to opt out.

## Troubleshooting

1. **No island.** Check the extension status and session type. Hover over the clock or run the clock demo. Idle hiding is the default.
2. **No controls.** Test another MPRIS player. If the demo works, check the original player's media integration.
3. **No chat hints.** Check system Do Not Disturb, each app's banner settings and the chat's own mute settings. Test with the chat minimized.
4. **Changes missing after updating.** Log out and back in to load updated Shell modules. If the app quit unexpectedly, disable and re-enable the extension.

```bash
gnome-extensions info island@local
/usr/bin/python3 scripts/doctor.py
target/release/island --chat-status
journalctl --user -b -g 'RippleBar|Island|island@local'
```

The optional command `/usr/bin/python3 scripts/doctor.py --notifications` sends a local test notification and checks event headers. Use `/usr/bin/python3 scripts/check-wechat.py` to count tray events for both chat apps over 45 seconds. Review logs and redact private data before sharing them.

## Update or remove

For a user installation, run `bash scripts/update.sh` from the new source folder. It backs up the previous installation and protects unrecognized local changes. If Shell modules changed, save your work and sign out and back in.

```bash
bash scripts/uninstall.sh
```

The uninstaller removes a marked user installation and retains preferences. For a system installation, use a newer local package to upgrade. To remove it, run

```bash
gnome-extensions disable island@local
sudo apt remove island-notch
```

## Build and test

Use a Rust toolchain with rustfmt and Clippy, GJS and Node.js. The release package script also needs dpkg-deb. ImageMagick is optional for the GIF generator.

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
G_DEBUG=fatal-warnings cargo test --locked --offline
gjs -m tests/banners.js
gjs -m tests/system.js
gjs -m tests/config.js
node --experimental-vm-modules tests/clock.mjs
bash scripts/package.sh
```

To reproduce the previews, run `target/release/island --render dist/previews` and `bash scripts/preview-effects.sh`. The renderer uses the application UI with simulated desktop chrome and pointer movement.

The tests cover the state machine, local file references, rendering and simulated Shell events. Check clock alignment, calendar clicks, focus, drag and drop, notification handoff and monitor hotplug in a live GNOME session before publishing a build.
