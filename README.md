<h1 align="center">
  <img src="docs/assets/ripplebar.svg" width="56" height="56" alt=""><br>
  RippleBar
</h1>

<p align="center">
  <a href="https://github.com/jience/ripplebar/stargazers"><img src="https://img.shields.io/github/stars/jience/ripplebar?style=flat-square&amp;color=ffb454&amp;logo=github" alt="GitHub stars"></a>
  <a href="https://github.com/jience/ripplebar/forks"><img src="https://img.shields.io/github/forks/jience/ripplebar?style=flat-square&amp;color=58a6ff" alt="GitHub forks"></a>
  <a href="https://github.com/jience/ripplebar/releases"><img src="https://img.shields.io/github/v/release/jience/ripplebar?include_prereleases=true&amp;style=flat-square&amp;color=42d392" alt="Latest release including previews"></a>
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
  <a href="#what-you-can-do">Everyday examples</a> · <a href="#quick-start">Quick start</a> · <a href="#make-the-clock-yours">Layouts and effects</a> · <a href="docs/guide.md">User guide</a>
</p>

<p align="center">
  <a href="https://github.com/jience/ripplebar/releases"><img src="https://img.shields.io/badge/Download-Ubuntu%20DEB-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white" alt="Download the Ubuntu DEB from GitHub Releases"></a>
</p>

<p align="center">
  <img src="docs/assets/clock.gif" width="768" alt="A pointer hovers over the GNOME clock. Blue ripples reveal album art, a seek bar and playback controls. Moving away folds them back into the top bar."><br>
  <sub>RippleBar's renderer with a simulated desktop and pointer. The interface is primarily in Simplified Chinese.</sub>
</p>

## What you can do

### Copy a PDF across screens, even if the target folder is closed

1. Press <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> to open the [file shelf](docs/assets/shelf.png). Drag `Trip.pdf` onto it.
2. Let go of the mouse. Open the destination folder on your other monitor, or switch workspaces on a single display.
3. Drag the PDF from the shelf into the folder to copy it. Click **×** on the card to remove the reference. The original stays where it was.

<p align="center">
  <img src="docs/assets/shelf-demo.gif" width="768" alt="Trip.pdf lands on the shelf on the left display, then a copy appears on the right display while the original stays in place."><br>
  <sub>Simulated two-screen drag and drop. The receiving app must accept file drops.</sub>
</p>

**Putting together email attachments?** Collect a quote, a photo and a ZIP from different folders. Close the shelf while you write, then reopen it and drag the files one at a time into your email draft.

### Keep listening without switching windows

| When you want to… | Try this |
| :--- | :--- |
| Replay a line you missed | Hover over the clock and drag the progress bar back. Move away to fold the player up. |
| Pause for a call | Middle-click the clock, or click the waveform to the right of the time in the inline layout. |
| Get back to your playlist | In the inline layout, click the cover to the left of the clock to bring a supported player forward. |
| Check next week’s date | Left-click the time to open the calendar menu. If the player pops up too soon, increase the hover delay under **交互** (Interaction). |

Playback and seeking depend on the controls your player exposes through MPRIS. Unavailable buttons appear dimmed.

### In a meeting or on the move

| Sharing your screen | Adjusting to a brighter room |
| :--- | :--- |
| ![A sample notification showing a sender and message before privacy mode is enabled](docs/assets/notification.png) | ![The brightness indicator reads 68 percent after a key press](docs/assets/brightness.png) |
| This preview shows the default behavior. Enable **提醒 → 隐藏通知详情** (Hide details) before sharing. RippleBar will show a generic alert. GNOME’s own banners and history keep their settings. | Press a brightness key to see the new percentage. Repeated presses update the same indicator. Physical monitor buttons that bypass GNOME won’t trigger it. |

- **WeChat or DingTalk only flashes its tray icon?** Enable **提醒 → 微信和钉钉托盘提醒**. Click the unread hint to open the app, or right-click to dismiss it. [How tray hints work](docs/guide.md#notifications-and-devices)
- **Joining a call?** Switch the default audio output to your headphones. Check the device name in the island, then use a volume key to check the level.
- **Leaving your desk?** Unplug your laptop to see it switch to battery power. You’ll also get a brief indicator when charging starts or the battery fills up.

### Check system activity and manage two displays

- **A video call starts stuttering.** Right-click the clock and select **系统监控** (System Monitor). Compare the CPU history, memory use and network rates. A dash can appear until the second sample arrives.
- **You’re uploading a large file.** Enable **外观 → 空闲时显示系统摘要** and click the idle summary to check live transfer rates. These cover the whole system. Check the upload app for individual file progress.
- **You want the island on the right display.** Choose its connector under **外观 → 显示器**. RippleBar falls back to the primary screen when you unplug it and returns when it reconnects. A display without the GNOME clock uses the stacked layout.

## Quick start

**Ubuntu 24.04 on amd64?** Download the `_amd64.deb` file under **Assets** on the [Releases page](https://github.com/jience/ripplebar/releases). Run the command below in the download folder, adjusting the version to match the file. No Rust toolchain is required.

```bash
sudo apt install ./island-notch_0.4.0_amd64.deb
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

Choose [**Inline**](docs/assets/clock.gif) to keep the cover and waveform beside the time, or [**Stacked**](docs/assets/stacked.gif) to keep the song title visible below it. Switch layouts under **外观 → 时钟与灵动岛** in preferences.

**Preview a hover effect** &nbsp; [Ripple](docs/assets/clock.gif) · [Aurora](docs/assets/aurora.gif) · [Sparks](docs/assets/sparks.gif) · [Jelly](docs/assets/jelly.gif)

You can also choose a plain reveal or switch animations off. RippleBar respects the desktop animation setting.

## Compatibility and privacy

- The Shell integration targets **GNOME 46 on Wayland**. Other Shell versions and X11 are outside the current target.
- The shelf holds up to **40 local references** in memory. They disappear when the app exits. Moving an original can break its reference.
- Online cover art is optional. The waveform is decorative and uses no microphone input. WeChat and DingTalk tray hints can indicate unread activity, but they can’t identify a sender or group.
- The executable is named `island` and the extension ID is `island@local` for compatibility with existing installs.

[Configuration](config.ini) · [Update or remove](docs/guide.md#update-or-remove) · [Build and test](docs/guide.md#build-and-test)

---

**If RippleBar earns a spot on your desktop, please give it a star ★ on GitHub.**

[Report a bug](https://github.com/jience/ripplebar/issues/new?template=bug_report.yml) · [Suggest a feature](https://github.com/jience/ripplebar/issues/new?template=feature_request.yml) · [Contribute](CONTRIBUTING.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Security](SECURITY.md)
