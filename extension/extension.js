import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import {Extension, InjectionManager} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Urgency} from 'resource:///org/gnome/shell/ui/messageTray.js';
import {getMixerControl} from 'resource:///org/gnome/shell/ui/status/volume.js';
import {Banners} from './banners.js';
import {SystemEvents} from './system.js';
import {defaults, loadConfig, packet, selectMonitor, watchConfig} from './config.js';
import {Clock} from './clock.js';
import {translator} from './i18n.js';

const APP = 'io.github.island.Notch';
const IFACE = 'io.github.island.Bridge';
const PATH = '/io/github/island/Bridge';

export default class Island extends Extension {
    enable() {
        if (!Meta.is_wayland_compositor())
            throw new Error('Island requires GNOME 46 on Wayland');

        this._signals = [];
        this._settings = defaults;
        this._injections = new InjectionManager();
        this._events = new SystemEvents(
            () => this._owner && this._allowed() && !Main.messageTray.visible,
            (name, payload) => {
                if (this._owner)
                    this._bus.emit_signal(this._owner, PATH, IFACE, name, payload);
            });
        this._banners = new Banners(Main.messageTray, Urgency.CRITICAL, global.stage,
            state => this._bus.emit_signal(this._owner, PATH, IFACE, 'State', state));
        this._previous = global.display.focus_window;
        this._bus = Gio.DBus.session;
        this._overview = Main.overview.visible;
        this._clock = new Clock((name, payload) => {
            if (this._owner)
                this._bus.emit_signal(this._owner, PATH, IFACE, name, payload);
        }, () => this._position(false), () => this._sync());
        this._connect(global.window_manager, 'map', (_, actor) => this._attach(actor.meta_window));
        this._connect(global.display, 'notify::focus-window', () => this._focus());
        this._connect(global.display, 'in-fullscreen-changed', () => this._sync());
        this._connect(Main.layoutManager, 'monitors-changed', () => this._applyConfig(this._settings));
        this._connect(Main.layoutManager.panelBox, 'notify::height', () => this._position());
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
            this._applyConfig(this._settings);
            this._unwatch = watchConfig(settings => this._applyConfig(settings));
            this._connect(global.display, 'accelerator-activated', (_, action) => {
                if (action === this._shortcut && this._owner && this._allowed())
                    this._bus.emit_signal(this._owner, PATH, IFACE, 'ToggleTools', new GLib.Variant('()', []));
            });
            const manager = Main.osdWindowManager;
            this._injections.overrideMethod(manager, 'show', original => (...params) => {
                const [monitor, icon, , level] = params;
                const native = () => original.apply(manager, params);
                if (!this._settings.levels || (monitor !== -1 && monitor !== this._monitor()?.index))
                    return native();
                return this._events.showLevel(icon, level, native);
            });
            this._events.watchAudio(getMixerControl());
            this._events.watchBattery();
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

    _applyConfig(settings) {
        settings = {...settings, translate: translator(settings.language)};
        this._settings = settings;
        this._banners.settings = settings;
        this._events.devices = settings.devices;
        if (settings.shortcut && !this._shortcut) {
            this._shortcut = global.display.grab_accelerator('<Super><Shift>i', Meta.KeyBindingFlags.NONE);
            if (this._shortcut)
                Main.wm.allowKeybinding(Meta.external_binding_name_for_action(this._shortcut), Shell.ActionMode.NORMAL);
            else
                console.warn('Island: Super+Shift+I is unavailable');
        } else if (!settings.shortcut) {
            this._releaseShortcut();
        }
        if (this._owner) {
            this._clock.configure(this._monitor()?.index === Main.layoutManager.primaryIndex, settings);
            this._bus.emit_signal(this._owner, PATH, IFACE, 'Configure', packet(settings, this._clock.enabled));
            this._position();
        }
    }

    _releaseShortcut() {
        if (!this._shortcut)
            return;
        Main.wm.allowKeybinding(Meta.external_binding_name_for_action(this._shortcut), Shell.ActionMode.NONE);
        global.display.ungrab_accelerator(this._shortcut);
        this._shortcut = 0;
    }

    _monitor() {
        return selectMonitor(Main.layoutManager.monitors, Main.layoutManager.primaryMonitor,
            this._settings.connector, name => global.backend.get_monitor_manager().get_monitor_for_connector(name));
    }

    _attach(win) {
        if (!win || !this._process || this._window || !this._client.owns_window(win))
            return;

        const id = win.get_gtk_application_id() ?? win.get_wm_class();
        if (id !== APP)
            return;
        this._window = win;
        this._unmanaged = win.connect('unmanaged', () => this._detach());
        this._size = win.connect('size-changed', () => this._position());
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
                    this._applyConfig(this._settings);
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
            const anchor = this._clock.center() ?? m.x + m.width / 2;
            const x = Math.max(m.x, Math.min(m.x + m.width - rect.width, Math.round(anchor - rect.width / 2)));
            const top = m.index === Main.layoutManager.primaryIndex ? Main.layoutManager.panelBox.height : 0;
            if (rect.x !== x || rect.y !== m.y + top)
                win.move_frame(true, x, m.y + top);
        }
        if (sync)
            this._sync();
    }

    _focus() {
        const win = global.display.focus_window;
        if (!win)
            return;
        if (win !== this._window) {
            if (!this._process || !this._client.owns_window(win))
                this._previous = win;
        } else if (this._previous?.get_compositor_private() &&
                   this._previous.showing_on_its_workspace()) {
            this._previous.focus(global.get_current_time());
        }
    }

    _allowed() {
        const m = this._monitor();
        return m && !this._overview && !this._clock.calendarOpen && !Main.sessionMode.isLocked &&
            !Main.sessionMode.isGreeter && !global.display.get_monitor_in_fullscreen(m.index);
    }

    _sync() {
        if (!this._owner)
            return;
        const allowed = this._allowed();
        if (!allowed || Main.messageTray.visible) {
            this._clock.cancel();
            this._events.cancel(true);
        }
        this._banners.sync(allowed);
    }

    _detach() {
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
    }

    disable() {
        this._unwatch?.();
        this._unwatch = null;
        this._releaseShortcut();
        this._injections.clear();
        this._events.destroy();
        if (this._owner)
            this._banners.sync(false);
        this._detach();
        this._clock.destroy();
        for (const [object, id] of this._signals)
            object.disconnect(id);
        this._signals = [];
        this._process?.send_signal(15);
        this._process = null;
        this._client = null;
        this._previous = null;
        this._bus = null;
    }
}
