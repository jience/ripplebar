<h1 align="center">
  <img src="docs/assets/ripplebar.svg" width="56" height="56" alt=""><br>
  RippleBar
</h1>

<p align="center">
  <strong>Hover for music. Click for your calendar.</strong><br>
  A Dynamic Island for the GNOME clock, built with Rust and GTK 4.
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a> &nbsp; / &nbsp;
  <a href="#quick-start">Quick start</a> · <a href="docs/guide.md">User guide</a>
</p>

<p align="center">
  <img src="docs/assets/clock.gif" width="768" alt="A pointer hovers over the GNOME clock. Blue ripples reveal album art, a seek bar and playback controls. Moving away folds them back into the top bar."><br>
  <sub>RippleBar's renderer with a simulated desktop and pointer. The interface is primarily in Simplified Chinese.</sub>
</p>

**Ubuntu 24.04 LTS · GNOME Shell 46 · Wayland**

A song comes on while you’re working. Glance at the cover beside the clock, hover to see the track, then skip ahead without switching windows. Move away and the controls fold back into the top bar. Left-click the time and your usual GNOME calendar opens.

## Quick start

Download the source from **Code → Download ZIP** or clone the repository. Open a terminal in the folder containing `Cargo.toml`. You’ll need **Rust 1.85+**, Cargo and the GTK 4 runtime on an Ubuntu GNOME desktop.

**Try it before installing.** This opens a standalone player with sample data. It leaves your GNOME extensions alone. Press <kbd>Ctrl</kbd> + <kbd>C</kbd> in the terminal to quit.

```bash
cargo run --release --locked --offline -- --standalone-demo
```

**Put it in the top bar.** Install for your user, then log out and back into a Wayland session so GNOME can discover the extension.

```bash
bash scripts/install.sh
```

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

Found a bug? Open an issue with your GNOME version, monitor layout and steps to reproduce. Please keep private messages out of screenshots.
