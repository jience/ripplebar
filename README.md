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
  A Dynamic Island for the GNOME clock, built with Rust and GTK 4.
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
  <sub>RippleBar's renderer with a simulated desktop and pointer. The interface is primarily in Simplified Chinese.</sub>
</p>

**Ubuntu 24.04 LTS · GNOME Shell 46 · Wayland**

A song comes on while you’re working. Glance at the cover beside the clock, hover to see the track, then skip ahead without switching windows. Move away and the controls fold back into the top bar. Left-click the time and your usual GNOME calendar opens.

## Quick start

**Ubuntu 24.04 on amd64?** Download the `_amd64.deb` file under **Assets** on the [Releases page](https://github.com/jience/ripplebar/releases). In the download folder, run the command below, replacing the version if needed. No Rust toolchain is required.

```bash
sudo apt install ./island-notch_0.4.0_amd64.deb
```

Log out and back into Wayland, then [enable the extension](#enable-ripplebar). Choose either the DEB or the per-user installation below.

### Try or install from source

Download the source from **Code → Download ZIP** or clone the repository. Open a terminal in the folder containing `Cargo.toml`. You’ll need **Rust 1.85+**, Cargo and the GTK 4 runtime on an Ubuntu GNOME desktop.

**Try it before installing.** This opens a standalone player with sample data. It leaves your GNOME extensions alone. Press <kbd>Ctrl</kbd> + <kbd>C</kbd> in the terminal to quit.

```bash
cargo run --release --locked --offline -- --standalone-demo
```

**Put it in the top bar.** Install for your user, then log out and back into a Wayland session so GNOME can discover the extension.

```bash
bash scripts/install.sh
```

### Enable RippleBar

After signing back in, enable RippleBar and open its settings.

```bash
gnome-extensions enable island@local
gnome-extensions prefs island@local
```

**Nothing on screen?** RippleBar hides when idle. Hover over the clock to see system activity, or press <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> to open the file shelf. [Test the clock with sample music](docs/guide.md#try-the-clock) or [troubleshoot setup](docs/guide.md#troubleshooting).

## What you can do

| Carry files between windows | Check a setting at a glance |
| :--- | :--- |
| ![Four sample files in the temporary shelf](docs/assets/shelf.png) | ![A brightness indicator showing 68 percent](docs/assets/brightness.png) |
| Drop files or folders onto the shelf. Switch workspaces or monitors, then drag an item out to copy it. Clearing the shelf leaves the originals in place. | Adjust volume or brightness with your keyboard. Check the active audio output or battery state, then get back to the song. |

- **Play, pause and seek.** Middle-click the clock to toggle playback. Hover for controls supported by your MPRIS player.
- **Read a notification without losing your place.** A banner briefly takes over the player. Hide message details in preferences or leave banners to GNOME.
- **Check CPU, memory and network activity.** Open the monitor on demand, or keep a small summary in the top bar.
- **Choose your display.** Follow the primary screen or pin RippleBar to a specific monitor. Unplug it and the island falls back to the primary screen.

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
