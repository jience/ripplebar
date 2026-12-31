import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';
import {Desktop} from './desktop.js';
import {Extension, InjectionManager} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {getPointerWatcher} from 'resource:///org/gnome/shell/ui/pointerWatcher.js';
import {Urgency} from 'resource:///org/gnome/shell/ui/messageTray.js';
import {getMixerControl} from 'resource:///org/gnome/shell/ui/status/volume.js';
import {Banners} from './banners.js';
import {SystemEvents} from './system.js';
import {dashboardWidgets, defaults, displaySettings, effectiveTheme, loadConfig, nextWeatherCity,
    packet, saveConfig, selectMonitor, watchConfig} from './config.js';
import {Clock} from './clock.js';
import {Guidance} from './guidance.js';
import {exportSession} from './session.js';
import {translator} from './i18n.js';

const APP = 'io.github.island.Notch';
const IFACE = 'io.github.island.Bridge';
const PATH = '/io/github/island/Bridge';
const buttonMask = Clutter.ModifierType.BUTTON1_MASK | Clutter.ModifierType.BUTTON2_MASK |
    Clutter.ModifierType.BUTTON3_MASK | Clutter.ModifierType.BUTTON4_MASK | Clutter.ModifierType.BUTTON5_MASK;

// Match Panel::key() and preserve Dashboard::configure's stable order for ties.
const dashboardRanks = new Map(Object.keys(dashboardWidgets).map(field =>
    [field.slice('dashboard'.length).toLowerCase(), field]));

function dashboardEnabled(settings, keys) {
    return Number.isFinite(settings?.dashboardRank) && settings.dashboardRank > 0 &&
        typeof settings.dashboardSmart === 'boolean' &&
        typeof settings.dashboardLayout === 'string' && typeof settings.dashboardFeatured === 'string' &&
        [...dashboardRanks.values()].every(field => Number.isInteger(settings[field]) &&
            settings[field] >= 0 && settings[field] <= dashboardRanks.size) &&
        keys.every(key => dashboardRanks.has(key) && settings[dashboardRanks.get(key)] > 0 &&
            Number.isFinite(settings[key + 'Rank']) && settings[key + 'Rank'] > 0);
}

function dashboardOrder(settings, keys) {
    // Rust only knows about cards with data. Replace their slots in the user's
    // complete order, leaving hidden widgets off and absent cards in place.
    const enabled = [...dashboardRanks.values()].filter(field => settings[field] > 0)
        .sort((a, b) => settings[a] - settings[b]);
    const requested = keys.map(key => dashboardRanks.get(key));
    let next = 0;
    const order = enabled.map(field => requested.includes(field) ? requested[next++] : field);
    const changes = {dashboardSmart: false, dashboardFeatured: 'auto'};
    for (const field of dashboardRanks.values())
        changes[field] = order.indexOf(field) + 1;
    return changes;
}

// PointerWatcher reports motion only. A one-shot timer rechecks the live pointer
// after dwell, including buttons pressed since the last motion sample.
class TopEdge {
    constructor(monitor, settings, allowed, send) {
        this.monitor = monitor;
        this.center = monitor.x + monitor.width / 2;
        this.width = Math.min(settings.edgeWidth, monitor.width);
        this.delay = settings.edgeDelay;
        this.glow = settings.animate && !settings.lightMotion && settings.magnet !== 'off' &&
            St.Settings.get().enable_animations;
        this.allowed = allowed;
        this.send = send;
    }

    _clearWait() {
        if (this.timer)
            GLib.source_remove(this.timer);
        this.timer = 0;
        this.hint?.destroy();
        this.hint = null;
    }

    cancel() {
        this._clearWait();
        // Leaving the strip can hand the temporary panel to GTK. A monitor
        // change or privacy transition must still end that session.
        if (this.sent)
            this.send('cancel');
        this.sent = this.inside = false;
    }

    sample(elapsed = false) {
        const [x, y] = global.get_pointer();
        this.move(x, y, elapsed);
    }

    move(x, y, elapsed = false) {
        const dx = x - this.center;
        if (y < this.monitor.y || y >= this.monitor.y + 3 || dx < -this.width / 2 || dx >= this.width / 2) {
            if (this.timer || elapsed)
                this._clearWait();
            if (this.inside)
                this.send('leave');
            this.inside = this.blocked = false;
            return;
        }
        if (this.blocked || this.inside)
            return;
        if (!this.allowed() || (global.get_pointer()[2] & buttonMask)) {
            this._clearWait();
            this.blocked = true;
            return;
        }
        if ((this.timer || elapsed) && Math.abs(x - this.startX) <= 14) {
            if (elapsed) {
                this._clearWait();
                this.inside = this.sent = true;
                this.send('enter', String(dx));
            }
            return;
        }
        this._clearWait();
        this.startX = x;
        this.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, this.delay, () => {
            this.timer = 0;
            this.sample(true);
            return GLib.SOURCE_REMOVE;
        });
        if (this.glow) {
            this.hint = new St.Widget({reactive: false, opacity: 45, scale_x: 0.12,
                style: 'background-color: #80efda; border-radius: 2px; box-shadow: 0px 1px 10px 1px rgba(104,234,255,0.48);'});
            this.hint.set_size(this.width, 3);
            this.hint.set_position(this.center - this.width / 2, this.monitor.y);
            this.hint.set_pivot_point(0.5 + dx / this.width, 0);
            Main.uiGroup.add_child(this.hint);
            this.hint.ease({scale_x: 1, opacity: 215, duration: this.delay, mode: Clutter.AnimationMode.EASE_OUT_QUAD});
        }
    }
}

export default class Island extends Extension {
    enable() {
        if (!Meta.is_wayland_compositor())
            throw new Error('RippleBar requires a GNOME Wayland session');

        this._signals = [];
        this._usageJobs = new Map();
        this._settings = defaults;
        this._injections = new InjectionManager();
        this._events = new SystemEvents(
            () => this._owner && this._allowed() && !Main.messageTray.visible,
            (name, payload) => {
                if (this._owner)
                    this._bus.emit_signal(this._owner, PATH, IFACE, name, payload);
            });
        this._banners = new Banners(Main.messageTray, Urgency.CRITICAL, global.stage,
            (state, details) => this._sendBanner(state, details));
        this._banners.onChat = (client,serial) => this._sendDesktop('chat-unread', client, String(serial));
        this._previous = global.display.focus_window;
        this._bus = Gio.DBus.session;
        this._sharing = new Map();
        this._keyboard = false;
        const controller = global.backend.get_remote_access_controller?.();
        if (controller) {
            this._connect(controller, 'new-handle', (_, handle) => {
                const id = handle.connect('stopped', () => {
                    handle.disconnect(id);
                    this._sharing.delete(handle);
                    this._privacy();
                    this._sync();
                });
                this._sharing.set(handle, id);
                this._privacy();
                this._sync();
            });
        }
        this._overview = Main.overview.visible;
        this._guidance = new Guidance(state => this._sendDesktop('guide', state));
        this._clock = new Clock((name, payload) => {
            if (this._owner)
                this._bus.emit_signal(this._owner, PATH, IFACE, name, payload);
        }, () => this._position(false), () => this._sync(), gesture => this._summonPrimary(gesture));
        this._connect(global.window_manager, 'map', (_, actor) => this._attach(actor.meta_window));
        this._connect(global.display, 'notify::focus-window', () => this._focus());
        this._connect(global.display, 'window-entered-monitor', (_display, _index, win) => {
            if (win === global.display.focus_window)
                this._followWindow(win);
        });
        this._connect(global.display, 'in-fullscreen-changed', () => this._sync());
        this._connect(St.Settings.get(), 'notify::enable-animations', () => {
            this._resetEdge();
            this._watchPointer();
        });
        this._connect(global.display, 'grab-op-begin', () => {
            this._grabbing = true;
            this._cancelFollow();
            this._edge?.sample();
        });
        this._connect(global.display, 'grab-op-end', () => {
            this._grabbing = false;
            this._resumeFollow();
        });
        this._interface = new Gio.Settings({schema_id: 'org.gnome.desktop.interface'});
        this._connect(this._interface, 'changed::color-scheme', () => {
            if (this._baseSettings?.followSystem)
                this._applyConfig(this._baseSettings);
        });
        this._connect(Main.layoutManager, 'monitors-changed', () => this._applyConfig(this._baseSettings ?? this._settings, true));
        this._connect(Main.layoutManager.panelBox, 'notify::height', () => {
            this._sendConfig();
            this._position(false);
            this._syncSession();
        });
        this._connect(Main.overview, 'showing', () => {
            this._overview = true;
            this._sync();
        });
        this._connect(Main.overview, 'hidden', () => {
            this._overview = false;
            this._sync();
        });
        this._connect(Main.sessionMode, 'updated', () => this._sync());
        this._connect(Main.messageTray, 'notify::visible', () => this._sync());

        // Meta owns the dedicated Wayland connection. Only our own client's
        // window can be hidden from the task switcher or receive banner text.
        const launcher = new Gio.SubprocessLauncher({flags: Gio.SubprocessFlags.NONE});
        try {
            const local = this.path + '/island';
            const program = GLib.file_test(local, GLib.FileTest.IS_EXECUTABLE) ? local : '/usr/bin/island';
            const args = [program];
            try {
                this._settings = loadConfig();
            } catch (e) {
                console.warn('Island config: ' + e.message);
            }
            if (!this._settings.online)
                args.push('--offline');
            try {
                this._session = exportSession(this._bus, () => this._sessionState(), action => {
                    this._syncSession();
                    return this._guidance.show(action);
                });
            } catch (e) {
                console.warn('RippleBar: preferences status unavailable: ' + e.message);
            }
            this._applyConfig(this._settings);
            this._unwatch = watchConfig(settings => this._applyConfig(settings));
            this._connect(global.display, 'accelerator-activated', (_, action) => {
                if (this._shortcut && action === this._shortcut && this._owner)
                    this._activateShortcut();
            });
            const manager = Main.osdWindowManager;
            this._injections.overrideMethod(manager, 'show', original => (...params) => {
                const [monitor, icon, , level] = params;
                const native = () => original.apply(manager, params);
                if (!this._settings.levels || (monitor !== -1 && monitor !== this._monitor()?.index))
                    return native();
                return this._events.showLevel(icon, level, native);
            });
            const mixer = getMixerControl();
            this._events.watchAudio(mixer);
            this._connect(mixer, 'default-sink-changed', () => this._sendDesktop('audio-output'));
            this._events.watchBattery();
            // Inspect selection types only, and check the drop target during file drags.
            this._connect(global.display.get_selection(), 'owner-changed', (selection, type, owner) => {
                if (type !== Meta.SelectionType.SELECTION_DND)
                    return;
                this._dragging = !!owner;
                if (owner) {
                    this._cancelFollow();
                    this._edge?.sample();
                } else {
                    this._resumeFollow();
                }
                this._stopDrag();
                if (!owner || !this._settings.dragWake ||
                    !selection.get_mimetypes(type)?.includes('text/uri-list'))
                    return;
                this._dragTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 65, () => {
                    const [x, y] = global.get_pointer();
                    const m = this._monitor();
                    if (m && this._allowed() && Math.abs(x - this._anchor(m)) < 142 &&
                        y >= m.y && y < m.y + (m.index === Main.layoutManager.primaryIndex ? Main.layoutManager.panelBox.height : 0) + 12) {
                        this._sendDesktop('files');
                        this._dragTimer = 0;
                        return GLib.SOURCE_REMOVE;
                    }
                    return GLib.SOURCE_CONTINUE;
                });
            });
            launcher.setenv('GDK_BACKEND', 'wayland', true);
            this._client = Meta.WaylandClient.new(global.context, launcher);
            this._process = this._client.spawnv(global.display, args);
            this._process.wait_async(null, (proc, res) => {
                proc.wait_finish(res);
                if (proc !== this._process)
                    return;
                this._process = null;
                this._detach();
            });
        } catch (e) {
            this.disable();
            throw e;
        } finally {
            launcher.close();
        }
    }

    _connect(object, signal, fn) {
        this._signals.push([object, object.connect(signal, fn)]);
    }

    _sendDesktop(kind, id = '', data = '') {
        if (this._owner)
            this._bus.emit_signal(this._owner, PATH, IFACE, 'Desktop',
                new GLib.Variant('(sss)', [kind, id, data]));
    }

    _sendBanner(state, {serial, client, history}) {
        if (!this._owner)
            return;
        const permitted = this._settings.banners !== false && !this._banners.sharing;
        if (permitted && history && this._settings.history)
            this._sendDesktop('notice-app', history.app, history.text);
        this._bus.emit_signal(this._owner, PATH, IFACE, 'State', state);
        // Associate every new render serial, even when the note was already
        // recorded. Only the first successful paint marks it unread.
        if (permitted && client)
            this._sendDesktop('chat-source', client, String(serial));
    }

    _stopDrag() {
        if (this._dragTimer)
            GLib.source_remove(this._dragTimer);
        this._dragTimer = 0;
    }

    _clearGlass() {
        if (this._glassRestacked)
            global.display.disconnect(this._glassRestacked);
        this._glassRestacked = 0;
        this._blur?.destroy();
    }

    _glass(size) {
        const [w, h, radius, pad] = size.split(',').map(Number);
        const liquid = this._settings.theme === 'liquid';
        const blur = liquid ? Math.min(48, Math.max(0, this._settings.liquidBlur ?? 22)) : 24;
        if (!this._window || !this._allowed() || (!liquid && this._settings.theme !== 'glass') || !blur ||
            !(w >= 120 && w <= 832 && h > 40 && h <= 384)) {
            this._clearGlass();
            return;
        }
        // Mutter restacks windows independently of our backdrop. Keep watching while
        // glass is requested, even if the window temporarily leaves its parent.
        if (!this._glassRestacked) {
            this._glassRestacked = global.display.connect('restacked', () => {
                if (!this._blur || this._window.get_compositor_private()?.get_previous_sibling() !== this._blur)
                    this._glass(this._glassSize);
            });
        }
        const actor = this._window.get_compositor_private();
        const parent = actor?.get_parent();
        if (this._blur && this._blur.get_parent() !== parent)
            this._blur.destroy();
        if (!parent)
            return;
        if (!this._blur) {
            const backdrop = new St.Widget({reactive: false});
            this._blurEffect = new Shell.BlurEffect({mode: Shell.BlurMode.BACKGROUND});
            backdrop.add_effect(this._blurEffect);
            parent.insert_child_below(backdrop, actor);
            this._blur = backdrop;
            backdrop.connect('destroy', () => {
                this._blur = null;
                this._blurEffect = null;
            });
        } else if (actor.get_previous_sibling() !== this._blur) {
            parent.set_child_below_sibling(this._blur, actor);
        }
        this._blurEffect.radius = blur;
        this._blurEffect.brightness = !liquid ? 0.74 :
            this._settings.liquidTone === 'airy' ? 0.92 : this._settings.liquidTone === 'ink' ? 0.48 : 0.72;
        const rect = this._window.get_frame_rect();
        // The native outline supplies the safe inset for the current animation
        // frame. Older clients only send a radius and use a two-pixel bottom gap.
        const fitted = Number.isInteger(pad) && pad > 0 && pad < Math.min(w / 2, h);
        const inset = fitted ? pad : Number.isFinite(radius) ? Math.max(0, Math.min(64, radius)) :
            Math.ceil(this._settings.radius * this._settings.scale);
        this._blur.set_position(rect.x + Math.round((rect.width - w) / 2) + inset, rect.y);
        this._blur.set_size(Math.max(1, w - 2 * inset), h - (fitted ? pad : 2));
    }

    _privacy() {
        const sharing = this._sharing.size > 0 && this._settings.sharePrivacy;
        this._banners.sharing = sharing;
        if (!this._desktop)
            return;
        const locked = Main.sessionMode.isLocked || Main.sessionMode.isGreeter;
        const suspended = locked || this._sharing.size > 0;
        if (this._audioSuspended !== suspended) {
            this._audioSuspended = suspended;
            this._sendDesktop('audio-suspended', suspended ? '1' : '0');
        }
        const paused = sharing || locked;
        this._syncUsage(paused);
        if (this._desktop.paused !== paused) {
            // Resuming can immediately deliver a cached forecast.
            this._sendDesktop('sharing', sharing ? '1' : '0');
            this._desktop.pause(paused);
        }
        if (locked)
            this._sendDesktop('lock');
    }

    _syncUsage(paused) {
        // CLI hooks are event driven. Only the two network sources need a timer.
        const settings = this._settings;
        for (const [name, source] of [['ChatGPT', 'codex'], ['DeepSeek', 'deepseek']]) {
            const enabled = !paused && settings.aiRank > 0 && settings[name + 'Enabled'] &&
                settings[name + 'Auto'] && !settings[name + 'Manual'];
            const job = this._usageJobs.get(name);
            if (job && !enabled) {
                GLib.source_remove(job.timer);
                job.child?.send_signal(15);
                this._usageJobs.delete(name);
            } else if (!job && enabled) {
                const state = {child: null};
                const query = () => {
                    if (state.child)
                        return GLib.SOURCE_CONTINUE;
                    try {
                        const local = this.path + '/island-usage';
                        const exe = GLib.file_test(local, GLib.FileTest.IS_EXECUTABLE) ? local : '/usr/bin/island-usage';
                        state.child = Gio.Subprocess.new([exe, source, '--auto'],
                            Gio.SubprocessFlags.STDOUT_SILENCE | Gio.SubprocessFlags.STDERR_SILENCE);
                        state.child.wait_async(null, (proc, result) => {
                            try {
                                proc.wait_finish(result);
                            } finally {
                                state.child = null;
                                if (this._usageJobs.get(name) === state && this._owner)
                                    this._sendDesktop('usage-ready');
                            }
                        });
                    } catch (e) {
                        state.child = null;
                    }
                    return GLib.SOURCE_CONTINUE;
                };
                state.query = query;
                state.timer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 300, query);
                this._usageJobs.set(name, state);
                query();
            }
        }
    }

    _startDesktop() {
        const clipboard = St.Clipboard.get_default();
        const appId = () => {
            const win = global.display.focus_window;
            return win ? Shell.WindowTracker.get_default().get_window_app(win)?.get_id() ??
                win.get_gtk_application_id() ?? win.get_wm_class() : '';
        };
        this._desktop = new Desktop((...args) => this._sendDesktop(...args), () => this._allowed(), {
            appSystem: Shell.AppSystem.get_default(), favorites: global.settings,
            saveLauncher: value => saveConfig({launcherApps: value}),
            selection: global.display.get_selection?.(), selectionType: St.ClipboardType.CLIPBOARD,
            clipboard, appId, mixer: getMixerControl(), calendar: () => Main.panel.statusArea.dateMenu.menu.open(),
            canAlert: () => new Gio.Settings({schema_id: 'org.gnome.desktop.notifications'}).get_boolean('show-banners'),
            canShowRain: () => this._settings.banners && !this._settings.privacy &&
                !this._sharing.size && !Main.messageTray.visible,
            open: uri => Gio.AppInfo.launch_default_for_uri_async(uri, global.create_app_launch_context(0, -1),
                null, (_, result) => {
                    try {
                        Gio.AppInfo.launch_default_for_uri_finish(result);
                    } catch {
                        console.warn('RippleBar: unable to open item');
                    }
                }),
        });
    }

    _saveDashboard(action, arg) {
        if (!this._owner || !this._desktop || this._desktop.paused || this._banners?.sharing ||
            (this._desktop.panel && this._desktop.panel !== 'dashboard') ||
            (this._settings?.sharePrivacy && this._sharing?.size) || !this._allowed() || Main.messageTray.visible ||
            typeof arg !== 'string' || !arg || arg.length > 64)
            return;
        const order = action === 'order';
        const keys = order ? arg.split(',') : arg === 'auto' ? [] : [arg];
        if (order && (keys.length < 2 || keys.length > dashboardRanks.size || new Set(keys).size !== keys.length))
            return;
        if (!dashboardEnabled(this._settings, keys))
            return;
        try {
            // Preferences may have changed while the user was dragging.
            let settings = loadConfig();
            if (!dashboardEnabled(settings, keys))
                return;
            const changes = order ? dashboardOrder(settings, keys) :
                {dashboardLayout: 'auto', dashboardFeatured: arg};
            const matches = () => Object.entries(changes).every(([key, value]) => settings[key] === value);
            if (!matches()) {
                saveConfig(changes);
                settings = loadConfig();
            }
            // Send Configure before the acknowledgment so the keyboard cursor
            // can follow its card even when that card moves to a different page.
            this._applyConfig(settings);
            this._sendDesktop('dashboard-saved', matches() ? action : 'error', '');
        } catch {
            this._sendDesktop('dashboard-saved', 'error', '');
        }
    }

    _action(kind, arg) {
        if (kind === 'guide-painted') {
            this._guidance?.activated(arg);
        } else if (kind === 'dashboard-order' || kind === 'dashboard-feature') {
            this._saveDashboard(kind === 'dashboard-order' ? 'order' : 'feature', arg);
        } else if (kind === 'weather-next-city' && this._allowed() && !this._desktop?.paused) {
            try {
                const selection = nextWeatherCity(loadConfig());
                if (selection)
                    saveConfig(selection);
            } catch {
                this._sendDesktop('message', 'RippleBar', this._settings.translate('保存失败，请检查配置文件权限'));
            }
        } else if (kind === 'refresh-usage') {
            if (this._allowed()) {
                for (const job of this._usageJobs.values())
                    job.query();
            }
        } else if (kind === 'unread') {
            this._clock.unread(arg);
        } else if (kind === 'art-accent') {
            this._clock.setArtAccent(arg);
        } else if (kind === 'progress') {
            this._clock.progress(this._allowed() ? arg : '');
        } else if (kind === 'glass') {
            this._glassSize = arg;
            this._glass(arg);
        } else if (kind === 'keys') {
            this._keyboard = arg === 'on' && this._allowed();
            if (this._keyboard)
                this._window.focus(global.get_current_time());
            else
                this._focus();
        } else if (kind === 'hover') {
            this._banners.hover(arg === 'on');
        } else if (kind === 'calendar' && this._allowed()) {
            Main.panel.statusArea.dateMenu.menu.open();
        } else if ((kind === 'bluetooth' || kind === 'sound-settings') && this._allowed()) {
            Gio.Subprocess.new(['gnome-control-center', kind === 'bluetooth' ? kind : 'sound'],
                Gio.SubprocessFlags.NONE);
        } else if (kind === 'sound' && this._allowed()) {
            global.display.get_sound_player()?.play_from_theme('complete', 'RippleBar', null);
        } else {
            this._desktop?.command(kind, arg);
        }
    }

    _applyConfig(settings, force = false) {
        const old = this._settings;
        this._baseSettings = settings;
        settings = {...settings, translate: translator(settings.language),
            theme: effectiveTheme(settings, this._interface.get_string('color-scheme'))};
        const changed = (...keys) => force || keys.some(key => old[key] !== settings[key]);
        this._settings = settings;
        this._banners.settings = settings;
        this._events.devices = settings.devices;
        this._setShortcut(settings.shortcut ? settings.shortcutKey : '');
        if (this._owner) {
            if (changed('connector', 'followMode', 'edgeHover', 'edgeDelay', 'edgeWidth', 'magnet', 'animate', 'lightMotion'))
                this._resetEdge();
            if (changed('followMode', 'connector')) {
                this._cancelFollow();
                const mode = settings.followMode;
                this._followed = mode === 'pointer' ? this._underPointer(...global.get_pointer()) :
                    mode === 'window' ? this._windowMonitor(global.display.focus_window) : null;
            } else if (changed('followDelay') && this._candidate) {
                this._cancelFollow();
                this._resumeFollow();
            }
            this._clock.configure(this._monitor()?.index === Main.layoutManager.primaryIndex, settings);
            this._sendConfig();
            if (changed('launcherApps', 'launcherRank', 'clipboard', 'clipExclude', 'clipMinutes', 'progress', 'screenshots', 'screenshotDir',
                'calendar', 'calendarFile', 'bluetooth', 'focusQuiet', 'language',
                'weatherEnabled', 'weatherCity', 'weatherLocation', 'weatherRank', 'weatherRain',
                'weatherRainThreshold', 'weatherAir'))
                this._desktop?.configure(settings);
            this._privacy();
            if (changed('connector', 'followMode', 'layout', 'privacy', 'banners', 'blockApps', 'sharePrivacy', 'history'))
                this._position();
            else if (changed('magnet', 'clockHover', 'animate', 'lightMotion', 'edgeHover', 'edgeDelay', 'edgeWidth'))
                this._watchPointer();
            if (changed('theme', 'liquidTone', 'liquidBlur') && this._glassSize)
                this._glass(this._glassSize);
        }
        this._syncSession();
    }

    _sessionState() {
        const monitor = this._monitor();
        const primary = Main.layoutManager.primaryMonitor;
        const geometry = m => m ? {index: m.index, x: m.x, y: m.y, width: m.width, height: m.height} : null;
        const {followMode, connector, shortcut, shortcutKey} = this._settings;
        const ready = !!(this._owner && this._window && monitor);
        let reason = 'ready';
        if (Main.sessionMode.isLocked || Main.sessionMode.isGreeter)
            reason = 'locked';
        else if (this._sharing.size)
            reason = 'sharing';
        else if (!ready)
            reason = 'starting';
        else if (this._overview)
            reason = 'overview';
        else if (this._clock.calendarOpen)
            reason = 'calendar';
        else if (global.display.get_monitor_in_fullscreen(monitor.index))
            reason = 'fullscreen';
        else if (Main.messageTray.visible)
            reason = 'banner';
        const anchored = followMode === 'fixed' || followMode === 'summon' && !this._followed;
        const selected = anchored && connector
            ? global.backend.get_monitor_manager().get_monitor_for_connector(connector) : null;
        const fallback = selected !== null && !Main.layoutManager.monitors.some(m => m.index === selected);
        return {
            ready, allowed: reason === 'ready', reason, primary: geometry(primary), monitor: geometry(monitor),
            fallback, connector, followMode, shortcutKey,
            shortcut: !shortcut ? 'disabled' : this._shortcut ? 'active' : 'conflict',
        };
    }

    _syncSession() {
        if (!this._guidance)
            return;
        const state = this._sessionState();
        const m = state.monitor;
        this._guidance.sync(state, this._settings,
            m && this._anchor(m),
            m && m.y + (m.index === Main.layoutManager.primaryIndex ? Main.layoutManager.panelBox.height : 0),
            this._window?.get_frame_rect().height ?? 0);
        this._session?.changed(state);
    }

    _sendConfig() {
        if (!this._owner)
            return;
        const m = this._monitor();
        const top = m?.index === Main.layoutManager.primaryIndex ? Main.layoutManager.panelBox.height : 0;
        const settings = displaySettings(this._settings, m, top,
            name => global.backend.get_monitor_manager().get_monitor_for_connector(name));
        const next = packet(settings, this._clock.enabled);
        if (this._lastConfig?.equal(next))
            return;
        this._bus.emit_signal(this._owner, PATH, IFACE, 'Configure', next);
        this._lastConfig = next;
    }

    _setShortcut(key) {
        if (this._shortcutKey === key)
            return;
        this._releaseShortcut();
        if (!key)
            return;
        this._shortcutKey = key;
        try {
            this._shortcut = global.display.grab_accelerator(key, Meta.KeyBindingFlags.NONE);
            if (this._shortcut)
                Main.wm.allowKeybinding(Meta.external_binding_name_for_action(this._shortcut), Shell.ActionMode.NORMAL);
        } catch {
            if (this._shortcut)
                global.display.ungrab_accelerator(this._shortcut);
            this._shortcut = 0;
        }
    }

    _releaseShortcut() {
        this._shortcutKey = '';
        if (!this._shortcut)
            return;
        Main.wm.allowKeybinding(Meta.external_binding_name_for_action(this._shortcut), Shell.ActionMode.NONE);
        global.display.ungrab_accelerator(this._shortcut);
        this._shortcut = 0;
    }

    _monitor() {
        if (this._followed && Main.layoutManager.monitors.includes(this._followed))
            return this._followed;
        return selectMonitor(Main.layoutManager.monitors, Main.layoutManager.primaryMonitor,
            this._settings.connector, name => global.backend.get_monitor_manager().get_monitor_for_connector(name));
    }

    _underPointer(x, y) {
        return Main.layoutManager.monitors.find(m => x >= m.x && x < m.x + m.width &&
            y >= m.y && y < m.y + m.height);
    }

    _anchor(m) {
        // The date label can still have its old allocation on a topology change.
        const x = m.index === Main.layoutManager.primaryIndex ? this._clock.center() : null;
        return Number.isFinite(x) && x >= m.x && x < m.x + m.width ? x : m.x + m.width / 2;
    }

    _canSummon(m) {
        return this._settings.followMode === 'summon' && !!this._owner &&
            !!m && Main.layoutManager.monitors.includes(m) && this._allowed(m) &&
            !this._dragging && !this._grabbing && !this._banners.sharing &&
            !Main.messageTray.visible && !Main.panel?.statusArea?.dateMenu?.menu?.isOpen;
    }

    _summonPrimary(gesture) {
        const primary = Main.layoutManager.primaryMonitor;
        if (!this._canSummon(primary) || this._monitor() === primary ||
            (gesture === 'hover' && this._desktop?.panel))
            return false;
        this._moveTo(primary);
        if (gesture === 'toggle')
            this._sendDesktop('summon', 'clock');
        return true;
    }

    _activateShortcut() {
        if (this._settings.followMode === 'summon') {
            const [x, y, buttons] = global.get_pointer();
            const target = this._underPointer(x, y);
            if (target && target !== this._monitor()) {
                if (this._canSummon(target) && !(buttons & buttonMask)) {
                    this._moveTo(target);
                    this._sendDesktop('summon', 'keys');
                }
                return;
            }
        }
        if (this._allowed())
            this._sendDesktop('keys');
    }

    _windowMonitor(win) {
        if (!win || win === this._window || this._client?.owns_window(win))
            return null;
        const index = win.get_monitor();
        return Main.layoutManager.monitors.find(m => m.index === index) ?? null;
    }

    _followWindow(win) {
        if (this._owner && this._settings.followMode === 'window' && !this._grabbing && !this._dragging)
            this._moveTo(this._windowMonitor(win));
    }

    _resumeFollow() {
        if (!this._owner || this._dragging || this._grabbing || this._overview ||
            Main.sessionMode.isLocked || Main.sessionMode.isGreeter)
            return;
        if (this._settings.followMode === 'pointer')
            this._pointer(...global.get_pointer());
        else if (this._settings.followMode === 'window')
            this._followWindow(global.display.focus_window);
        else if (this._settings.followMode === 'summon')
            this._watchPointer();
    }

    _moveTo(m) {
        if (!m || !Main.layoutManager.monitors.includes(m) || m === this._monitor())
            return;
        const allowed = this._allowed();
        this._followed = m;
        this._clock.configure(m.index === Main.layoutManager.primaryIndex, this._settings);
        this._sendConfig();
        this._position(false);
        // Re-sending banner state while moving would restart the active notification.
        if (allowed !== this._allowed())
            this._sync();
        else {
            this._watchPointer();
            this._syncSession();
        }
    }

    _cancelFollow() {
        if (this._followDelay)
            GLib.source_remove(this._followDelay);
        this._followDelay = 0;
        this._candidate = null;
    }

    _resetEdge() {
        this._edge?.cancel();
        this._edge = null;
    }

    // A single dwell timer serves all secondary displays. In summon mode it
    // belongs to the display under the pointer, not necessarily the current one.
    _trackEdge(x, y) {
        let target = null;
        if (this._settings.edgeHover && !Main.messageTray.visible && !this._banners.sharing) {
            const m = this._settings.followMode === 'summon' ? this._underPointer(x, y) : this._monitor();
            if (m && m.index !== Main.layoutManager.primaryIndex && this._allowed(m))
                target = m;
        }
        if ((this._edge?.monitor ?? null) === target)
            return false;
        this._resetEdge();
        if (target) {
            this._edge = new TopEdge(target, this._settings,
                () => this._owner && !this._grabbing && !this._dragging && !this._desktop?.panel &&
                    !this._banners.sharing && !Main.messageTray.visible && this._allowed(target) &&
                    Main.layoutManager.monitors.includes(target) &&
                    (this._monitor() === target || this._canSummon(target)),
                (event, dx) => {
                    if (event === 'enter' && this._monitor() !== target)
                        this._moveTo(target);
                    const summon = event === 'enter' && this._settings.followMode === 'summon';
                    this._sendDesktop('edge', summon ? 'summon' : event, dx);
                });
        }
        return true;
    }

    _canFollowPointer() {
        return !!this._owner && this._settings.followMode === 'pointer' &&
            !this._overview && !Main.sessionMode.isLocked && !Main.sessionMode.isGreeter &&
            !this._grabbing && !this._dragging && !(global.get_pointer()[2] & buttonMask);
    }

    _pointer(x, y) {
        if (this._settings.followMode === 'pointer') {
            const target = this._canFollowPointer() && this._underPointer(x, y);
            if (target !== this._candidate) {
                this._cancelFollow();
                if (target && target !== this._monitor()) {
                    this._candidate = target;
                    const delay = this._settings.followDelay ?? 185;
                    this._followDelay = GLib.timeout_add(GLib.PRIORITY_DEFAULT, delay, () => {
                        this._candidate = null;
                        this._followDelay = 0;
                        if (this._canFollowPointer() && this._underPointer(...global.get_pointer()) === target)
                            this._moveTo(target);
                        return GLib.SOURCE_REMOVE;
                    });
                }
            }
        }
        this._clock.approach(x, y);
        if (this._settings.followMode === 'summon')
            this._trackEdge(x, y);
        this._edge?.move(x, y);
    }

    _watchPointer() {
        if (!this._owner)
            return;
        const active = !this._overview && !Main.sessionMode.isLocked && !Main.sessionMode.isGreeter;
        const visible = this._allowed() && !Main.messageTray.visible && !this._banners.sharing;
        this._clock.visible(visible || this._canSummon(Main.layoutManager.primaryMonitor));
        const edgeChanged = this._trackEdge(...global.get_pointer());
        const otherEdges = this._settings.followMode === 'summon' && this._settings.edgeHover &&
            Main.layoutManager.monitors.some(m => m.index !== Main.layoutManager.primaryIndex && this._canSummon(m));
        // Shell's shared watcher automatically sleeps while idle. Continue watching
        // across a fullscreen display so moving back to a free screen can reveal us.
        const follow = active && this._settings.followMode === 'pointer' && Main.layoutManager.monitors.length > 1;
        if (!follow)
            this._cancelFollow();
        const interval = this._clock.magnetic || this._edge || otherEdges ? 40 : follow ? 80 : 0;
        if (this._watchInterval === interval) {
            if (edgeChanged)
                this._edge?.sample();
            return;
        }
        this._pointerWatch?.remove();
        this._watchInterval = interval;
        this._pointerWatch = interval ? getPointerWatcher().addWatch(interval, (x, y) => this._pointer(x, y)) : null;
        if (interval)
            this._pointer(...global.get_pointer());
    }

    _attach(win) {
        if (!win || !this._process || this._window || !this._client.owns_window(win))
            return;

        const id = win.get_gtk_application_id() ?? win.get_wm_class();
        if (id !== APP)
            return;
        this._window = win;
        this._unmanaged = win.connect('unmanaged', () => this._detach());
        this._size = win.connect('size-changed', () => this._position(false));
        this._client.hide_from_window_list(win);
        win.stick();
        win.make_above();
        this._focus();
        this._position();
        // Bind the well-known application bus name to the process we launched.
        this._bus.call('org.freedesktop.DBus', '/org/freedesktop/DBus',
            'org.freedesktop.DBus', 'GetNameOwner', new GLib.Variant('(s)', [APP]),
            new GLib.VariantType('(s)'), Gio.DBusCallFlags.NONE, 1500, null, (bus, result) => {
                try {
                    const [owner] = bus.call_finish(result).deepUnpack();
                    if (win !== this._window)
                        return;
                    this._verify(win, owner);
                } catch (e) {
                    console.warn('Island bus name: ' + e.message);
                }
            });
    }

    _verify(win, owner) {
        this._bus.call('org.freedesktop.DBus', '/org/freedesktop/DBus',
            'org.freedesktop.DBus', 'GetConnectionUnixProcessID', new GLib.Variant('(s)', [owner]),
            new GLib.VariantType('(u)'), Gio.DBusCallFlags.NONE, 1500, null, (bus, result) => {
                try {
                    const [pid] = bus.call_finish(result).deepUnpack();
                    if (this._window !== win || pid !== Number(this._process?.get_identifier()))
                        return;
                    this._owner = owner;
                    this._listener = bus.signal_subscribe(owner, IFACE, null, PATH, null,
                        Gio.DBusSignalFlags.NONE, (_bus, _sender, _path, _iface, member, args) => {
                            if (this._owner !== owner)
                                return;
                            if (member === 'Compact' && args.get_type_string() === '(ss)') {
                                this._clock.update(...args.deepUnpack());
                                return;
                            }
                            if (member === 'DesktopAction' && args.get_type_string() === '(ss)') {
                                this._action(...args.deepUnpack());
                                return;
                            }
                            if (!args.is_of_type(new GLib.VariantType('(u)')))
                                return;
                            const [serial] = args.deepUnpack();
                            if (member === 'Preferences' && this._allowed())
                                this.openPreferences();
                            else if (member === 'IndicatorPainted' || member === 'IndicatorDeclined')
                                this._events.reply(member, serial);
                            else
                                this._banners.reply(member, serial);
                        });
                    this._startDesktop();
                    this._applyConfig(this._baseSettings ?? this._settings, true);
                } catch (e) {
                    console.warn('Island handshake: ' + e.message);
                }
            });
    }

    _position(sync = true) {
        const m = this._monitor();
        const win = this._window;
        if (m && win) {
            const rect = win.get_frame_rect();
            const anchor = this._anchor(m);
            // A monitor change can arrive before GTK allocates the smaller surface.
            const x = rect.width > m.width ? Math.round(m.x + (m.width - rect.width) / 2) :
                Math.max(m.x, Math.min(m.x + m.width - rect.width, Math.round(anchor - rect.width / 2)));
            const top = m.index === Main.layoutManager.primaryIndex ? Main.layoutManager.panelBox.height : 0;
            if (rect.x !== x || rect.y !== m.y + top)
                win.move_frame(true, x, m.y + top);
            if (this._glassRestacked)
                this._glass(this._glassSize);
        }
        if (sync)
            this._sync();
    }

    _focus() {
        const win = global.display.focus_window;
        if (!win)
            return;
        if (win !== this._window) {
            if (this._keyboard) {
                this._keyboard = false;
                this._sendDesktop('blur');
            }
            if (!this._process || !this._client.owns_window(win))
                this._previous = win;
            this._followWindow(win);
        } else if (!this._keyboard && this._previous?.get_compositor_private() &&
                   this._previous.showing_on_its_workspace()) {
            this._previous.focus(global.get_current_time());
        }
    }

    _allowed(m = this._monitor()) {
        return m && !this._overview && !this._clock.calendarOpen && !Main.sessionMode.isLocked &&
            !Main.sessionMode.isGreeter && !global.display.get_monitor_in_fullscreen(m.index);
    }

    _sync() {
        if (!this._owner)
            return;
        this._privacy();
        const allowed = this._allowed();
        this._watchPointer();
        if (!allowed || Main.messageTray.visible) {
            this._clearGlass();
            this._clock.progress('');
            this._clock.cancel();
            this._events.cancel(true);
        } else if (this._glassSize) {
            this._glass(this._glassSize);
        }
        this._banners.sync(allowed);
        this._syncSession();
    }

    _detach() {
        this._audioSuspended = undefined;
        this._lastConfig = null;
        this._cancelFollow();
        this._resetEdge();
        this._dragging = this._grabbing = false;
        this._pointerWatch?.remove();
        this._pointerWatch = null;
        this._watchInterval = 0;
        this._followed = null;
        this._clock.unread('');
        this._syncUsage(true);
        this._desktop?.destroy();
        this._glassSize = '';
        this._clearGlass();
        this._stopDrag();
        this._desktop = null;
        this._keyboard = false;
        this._clock.configure(false, this._settings);
        this._events.cancel(true);
        this._banners.restore();
        if (this._listener)
            this._bus.signal_unsubscribe(this._listener);
        this._listener = 0;
        this._owner = null;
        if (this._window) {
            this._window.disconnect(this._unmanaged);
            this._window.disconnect(this._size);
            this._window = null;
        }
        this._syncSession();
    }

    disable() {
        this._stopDrag();
        for (const [handle, id] of this._sharing)
            handle.disconnect(id);
        this._sharing.clear();
        this._unwatch?.();
        this._unwatch = null;
        this._releaseShortcut();
        this._injections.clear();
        this._events.destroy();
        if (this._owner)
            this._banners.sync(false);
        this._detach();
        this._session?.destroy();
        this._session = null;
        this._guidance?.clear();
        this._guidance = null;
        this._clock.destroy();
        for (const [object, id] of this._signals)
            object.disconnect(id);
        this._signals = [];
        this._baseSettings = null;
        this._interface = null;
        this._process?.send_signal(15);
        this._process = null;
        this._client = null;
        this._previous = null;
        this._bus = null;
    }
}
