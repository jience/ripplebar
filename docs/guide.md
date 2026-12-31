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
sudo apt install ./dist/island-notch_2.0.0_amd64.deb
```

Sign back in and enable `island@local` as above.

## New in 2.0

The default tabs are now **Overview** (Dashboard), **Music** and **Files**. **Super+Shift+I** still opens Files by default. Upgrades keep custom positions and hidden tools, even if you changed only a few entries. Use **Features → Navigation order** to adjust them.

- **Dashboard** · [Choose a layout](#customize-overview), drag cards across pages, feature a card and save up to five presets.
- **Files** · [Filter by category](#file-categories), select across pages and drag a group with an item count.
- **Multiple displays** · [Summon the island](#top-edge-on-a-secondary-display) on another display while keeping the open tool’s page and selection. **Follow pointer** has its own delay, adjustable from 80 to 1000 ms (default 185 ms).
- **Performance** · RippleBar skips unnecessary idle redraws and reuses compatible cover images to avoid an extra full-size copy.

### Try the 2.0 design

For a quick comparison, open **Appearance → Live preview** and choose **Dashboard**, **Dual islands · Dashboard**, **Files**, **Dual islands · Files** or **Compact dual islands**. These scenes use sample data.

Under **Appearance → Theme and appearance**, choose **Adaptive** or **Morning Mist**.

- **Ink** is Adaptive’s single island. A running focus timer can take the main spot on the dark dashboard. Use the button on the dial to pause or resume. Click elsewhere on the card to open Focus.
- **Twin Islands** · In Adaptive, enable **Appearance → Clock and island → Dual islands**. Start a focus timer and open Files to see both. On the dashboard, an active transfer or a meeting starting within 15 minutes can move the timer to the side.
- **Morning Mist** uses light, translucent cards on one island. In Spotlight with automatic selection and smart ordering, weather takes the lead when it is on the first page. This theme is independent of the Soft frost finish in Liquid Glass. You can set it as the light theme and keep Adaptive for dark mode.

To keep Ink, turn off **Dual islands**. Dual scenes in the preview then show the corresponding single island, as they do for other themes. Your previous themes and presets remain available.

**Motion** · Open **Appearance → Motion and effects → Motion profile**. Start with **Balanced** (default), choose **Soft** for gentler movement with less bounce, or **Snappy** for quicker opening and closing. Adjust **Animation speed** separately.

**Fluid transitions for dual islands** is on by default. Turn it off to keep Twin Islands without the blending effect. Turning off animations or enabling **Reduced motion** suspends both the profile and the fluid effect. Your choices are preserved in appearance presets.

**Music** · In Adaptive and Morning Mist, click **Music** from another panel while a track is available to open the player. In the album view, click the cover or **Music** again for the source list, also available with `island --music`. Drag the waveform in Ink or the progress bar in Morning Mist to seek. The waveform shows progress independently of the optional live spectrum.

**Files** · Adaptive uses a grid. Hover and click **×** at the top left to remove a reference. The check at the top right indicates selection. In Morning Mist, select rows in a list and use **×** on the right. Both layouts support multi-selection, dragging, pinning and previewing. Removing a reference leaves the original intact.

### Customize Overview

Open **Features → Dashboard → Dashboard layout**. Preview the result under **Appearance → Live preview → Dashboard**.

| Layout | What fits |
| --- | --- |
| **Spotlight** (default) | One featured card and up to three others per page. When the focus timer occupies a side island, the main island fits up to three cards. |
| **Grid** | Up to four equal cards per page, arranged in two columns. |
| **Compact** | Up to seven cards on one page. |

**Feature a card** · Set **Featured card** in Spotlight or right-click a card in **Overview**. Right-clicking from Grid or Compact switches to Spotlight. Right-click the same card again to return to automatic selection. If your choice is hidden, empty or on a side island, another available card takes its place. Right-click the **top edge of the panel** to close it.

**Reorder cards** · Drag the body of a card onto another card. A label follows the pointer and an outline marks the destination. Hold the card over **Next group** until the label says **Hover to turn page**. After about 0.55 seconds the page turns. Drop onto the destination card or release over empty space to cancel. Click **Next group** without dragging to browse normally.

Once the new order is saved, **Smart ordering** turns off and **Featured card** returns to **Automatic**. Hidden cards stay hidden. Cards without data keep their places for when they return.

**Keyboard** · Open the panel with **Super+Shift+I** and choose **Overview**. Use **↑ / ↓** to select, **Shift+↑** or **Shift+↓** to move a card and **F** to toggle the featured card. **Enter** opens the selected tool.

**Dashboard presets** · Under **Features → Dashboard**, enter a name and press **Enter** to save up to five local presets. Select a saved name and choose **Apply preset** or **Delete preset**. A preset stores the layout, featured card, smart ordering, card order and visibility. Applying one leaves your data sources, themes and navigation unchanged. Deleting a preset keeps the active layout.

## New in 1.9

- **Music sources** · Open **More → Playback** or run `island --music` to choose which player to control. Switching sources leaves playback unchanged. Press **A** on the Playback panel to return to automatic selection. [Music controls and shortcuts](#music-controls)
- **Volume and seeking** · Drag the volume bar in the expanded Adaptive player or the Playback panel. On the panel, press **J / L** to seek back or forward 10 seconds when supported.
- **Synced lyrics** · Drag the seek bar to preview your local LRC text. Enhanced files highlight timed words, while plain files estimate progress between lines. [Add local lyrics](#local-lyrics)
- **Spectrum styles** · Try **Particles** or **Liquid waves** under **Interaction → Playback → Spectrum style**. Use **Appearance → Live preview** to explore the effects with sample data.

## New in 1.8

- **Inbox** · Open **Inbox** or run `island --inbox`. Choose **By app** to see the latest preview from each app. Select an app to read its alerts in order. [Inbox controls and privacy](#inbox)
- **Fewer duplicates** · Identical alerts from the same app count once within 10 seconds. A WeChat or DingTalk notification takes priority over a matching tray hint. A falling badge count updates quietly.
- **Snoozed** · Select any pending reminder to cancel it or set a new delay of 5, 10 or 30 minutes from now. This works even with history off.
- **Live preview** · Explore **Inbox**, **Snoozed alerts** and **Edit reminder** with sample data under **Appearance → Live preview**.

## New in 1.7

- **Dashboard** · Open **More → Dashboard** or run `island --dashboard`. Pick up to seven cards and let upcoming meetings, focus timers and transfers take priority. [Customize the dashboard](#dashboard)
- **Hourly forecast** · Switch between up to five saved cities, check the next 24 hours in six-hour steps and see local sunrise and sunset times. Only the selected city is queried.
- **Precipitation alerts and air quality** · Under **Features → Weather**, choose a threshold for rain alerts in the next hour or enable US AQI. Both are off by default. [Weather settings and privacy](#weather)
- **Live preview** · Try Dashboard, Hourly forecast and Weather details with sample data under **Appearance → Live preview**.

## New in 1.6

- **Secondary displays** · Pause at the center of the top edge for about 260 ms. Move into the panel to use it, click an empty area to keep it open and right-click the header to close it. [Adjust the gesture](#top-edge-on-a-secondary-display)
- **Placement and onboarding** · Click a display on the map in **Appearance → Placement**. Choose **Locate island** to find the island or **Test activation** to try the highlighted entry point. Replay the introduction and check shortcut registration under **Interaction → Panel and shortcut**.
- **Search preferences** · Press **Ctrl+F**, search for “spectrum”, “weather” or “secondary display” and press Enter to reach the matching control. [Preferences and introduction](#preferences)
- **City matches** · Choose the right region under **Features → Weather**. Switching languages keeps your selection. Failed forecasts retry sooner when the network returns. [Weather and privacy](#weather)
- **Fixes** · Removed bright bottom lines and softened side seams on glass themes. AI usage now has consistent keyboard and pointer controls. An unread pulse on an otherwise still island needs fewer redraws.

## New in 1.5

- **Weather** is optional. Open **Features → Weather**, apply a city and enable online weather. Choose **More → Weather** or run `island --weather`. See [Weather](#weather) for the idle display, units, cache and privacy settings.
- **Dual islands** keep the Adaptive theme and live spectrum when a focus timer joins the expanded player. Enable **Appearance → Dual islands** and **Interaction → Playback → Live music spectrum** to try it.
- **Frosted Glass and Liquid Glass** keep the blur behind the island when GNOME changes the order of windows. Sign out and back in after updating to load the new Shell module.

## New in 1.4

RippleBar v1.4.0 adds eight ways to use the island. Open settings with `gnome-extensions prefs island@local`. For a per-user installation, use `target/release/island` in the source tree in place of `island` in the commands below.

| Feature | Try it |
| --- | --- |
| Liquid Glass | Select **Liquid Glass** in **Appearance → Theme and appearance**. Choose Clear, Soft frost (default) or Dark and set blur from 0 to 48 px (default 22). GNOME Shell blurs the desktop behind the island. Cairo simulates highlights and refraction. |
| Magnetic clock | With clock hover enabled, move toward the time along the top bar. The halo follows the pointer while the clock stays put. In **Appearance → Motion and effects**, choose off, subtle, natural (default) or strong. Reduced motion disables the effect. |
| Music spectrum | In **Interaction → Playback**, enable the live spectrum and choose gradient bars, waves or a ring. It is off by default. Play music and expand the player to see it. |
| Unread light | Under **Alerts → Notifications**, enable the light beside the clock. Green means WeChat, blue means DingTalk. Click the light to open recent alerts. Clearing a local hint leaves the app’s read status unchanged. Tray flashes alone cannot provide a message count. |
| Remind me later | Choose **5**, **10** or **30 minutes** at the bottom of a notification. Manage reminders in **Inbox** (`island --inbox`). The queue lives in memory only. Reminders respect lock-screen privacy and Do Not Disturb. |
| Multiple displays | Under **Appearance → Placement**, keep a fixed display (default), follow the pointer or follow the active window. |
| Pin open | Click the pin at the upper right of the expanded player to keep it open after moving away. Click it again to unpin. You can also pin a panel opened by hovering. Run `island --close` or lock the screen to release it. |
| Quick launcher | Open **More → Quick launcher** or run `island --launcher`. Choose up to six apps under **Features → Quick launcher**, or leave all slots empty to use GNOME favorites. Drag an icon over another to save a custom order in RippleBar. Click **Use GNOME favorites** to follow the system list again. |

**Spectrum and privacy.** During normal playback, analysis runs only while the expanded player is visible and screen sharing is inactive. The [PipeWire recorder](https://pipewire.pages.freedesktop.org/pipewire/page_man_pw-cat_1.html) reads the default output monitor, including other apps playing through that output. RippleBar never selects a microphone or saves audio. If the spectrum is unavailable, check that PipeWire and WirePlumber are running and that `wpctl` and `pw-record` are installed. On Ubuntu, install missing tools with `sudo apt install wireplumber pipewire-bin`. Demo and preview scenes use sample data.

## Try the clock

No music playing? With the extension enabled, preview the player at the clock using sample data. The demo is silent.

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
| Right-click the clock | Toggle the tools panel when the island is on the primary display |
| Click an idle summary | Open the corresponding panel on the island's current display |
| Right-click the panel header | Close the panel, including a temporary panel opened by hovering |
| Click the pin beside the gear | Keep a temporary panel open after moving the pointer away |
| <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | Toggle the tools panel even when the island is hidden |

Players must expose MPRIS controls. Automatic selection favors the player that started most recently and keeps the last one visible for five seconds after pausing. Seeking requires a duration, a valid track ID and seek support. A disabled control means the player hasn't advertised that action.

### Top edge on a secondary display

Use **Interaction → Secondary display gestures → Open at the top edge** to adjust or disable the gesture. It is on by default and normally applies to the secondary display hosting the island. The primary clock keeps its own hover settings.

1. Move the pointer to the middle of the top edge and pause for 260 ms. The default area is 168 logical pixels wide and 3 high. You can set the delay to 100–1000 ms and the width to 80–400 logical pixels.
2. A hidden island opens the default tool. An idle summary opens its matching panel, such as AI usage, Weather or Monitor. Playback keeps the existing player hover controls.
3. Move into the panel to use it. Moving away restores the idle view after the usual delay. Click empty space or the pin to keep the panel open. Right-click the header to close it.

The gesture ignores quick passes and drags. It pauses during fullscreen on the destination display, lock, Overview, system banners and privacy-protected screen sharing. After closing, leave the edge and return to trigger it again.

**Summon on demand** · Under **Appearance → Placement → Display behavior**, select **Summon on demand** and choose a startup display. Try this with HDMI-2 as your primary display on the right and DP-2 on the left.

- Set HDMI-2 as your startup display. Moving the pointer between displays leaves the island in place. Pause at the top center of DP-2 to call it over, opening the player if music is playing. Hover over the primary clock to bring it back.
- Hovering leaves an explicitly opened tool in place. Press **Super + Shift + I** with the pointer on the destination, or right-click the primary clock, to bring the tool with its page, query and selection. Repeat on the same display to close it.
- The startup display is remembered for the next login or display reconfiguration. If disconnected, the island falls back to the system primary. Each display keeps its own size settings.

## Preferences

Open **Settings** in the tools panel or run `gnome-extensions prefs island@local`. At the top of **Appearance**, choose System default, Simplified Chinese, Traditional Chinese, English, Japanese or Korean. Unsupported locales fall back to English. Changes apply immediately. The GNOME clock, file names, notification content and song titles keep their original language.

- **Search preferences** with **Ctrl+F**. Try “spectrum”, “secondary display” or “find city”. Click a result or press Enter to go to its page and expand the section. Press Esc to clear. Search uses setting labels and preset choices, excluding values such as passwords and paths.
- **Appearance → Placement** shows the relative positions of your displays. The outline marks the selected display and the short line marks the current island. Clicking a display sets the startup display in Summon on demand and switches to fixed placement in other modes. **Locate island** briefly marks its position. **Test activation** highlights the target so you can try hovering. Disconnecting the selected display shows a fallback to the primary.
- **Interaction → Panel and shortcut** shows whether the shortcut registered. If it is in use, choose another combination or turn the shortcut off and on again to retry. The introduction runs once on first use of the updated extension. Use **Replay introduction** to repeat it. Hints stay hidden during fullscreen, lock, sharing, Overview, calendar popovers and system banners.

| Page | What to look for |
| --- | --- |
| 外观 · Appearance | Layout, hover effect, display, idle summary, size, opacity, corners, glow and animation |
| 交互 · Interaction | Shortcut, hover delays, middle-click, online cover art and restore defaults |
| 提醒 · Alerts | Notification privacy, chat hints, audio, brightness and power indicators |
| AI | Visibility, order, layout, manual values and thresholds for each service |
| 功能 · Features | Timer settings, opt-in integrations and navigation order |
| 关于 · About | Application and desktop information |

**单行融合 · Inline** places cover art and audio bars around the native clock. **双行融合 · Stacked** adds a second row for the title. You can choose Ripple, Aurora, Sparks, Jelly, or a plain reveal. Disable animation entirely in preferences or with the desktop animation setting.

Under **Appearance → Interface size**, choose **Compact (100%)**, **Comfortable (125%)** or **Large (140%)** for expanded panels. Expanded panels, compact views and notifications can each use 85% to 160%. The defaults are 125%, 100% and 115% respectively. A previously saved scale becomes the expanded size. The system clock keeps its own size.

**Apply sizes to** lets you edit one connector without moving the island. Try 140% on HDMI-2 and 100% on DP-2. Unchanged fields inherit the global values. **Use default sizes for this display** removes that display's overrides. If it disconnects, the island uses the primary screen's settings until it returns.

**Fit to display** temporarily limits the island to 90% of the display width and 85% of the height below the top bar. Turning it off removes the margins. The island still fits the screen, and the saved percentages do not change.

**Adaptive** is the default for new installations. In **Appearance → Live preview**, pick a scene rendered with sample data. Try **Dashboard**, **Hourly forecast** and **Weather details** without enabling online weather.

In **Theme and appearance**, pick a theme and choose the album artwork, theme default or a custom `#RRGGBB` accent. Colors are adjusted for legibility. With **Follow system appearance** enabled, the default system style uses your light theme and the dark preference uses your dark theme.

Under **My presets**, enter a new name and press Enter. Apply or delete the selected preset with the corresponding button. Presets contain only visual settings and never overwrite per-display sizes, credentials or privacy preferences. Enable **Reduced motion** to skip secondary animations.

- A thin line shows playback progress when duration is known. Hover over the clock for artwork, title and playback controls. See [album view and themes](#try-the-20-design).
- In **Adaptive**, enable **Dual islands** to see concurrent playback and focus sessions side by side. Click the timer card to switch to focus controls, then click the side card’s cover to return to playback. Other tools can show a running timer or player alongside the panel.
- When an alert arrives, only its card opens the notification. Click the adjacent music or timer card to pause or resume that activity. Turn off Dual islands to use one panel. The sharing privacy setting also suppresses companion cards when sharing is detected.
- **Vinyl** adds a record player and a digital timer. Scroll over the dial for one-minute steps or click it to add five minutes. Choose Stacked to see the compact record. Reduced motion disables record rotation.

The default display follows the system primary. Choose a connector such as DP-2 to pin the island. Without a native clock on the selected secondary display, RippleBar uses the stacked layout. Unplugging that display falls back to the primary. The island hides on the lock screen, in the overview, and while the target display is in full-screen mode.

Preferences are stored in `~/.config/island/config.ini` by default. See the [sample configuration](../config.ini). Existing keys in the `[Island]` group remain compatible. Set `online=false` to disable HTTPS artwork downloads. Remote covers use curl and are limited to 4 MiB. The default clock waveform is decorative.

## Files and system activity

Drag a local file near the clock to reveal the shelf when the compositor exposes the drag. You can also open the shelf first.

```bash
target/release/island --files
target/release/island --monitor
target/release/island --ai
target/release/island --settings
target/release/island --close
```

Drop local files or folders on the open panel or visible music island. Switch to the destination window, then drag an item out. The receiving app must accept file drops. RippleBar requests a copy and never requests a move.

The shelf keeps four items per page and up to 40 local references. Click cards to select multiple items, then drag from a selected card. Use **×** to remove a reference. Clear retains pins. Undo restores the last batch of removed references. Only pinned paths persist after exit. Preview supports small images up to 4 MiB and the first six lines of common text files. Other files show their extension and path.

### File categories

Click the item count or current category on the shelf. Choose **All**, **Image**, **Document** (including PDFs and spreadsheets), **Archive**, **Audio & video**, **Folder** or **Other**. Changing categories keeps only selections that match the new filter.

In the category menu, **Select all** includes every item across all pages of the current category. **Deselect all** clears the selection. Drag any selected item to copy the group. The stacked icon shows the item count. When dragging files onto the shelf, release them at the **Drop to save** prompt.

With items selected, choose **Remove selected** to remove their references. With nothing selected, **Clear category** clears the current filter’s results. Both actions keep pinned items and leave original files untouched. **Undo** restores the most recent removal.

For keyboard controls, open the panel with **Super+Shift+I** and choose **Files**.

| Key | Action |
| --- | --- |
| **Ctrl+F** | Open categories. Use the arrow keys to choose, **Enter** to apply and **Esc** to return. |
| **Ctrl+A** | Select all items in this category across pages. Press again to deselect all. |
| **Ctrl+C** | Copy the selected paths. |
| **Delete** | Remove the selection, or the focused reference if nothing is selected. |
| **Ctrl+Z** | Undo the last removal. |

### System monitor

The monitor samples once per second while visible. It shows the last 40 CPU samples, memory usage and network transfer rates. CPU and network rates need two readings. Missing values appear as a dash. Network totals exclude loopback and common container bridges. VPNs can cause double counting. Choose **Appearance → Idle display → Monitor** to see the summary.

## Desktop tools

Use the gear to open **Features → Navigation order**. Lower numbers come first and zero hides a tool. Up to four tools appear directly. With five or more, the first three stay visible and the rest appear under **More**. The menu button shows the selected tool’s name. Click its arrow to reopen it. The file shelf remains available if you hide everything.

Open the panel with the shortcut and press **M** for the menu. Use arrow keys to select a tool, Enter to open it and Esc to go back. Choose the theme in **Appearance** and the shortcut and default panel in **Interaction**. For a source install substitute `target/release/island` for `island`.

| Panel | How to use it |
| --- | --- |
| `island --focus` | Start a 25-minute session or a 5-minute break. Pause, extend or stop at any time. Start the next interval manually. Daily totals use local dates. Do Not Disturb and the completion sound are optional. |
| `island --clipboard` | Enable under Features. Holds 20 entries up to 8192 characters or 2 MiB per PNG. Click to copy an item back. Stars last until you clear, lock or exit. Other items expire after 15 minutes by default. |
| `island --inbox` | Open [Inbox](#inbox) to review alerts by app or reschedule individual reminders. History is optional. |
| `island --music` | Open [Playback](#music-controls) to select a player or star a track locally. [Local lyrics](#local-lyrics) use your own LRC files. |
| `island --agenda` | Set a 15-minute reminder or enable a local .ics file using an absolute path. Single events for today and tasks appear here. Click to open a supplied HTTPS meeting link or the system calendar. Task completion is session-only. Recurrences are not expanded. |
| `island --weather` | Open **More → Weather** for the current temperature, feels-like temperature, humidity, wind and three days of highs, lows and peak precipitation probability. |
| `island --dashboard` | Open [Dashboard](#dashboard) to see your active cards. The [Compact layout](#customize-overview) can show up to seven at once. |
| `island --devices` | Choose a system audio output. Enable Bluetooth status for connected devices, reported battery levels and low battery alerts. The × button disconnects a Bluetooth device. |
| `island --transfers` | Enable launcher progress, .part and .crdownload changes in Downloads, and BlueZ OBEX transfers. Unknown sizes show available data only. Coverage depends on each application. The folder button opens Downloads. |

**Keyboard** Open using the shortcut. Tab or left/right switches panels, up/down selects a row, Enter activates it, PageUp/PageDown changes pages and Esc closes. On Files, Space previews, Delete removes references, Ctrl+C copies selected paths and Ctrl+Z undoes removal. See [File categories](#file-categories) for batch actions. In Clipboard, Ctrl+F searches and S stars. On Music, Space toggles playback, N/P skips tracks and +/− adjusts volume.

**Privacy** Clipboard, history, screenshot collection, calendar, Bluetooth and transfer monitoring default to off. Use a dedicated screenshot directory because newly created images there can enter the shelf. Clipboard and alert history are memory-only and clear on lock. When Shell reports a new sharing session, the default privacy setting clears both and hides island notification details. Check GNOME’s own banner settings before sharing. Sensitive-format and password manager filters cannot identify every secret. Exclude apps or turn off capture when needed. Pins, favorite titles, focus totals and optional panel memory use the island directory under XDG_STATE_HOME (normally `~/.local/state/island/`). Uninstall retains user data.

### Music controls

Click the cover in the expanded album view or run `island --music` to open the source list. Select a player to control it. Switching leaves playback in each app unchanged. Click the selected row again to return to automatic selection. Shuffle, repeat, volume and seeking depend on the controls each player exposes over MPRIS.

RippleBar keeps your selection while the player is paused. Automatic selection resumes when it stops or closes, or when you click the selected source name at the top left of Playback.

- **Expanded player** · With multiple sources available, click or scroll over the source name to switch players. Scroll over the volume bar to adjust the current player’s volume.
- **Volume** · Drag the volume bar in the expanded Adaptive player or on the Playback panel. On the panel, scroll over the volume bar to adjust volume. Scrolling elsewhere switches tools.
- **Keyboard** · Open the panel with **Super+Shift+I** and select Playback. Use `[` and `]` to switch players, **A** for automatic selection, **J / L** to seek back or forward 10 seconds, **H** for shuffle and **R** for repeat. **Space** toggles playback, **N / P** skips to the next or previous track and **+ / −** adjusts volume.
- **Spectrum** · Turn on **Interaction → Playback → Live music spectrum** and choose **Particles** or **Liquid waves** under **Spectrum style**. The spectrum follows the default system output, which may include other apps. It uses no microphone and saves no audio.

Try **Music sources**, **Synced lyrics** or **Sample spectrum** under **Appearance → Live preview**. These silent previews use sample data and original text. No player or local lyrics file is needed.

### Local lyrics

Turn on **Interaction → Playback → Show local LRC lyrics**. Put your own UTF-8 file in `~/.config/island/lyrics/` or `$XDG_CONFIG_HOME/island/lyrics/` if set. Use the title reported by the player, for example `Sample.lrc`. RippleBar does not fetch lyrics online.

RippleBar looks for `Artist - Title.lrc` first, then `Title.lrc`. Match the artist and title exactly, including spaces around the hyphen. Use a regular file up to 256 KiB. To reload a file after editing, turn local lyrics off and on.

- **Plain LRC** · A line stamp such as `[00:03.50]` starts a line at 3.5 seconds. The soft sweep estimates progress until the next line. Multiple stamps on one line repeat it at each time.
- **Enhanced LRC** · An inline stamp such as `<00:04.25>` starts the following word or character at that exact time. Drag the seek bar to preview the matching text. Reduced motion keeps timed word highlights and skips the estimated sweep.
- **Timing** · `[offset:+250]` advances the entire file by 250 milliseconds. `[offset:-250]` delays it by the same amount. Lyrics are hidden while screen sharing with privacy protection.

### Inbox

Open **More → Inbox** or run `island --inbox`. Use **By app** to catch up on notifications or **Snoozed** to manage upcoming reminders.

- **By app** · Turn on **Alerts → Notifications → Recent notification history** to start collecting alerts. Click an app to review individual previews, newest first. Click a preview to open GNOME’s notification center. ×3 means three entries still in RippleBar’s history. The app tracks its own unread count separately.
- **Duplicates** · Within 10 seconds, alerts from the same app with identical titles and bodies count once. Different messages with the same title stay separate. A WeChat or DingTalk notification takes priority over a generic tray hint from the same app in that window.
- **Snoozed** · Choose **5**, **10** or **30 minutes** on an incoming notification. You can manage up to 24 reminders in order of due time even with history off. Select one and choose a new delay starting from now, or **Cancel this reminder**. A due reminder can stay **Pending** during Do Not Disturb.
- **Clear only what you need** · **Clear indicators** dismisses local unread hints. **Clear group** removes one app’s history and **Clear history** removes all of it. Clearing history keeps reminders. Canceling a reminder keeps history. The original app’s read status stays unchanged.
- **Keyboard** · After opening the panel with the shortcut, use **↑ / ↓** to select, **Enter** to activate and **PageUp / PageDown** to turn pages. **Esc** goes back one level and closes the panel from **By app**.

History is off by default. It holds up to 30 entries across all apps for 30 minutes by default (adjustable from 1 to 120 minutes). Both history and reminders live in memory only. Locking, sharing with privacy protection or enabling **Hide notification details** clears history and permanently removes titles, bodies and icons from pending reminders. The reminders keep their due times.

To see examples with history off, choose **Inbox**, **Snoozed alerts** or **Edit reminder** under **Appearance → Live preview**.

### Dashboard

Open **Overview** or run `island --dashboard`. To go straight there with **Super+Shift+I**, choose **Dashboard** under **Interaction → Panel and shortcut → Default panel**. To see a summary by the clock, choose **Appearance → Idle display → Dashboard**. Hover to expand.

- **Choose cards** under **Features → Dashboard**. Set Weather, Focus, Agenda, Transfers, AI usage, Files and Monitor to 1–7 in your preferred order. Set a card to 0 to hide it just here. Hiding the tool in **Navigation order** also hides its card.
- **Smart ordering** prioritizes a countdown or an event due within 15 minutes, followed by a running focus timer and active transfers. In the 2.0 Spotlight layout, the theme arranges the remaining cards around your featured card. Turn smart ordering off to keep your own order.
- **Open a tool** by clicking its card. If more cards are available, click **Next group**. After opening with the shortcut, use **↑ / ↓** to select, **Enter** to open and **PageUp / PageDown** to switch groups.

Dashboard uses enabled tools and skips empty cards. It shows a count for files on the shelf. Screen sharing with privacy protection hides all cards.

### Weather

1. Under **Settings → Features → Weather**, enter a city, press Enter or click Apply, choose a temperature unit and enable online weather. Click **Find city** to search again. A unique match is selected automatically. For multiple results, select the region and country under **City matches**. Clear the city and apply to return to the first saved city in GNOME Weather.
2. Choose **Appearance → Idle display → Weather**. Inline mode shows the sky icon and temperature on either side of the clock. Stacked mode shows the city and conditions below it. Hover over the clock for the forecast. Music and notifications take priority.
3. Weather updates every 30 minutes. You can also click **Refresh** once every 30 seconds. After a failure, automatic retries wait 1, 3, 10 and then 30 minutes. Reconnecting can trigger an earlier retry. The panel marks cached data and the inline temperature starts with `~`. Forecasts stay in memory for up to six hours.

Typing sends no requests. Applying a city while online weather is off saves a pending search locally. Choosing a match stores the name, region, country and coordinates rounded to two decimal places in preferences. Changing the interface language preserves the chosen location. Existing city-only configurations still work. Search again to resolve an ambiguous name.

**More weather options**

- **Saved cities** keeps the last five cities you confirm. Select a saved city in preferences. With two or more saved and one selected, click **Next city** in the panel to cycle through them. **Remove current city** selects the next city. Click **Clear city list** twice to erase all saved cities and return to GNOME Weather.
- **Hourly** shows temperature and precipitation probability in local time for the selected city. Click **Next 6 h** to step through four pages, **Details** for sunrise, sunset and optional US AQI, then **3 days** to return. When you open the panel with the shortcut, use **PageUp / PageDown** to move backward or forward. Turn off **Animated weather background** for a still forecast.
- **Precipitation alerts for the next hour** use the existing forecast. A fresh forecast must predict rain or showers and meet the probability threshold (default 70%, range 10–100%). Alerts appear at most once per city per hour. They respect banner settings, Do Not Disturb, privacy mode and screen sharing, and skip open panels or other alerts.

**Data and privacy** Weather, precipitation alerts and air quality are off by default. Manual searches use [Open-Meteo geocoding](https://open-meteo.com/en/docs/geocoding-api). [Open-Meteo forecasts](https://open-meteo.com/en/docs) use only the current city’s coordinates rounded to two decimal places. **Show air quality (US AQI)** sends the same coordinates in a separate request to the air quality service. Air quality data comes from [CAMS ENSEMBLE / Open-Meteo](https://open-meteo.com/en/docs/air-quality-api).

RippleBar never requests device location. Queries pause while locked, during privacy-protected screen sharing or when the weather navigation rank is zero. The free API is [for non-commercial use only](https://open-meteo.com/en/terms). Online weather requires `gir1.2-soup-3.0`. Reading GNOME’s saved city also requires `gir1.2-gweather-4.0`.

## AI usage

Open **Settings → AI** in GNOME extension preferences and turn on **Automatic updates** for each service you want. This turns off manual entry and keeps the saved value. Choose **More → AI usage** or run `island --ai`, then select a service to see the source, update time and history. Automatic updates require Python 3 and are off by default.

| Service | Setup and refresh | Metric |
| --- | --- | --- |
| ChatGPT | Sign in to the [Codex CLI](https://developers.openai.com/codex/app-server/). Checks immediately and every 5 minutes. Supports nvm installations. | Codex limits, with a weekly fallback when the primary window is missing. ChatGPT website activity is outside its scope. |
| Claude | Restart [Claude Code](https://code.claude.com/docs/en/statusline) and send a message. | Five-hour, weekly or gateway spend limit, in that order. Sessions without limits can show context usage under its own label. |
| Gemini | Restart the [Gemini CLI](https://geminicli.com/docs/hooks/reference/). Each AfterAgent event counts once. | Local turns against a personal daily goal, initially 50. |
| DeepSeek | Apply a key in **Save or update API key** before enabling. A GNOME session variable named `DEEPSEEK_API_KEY` takes precedence. Checks every 5 minutes. | [Available balance](https://api-docs.deepseek.com/api/get-user-balance/) in CNY or USD. History keeps the last daily reading. Percentage alerts do not apply. |

The Claude and Gemini switches edit the user's CLI `settings.json` files, preserving existing command-based status lines and other hooks. Only standard JSON is supported. Turn the switches off before uninstalling to remove the integrations. If you already invoke `island-usage` from a custom hook, keep using the local records below to avoid double counting.

DeepSeek uses the system keyring through `secret-tool` from `libsecret-tools`. Disabling updates keeps the key. Remove it with `secret-tool clear application ripplebar provider deepseek`. Locking the screen or sharing it with privacy enabled pauses Codex and DeepSeek polling. Retry failed requests with the refresh buttons. Online readings expire after one hour or at the reported reset, whichever comes first. CLI hooks record events independently while their service is enabled.

Choose **Settings → AI → Sync status → Refresh all** to query connected Codex and DeepSeek sources. Claude and Gemini refresh on the next CLI event. Right-click the panel header or press the panel shortcut again to close the overview.

The dot shows the last sync status and the time shows the age of the sample. Five-hour and weekly limits appear together when both are reported in the same automatic update. Details show time to reset for each window. History and percentage alerts use the primary window.

Turn on **Usage alerts** and set a low-balance amount under **DeepSeek**. CNY and USD use separate thresholds. Zero disables that currency. A successful reading at or below the threshold triggers an alert, which rearms after the balance rises above it.

Choose AI or rotating summaries under **Appearance → Idle display**. Click the trend chart to switch between 7 and 30 days. Data before collection started cannot be recovered. Per-service percentage thresholds override the global value (default 80%). A threshold of zero inherits the global setting. Enabling alerts also signals when a recorded window expires. Missing records remain unknown. RippleBar does not sign you in.

Turn off **Automatic updates** to use local records or select **Manual entry**. Manual values stay until changed. With manual entry off, **Refresh Codex limits** also supports a one-time query.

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

The AI panel, summary or alerts read local totals every five seconds while active. Automatic and imported records use separate files such as `Claude.auto` and `Claude.usage` under `${XDG_STATE_HOME:-$HOME/.local/state}/island/`. These files contain numeric totals, units and timestamps. They never contain chats or API keys.

## Notifications and devices

Regular banners take priority over playback. Click one to invoke its default action. Critical and forced-expanded banners stay with GNOME. Most interactive and persistent notifications do too. WeChat and DingTalk previews can hand control back to the native banner so you can choose the appropriate action.

Privacy mode hides details in RippleBar. GNOME notification history and native fallbacks follow your system settings. Notification text travels over the session bus to the verified app process. [Inbox history and reminders](#inbox) stay in memory only.

If WeChat or DingTalk flashes its tray icon without a banner, RippleBar can show a generic unread hint. Flashing alone reveals no group, sender or message count. When an app supplies a numeric badge, RippleBar updates the count quietly as it decreases. The indicator can miss activity that exists only inside the app. Click a hint to open the app or right-click to dismiss. The full hint normally lasts ten seconds. Continued blinking can leave a smaller badge visible until the icon settles.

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
gjs -m tests/weather.js
node --experimental-vm-modules tests/clock.mjs
bash scripts/package.sh
```

To reproduce the previews, run `target/release/island --render dist/previews` and `bash scripts/preview-effects.sh`. The renderer uses the application UI with simulated desktop chrome and pointer movement.

The tests cover the state machine, local file references, rendering and simulated Shell events. Check clock alignment, calendar clicks, focus, drag and drop, notification handoff and monitor hotplug in a live GNOME session before publishing a build.
