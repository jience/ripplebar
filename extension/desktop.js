// Desktop integrations use the verified Shell ↔ GTK channel. No clipboard or
// notification content is persisted or broadcast on the session bus.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import {Weather} from './weather.js';

const now = () => Math.floor(GLib.get_real_time() / 1e6);
const normalize = s => String(s ?? '').trim().toLowerCase().replace(/\.desktop$/, '');

const launcherId = /^[a-zA-Z0-9_][a-zA-Z0-9_.+-]*\.desktop$/;
const iconName = /^[a-zA-Z0-9_][a-zA-Z0-9_.+-]*$/;

function appLabel(app, id) {
    const icon = app.get_app_info()?.get_icon();
    let name = id.slice(0, -8);
    if (icon instanceof Gio.ThemedIcon)
        name = icon.get_names().find(n => iconName.test(n)) || name;
    if (icon instanceof Gio.FileIcon)
        name = icon.get_file().get_path() || name;
    const label = String(app.get_name() || '').replace(/[\x00-\x1f\x7f-\x9f]+/g, ' ').trim();
    const title = [...(label || id.slice(0, -8))].slice(0, 64).join('');
    return title + '\n' + (name.length <= 2048 && !/[\x00-\x1f\x7f-\x9f]/.test(name) ? name : '');
}

export function excluded(app, types, extra) {
    const id = normalize(app);
    return !id || /keepass|bitwarden|1password|enpass|protonpass|password|seahorse|passbolt|vaultwarden/.test(id) ||
        extra.split(',').map(normalize).includes(id) ||
        types.some(type => /password|secret|concealed|sensitive|excludeclipboard|x-kde-passwordmanagerhint/i.test(type));
}

function when(field, value) {
    const parts = /^(\d{4})(\d\d)(\d\d)(?:T(\d\d)(\d\d)(\d\d)Z?)?$/.exec(value);
    if (!parts)
        return null;
    const zone = /TZID=([^;]+)/i.exec(field)?.[1];
    const tz = value.endsWith('Z') ? GLib.TimeZone.new_utc() :
        zone ? GLib.TimeZone.new_identifier(zone) : GLib.TimeZone.new_local();
    if (!tz)
        return null;
    try {
        return GLib.DateTime.new(tz, ...parts.slice(1).map(s => Number(s ?? 0)));
    } catch {
        return null;
    }
}

export function agenda(text, at) {
    const entries = [];
    const today = GLib.DateTime.new_from_unix_local(at).format('%Y%m%d');
    let event = null;
    for (const line of text.replace(/\r?\n[ \t]/g, '').split(/\r?\n/)) {
        if (/^BEGIN:V(EVENT|TODO)$/.test(line)) {
            event = {task: line.endsWith('TODO')};
            continue;
        }
        if (!event)
            continue;
        if (/^END:V(EVENT|TODO)$/.test(line)) {
            const date = event.date;
            if (event.title && !event.skip && (event.task && !date ||
                date && date.to_local().format('%Y%m%d') === today)) {
                event.time = date?.to_unix() ?? 0;
                event.label = (event.task ? '□ ' : '') +
                    (date && !event.allDay ? date.to_local().format('%H:%M') + '  ' : '') + event.title;
                entries.push(event);
            }
            event = null;
            continue;
        }
        const index = line.indexOf(':');
        if (index < 0)
            continue;
        const field = line.slice(0, index);
        const value = line.slice(index + 1);
        switch (field.split(';')[0]) {
        case 'DTSTART':
        case 'DUE':
            event.date = when(field, value);
            event.allDay = !value.includes('T');
            break;
        case 'STATUS':
            event.skip = ['CANCELLED', 'COMPLETED'].includes(value);
            break;
        case 'SUMMARY':
            event.title = value.replace(/\\[,;]/g, m => m[1]).replace(/\\n/gi, ' ').slice(0, 160);
            break;
        case 'URL':
        case 'LOCATION':
        case 'DESCRIPTION':
            event.url ??= value.match(/https:\/\/[a-z0-9.-]+(?:\/[^\s\\<>"]*)?/i)?.[0];
            break;
        }
    }
    return entries.sort((a, b) => a.time - b.time).slice(0, 40);
}

export class Desktop {
    constructor(send, allowed, env) {
        this.send = send;
        this.allowed = allowed;
        this.env = env;
        this.weather = new Weather(send, {
            canAlert: () => !this.dead && !this.paused && !this.panel && this.allowed() &&
                this.env.canShowRain?.() && this.env.canAlert(),
        });
        // Wait for the initial lock and screen-sharing state before any request.
        this.weather.pause(true);
        this.clips = new Map();
        this.outputs = new Map();
        this.meetings = new Map();
        this.jobs = new Map();
        this.obex = new Map();
        this.sources = [];
        this.low = new Set();
        this.monitors = [];
        this.launcher = new Map();
        this.appsChanged = env.appSystem?.connect('installed-changed', () => this.refreshLauncher());
        this.favoritesChanged = env.favorites?.connect('changed::favorite-apps', () => {
            if (!this.settings?.launcherApps)
                this.refreshLauncher();
        });
        this.serial = 0;
        this.generation = 0;
        this.timers = new Map();
        this.tick = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 15, () => {
            this.expire();
            this.refreshDevices();
            if (this.settings.calendar && this.lastRead + 60 <= now())
                this.readCalendar();
            return GLib.SOURCE_CONTINUE;
        });
    }

    configure(settings) {
        const prev = this.settings;
        this.settings = settings;
        this.weather.configure(settings);
        if (!prev || prev.launcherApps !== settings.launcherApps || prev.launcherRank !== settings.launcherRank)
            this.refreshLauncher();
        if (!prev || prev.clipboard !== settings.clipboard || prev.clipExclude !== settings.clipExclude) {
            if (this.selection)
                this.env.selection.disconnect(this.selection);
            this.selection = 0;
            this.purge();
            if (settings.clipboard && this.env.selection)
                this.selection = this.env.selection.connect('owner-changed', (_owner, type) => {
                    if (type === this.env.selectionType)
                        this.capture();
                });
        }
        if (!prev || prev.progress !== settings.progress)
            this.watchTransfers();
        if (!prev || ['screenshots', 'screenshotDir', 'progress'].some(key => prev[key] !== settings[key]))
            this.watchFolders();
        if (!prev || prev.calendar !== settings.calendar || prev.calendarFile !== settings.calendarFile)
            this.readCalendar();
        if (!settings.focusQuiet)
            this.quiet(false);
        this.refreshDevices();
    }

    pause(paused) {
        this.paused = paused;
        this.weather.pause(paused);
        if (paused) {
            this.purge();
            this.generation++;
            this.meetings.clear();
            this.send('event-clear', '', '');
        } else {
            this.refreshLauncher();
            this.readCalendar();
            this.refreshDevices();
        }
    }

    forget(id) {
        this.clips.delete(id);
        this.send('forget', id, '');
    }

    expire() {
        for (const [id, item] of this.clips) {
            if (!item.star && now() - item.time >= this.settings.clipMinutes * 60)
                this.forget(id);
        }
    }

    purge() {
        this.serial++;
        this.clips.clear();
        this.send('purge', '', '');
    }

    capture() {
        const {clipboard, selectionType, appId} = this.env;
        const serial = ++this.serial;
        if (this.paused || !this.allowed() || !this.settings.clipboard)
            return;
        const app = appId();
        const types = clipboard.get_mimetypes(selectionType) ?? [];
        if (excluded(app, types, this.settings.clipExclude))
            return;
        const save = (kind, value) => {
            if (!value || this.paused || serial !== this.serial || !this.allowed() || this.dead ||
                appId() !== app || !this.settings.clipboard)
                return;
            if (kind === 'image' && value.get_size() > 2 * 1024 * 1024)
                return;
            if (kind === 'clip' && (value.length > 8192 || !value.trim() ||
                /BEGIN .*PRIVATE KEY|^(?:sk-|gh[pousr]_|github_pat_|Bearer\s)/i.test(value.trim())))
                return;
            for (const item of this.clips.values()) {
                if (item.kind === kind && (kind === 'clip' ? value === item.value : value.equal(item.value)))
                    return;
            }
            const id = String(serial);
            if (this.clips.size >= 20) {
                const discard = [...this.clips.keys()].find(key => !this.clips.get(key).star);
                if (!discard)
                    return;
                this.forget(discard);
            }
            this.clips.set(id, {kind, value, time: now(), star: false});
            this.send(kind, id, kind === 'image' ? GLib.base64_encode(value.get_data()) : value);
        };
        if (types.includes('image/png'))
            clipboard.get_content(selectionType, 'image/png', (_, bytes) => save('image', bytes));
        else if (types.some(m => m.startsWith('text/plain') || m === 'UTF8_STRING'))
            clipboard.get_text(selectionType, (_, text) => save('clip', text));
    }

    quiet(on) {
        if (on && this.settings.focusQuiet && !this.dnd) {
            const settings = new Gio.Settings({schema_id: 'org.gnome.desktop.notifications'});
            if (settings.get_boolean('show-banners') && settings.set_boolean('show-banners', false))
                this.dnd = settings;
        } else if (!on && this.dnd) {
            if (!this.dnd.get_boolean('show-banners'))
                this.dnd.set_boolean('show-banners', true);
            this.dnd = null;
        }
    }

    readCalendar() {
        this.lastRead = now();
        const seq = ++this.generation;
        const path = this.settings.calendarFile;
        if (!this.settings.calendar || !path.startsWith('/') || !path.endsWith('.ics') || this.paused) {
            this.meetings.clear();
            this.send('event-clear', '', '');
            return;
        }
        const file = Gio.File.new_for_path(path);
        const clear = () => {
            if (!this.dead && seq === this.generation) {
                this.meetings.clear();
                this.send('event-clear', '', '');
            }
        };
        file.query_info_async('standard::size,standard::type', Gio.FileQueryInfoFlags.NOFOLLOW_SYMLINKS,
            GLib.PRIORITY_DEFAULT, null, (_, res) => {
                try {
                    const stat = file.query_info_finish(res);
                    if (stat.get_file_type() !== Gio.FileType.REGULAR || stat.get_size() > 2 * 1024 * 1024) {
                        clear();
                        return;
                    }
                } catch {
                    clear();
                    return;
                }
                file.load_contents_async(null, (_, result) => {
                    if (this.dead || seq !== this.generation)
                        return;
                    try {
                        const events = agenda(new TextDecoder().decode(file.load_contents_finish(result)[1]), now());
                        const next = new Map();
                        for (const event of events) {
                            const id = (event.task ? 'todo:' : 'event:') + GLib.compute_checksum_for_string(
                                GLib.ChecksumType.SHA256, event.title + event.time, -1).slice(0, 20);
                            next.set(id, event);
                            if (!this.meetings.get(id)?.done)
                                this.send('event', id, event.time + '\n' + event.label);
                            else
                                event.done = true;
                        }
                        for (const id of this.meetings.keys()) {
                            if (!next.has(id))
                                this.send('event-remove', id, '');
                        }
                        this.meetings = next;
                    } catch {
                        clear();
                    }
                });
            });
    }

    watchFolders() {
        for (const monitor of this.monitors)
            monitor.cancel();
        this.monitors.length = 0;
        for (const timer of this.timers.values())
            GLib.source_remove(timer);
        this.timers.clear();
        this.jobs.clear();
        const watch = (path, shot) => {
            if (!path?.startsWith('/'))
                return;
            let monitor;
            try {
                monitor = Gio.File.new_for_path(path).monitor_directory(Gio.FileMonitorFlags.WATCH_MOVES, null);
            } catch {
                return;
            }
            this.monitors.push(monitor);
            const pending = new Set();
            monitor.connect('changed', (_, file, other, kind) => {
                if (!this.allowed() || this.paused || this.dead)
                    return;
                const E = Gio.FileMonitorEvent;
                const name = file.get_basename();
                if (shot) {
                    const incoming = kind === E.RENAMED ? other : file;
                    if (!incoming || !/\.(png|jpe?g|webp)$/i.test(incoming.get_basename()))
                        return;
                    const filePath = incoming.get_path();
                    if (kind === E.CREATED && pending.size < 128)
                        pending.add(filePath);
                    if (kind === E.DELETED || kind === E.MOVED_OUT)
                        pending.delete(filePath);
                    if (!(kind === E.CHANGES_DONE_HINT && pending.delete(filePath) || kind === E.MOVED_IN || kind === E.RENAMED))
                        return;
                    this.send('shot', '', filePath);
                    return;
                }
                if (!/\.(part|crdownload)$/i.test(name))
                    return;
                const id = 'dl:' + name;
                if (kind === E.DELETED || kind === E.MOVED_OUT || kind === E.RENAMED) {
                    if (this.timers.has(id))
                        GLib.source_remove(this.timers.get(id));
                    this.timers.delete(id);
                    if (other && kind === E.RENAMED && !/\.(part|crdownload)$/i.test(other.get_basename()))
                        this.send('transfer', id, '1\n' + other.get_basename() + '\n✓');
                    else
                        this.send('transfer-remove', id, '');
                    this.jobs.delete(id);
                    return;
                }
                if (this.timers.has(id) || this.timers.size >= 40)
                    return;
                this.timers.set(id, GLib.timeout_add(GLib.PRIORITY_DEFAULT, 500, () => {
                    this.timers.delete(id);
                    if (this.dead || this.paused || !this.settings.progress || !this.allowed())
                        return GLib.SOURCE_REMOVE;
                    try {
                        const size = file.query_info('standard::size', Gio.FileQueryInfoFlags.NOFOLLOW_SYMLINKS, null).get_size();
                        const prev = this.jobs.get(id);
                        const at = GLib.get_monotonic_time();
                        const rate = prev && size > prev.size ? '  ' + GLib.format_size((size - prev.size) * 1e6 / Math.max(1, at - prev.at)) + '/s' : '';
                        this.jobs.set(id, {at, size});
                        this.send('transfer', id, '-1\n' + name.replace(/\.(part|crdownload)$/i, '') + '\n' + GLib.format_size(size) + rate);
                    } catch {
                        this.send('transfer-remove', id, '');
                    }
                    return GLib.SOURCE_REMOVE;
                }));
            });
        };
        const dirs = GLib.UserDirectory;
        this.downloads = GLib.get_user_special_dir(dirs.DIRECTORY_DOWNLOAD);
        if (this.settings.progress)
            watch(this.downloads, false);
        if (this.settings.screenshots) {
            const pictures = GLib.get_user_special_dir(dirs.DIRECTORY_PICTURES);
            if (this.settings.screenshotDir)
                watch(this.settings.screenshotDir, true);
            else if (pictures) {
                for (const dir of ['Screenshots', '截图', '螢幕快照', 'スクリーンショット', '스크린샷'])
                    watch(pictures + '/' + dir, true);
            }
        }
    }

    stopTransfers() {
        for (const id of this.sources)
            Gio.DBus.session.signal_unsubscribe(id);
        this.sources = [];
        this.obex.clear();
    }

    watchTransfers() {
        this.stopTransfers();
        if (!this.settings.progress)
            return;
        const api = 'org.bluez.obex.Transfer1';
        const subscribe = (iface, member, filter, handler) => {
            this.sources.push(Gio.DBus.session.signal_subscribe('org.bluez.obex', iface, member, null,
                filter, Gio.DBusSignalFlags.NONE, (_bus, _sender, path, _iface, _member, args) => {
                    if (!this.dead && !this.paused && this.allowed())
                        handler(path, args.deepUnpack());
                }));
        };
        subscribe('org.freedesktop.DBus.ObjectManager', 'InterfacesAdded', null,
            (_, [path, props]) => {
                if (props[api])
                    this.obexUpdate(path, props[api]);
            });
        subscribe('org.freedesktop.DBus.Properties', 'PropertiesChanged', api,
            (path, [, props]) => this.obexUpdate(path, props));
        subscribe('org.freedesktop.DBus.ObjectManager', 'InterfacesRemoved', null,
            (_, [path, ifaces]) => {
                if (ifaces.includes(api) && this.obex.delete(path))
                    this.send('transfer-remove', 'obex:' + path, '');
            });
    }

    obexUpdate(path, props) {
        if (!this.obex.has(path) && this.obex.size >= 40)
            return;
        const state = this.obex.get(path) ?? {};
        this.obex.set(path, state);
        for (const key of ['Size', 'Name', 'Transferred', 'Status']) {
            if (props[key])
                state[key] = props[key].unpack();
        }
        const id = 'obex:' + path;
        if (state.Status === 'error') {
            this.obex.delete(path);
            this.send('transfer-remove', id, '');
            return;
        }
        const done = state.Status === 'complete';
        const fraction = done ? 1 : state.Size ? Math.min(0.999, (state.Transferred ?? 0) / state.Size) : -1;
        const name = String(state.Name ?? 'Bluetooth').replace(/[\r\n]/g, ' ').slice(0, 150);
        this.send('transfer', id, fraction + '\n' + name + '\nBluetooth');
        if (done)
            this.obex.delete(path);
    }

    refreshDevices() {
        if (this.dead || this.paused || !this.allowed())
            return;
        const mixer = this.env.mixer;
        const current = new Map();
        if (this.panel === 'devices') {
            for (const out of mixer.get_sinks?.() ?? []) {
                const id = 'sink:' + out.get_id();
                current.set(id, out);
                const active = mixer.get_default_sink()?.get_id() === out.get_id();
                this.send('device', id, out.get_description() + '\n' + (active ? '✓' : ''));
            }
        }
        const finish = () => {
            for (const id of this.outputs.keys()) {
                if (!current.has(id))
                    this.send('device-remove', id, '');
            }
            this.outputs = current;
        };
        const seq = this.audioSeq = (this.audioSeq ?? 0) + 1;
        if (!this.settings.bluetooth) {
            finish();
            return;
        }
        Gio.DBus.system.call('org.bluez', '/', 'org.freedesktop.DBus.ObjectManager',
            'GetManagedObjects', null, new GLib.VariantType('(a{oa{sa{sv}}})'),
            Gio.DBusCallFlags.NO_AUTO_START, 3000, null, (bus, result) => {
                if (this.dead || seq !== this.audioSeq || this.paused)
                    return;
                try {
                    const [objects] = bus.call_finish(result).deepUnpack();
                    for (const [path, interfaces] of Object.entries(objects)) {
                        const d = interfaces['org.bluez.Device1'];
                        if (!d?.Connected?.unpack())
                            continue;
                        const name = d.Alias?.unpack() || d.Name?.unpack() || 'Bluetooth';
                        const percent = interfaces['org.bluez.Battery1']?.Percentage?.unpack();
                        const id = 'bt:' + path;
                        current.set(id, path);
                        this.send('device', id, name + '\n' + (percent === undefined ? 'Bluetooth' : percent + '%'));
                        if (percent <= 15 && !this.low.has(id)) {
                            this.low.add(id);
                            if (this.env.canAlert())
                                this.send('message', name, percent + '%');
                        } else if (percent > 15) {
                            this.low.delete(id);
                        }
                    }
                } catch {
                    // BlueZ can be absent on desktop PCs.
                }
                finish();
            });
    }

    launcherApp(id) {
        if (id.length > 255 || !launcherId.test(id))
            return null;
        const app = this.env.appSystem.lookup_app(id);
        return app?.get_id() === id && app.get_app_info()?.should_show() ? app : null;
    }

    refreshLauncher(force = false) {
        if (!this.settings || this.dead || this.paused || !this.env.appSystem)
            return;
        const next = new Map();
        if (this.settings.launcherRank !== 0) {
            const custom = this.settings.launcherApps?.trim();
            const ids = custom ? custom.split(',', 6) : this.env.favorites?.get_strv('favorite-apps') ?? [];
            for (const raw of ids) {
                const id = raw.trim();
                if (next.has(id))
                    continue;
                const app = this.launcherApp(id);
                if (app)
                    next.set(id, appLabel(app, id));
                if (next.size === 6)
                    break;
            }
        }
        // Preserve the order as well as labels: a sort is a real update, a
        // repeated Shell installed-changed signal needn't decode icons again.
        if (!force && JSON.stringify([...next]) === JSON.stringify([...this.launcher]))
            return;
        this.launcher = next;
        this.send('launcher-clear', '', '');
        for (const [id, data] of next)
            this.send('launcher-item', id, data);
    }

    saveLauncherOrder(arg) {
        if (arg.length > 6 * 256)
            return;
        const ids = arg.split(',');
        if (ids.length !== this.launcher.size || new Set(ids).size !== ids.length ||
            !ids.every(id => this.launcher.has(id)))
            return;
        try {
            // Only change RippleBar's own order. Never modify GNOME favorites.
            this.env.saveLauncher(arg);
            this.settings = {...this.settings, launcherApps: arg};
            this.launcher = new Map(ids.map(id => [id, this.launcher.get(id)]));
        } catch {
            this.refreshLauncher(true);
            this.send('message', 'RippleBar', this.settings.translate?.('保存失败，请检查配置文件权限') || 'Save failed');
        }
    }

    command(kind, arg) {
        if (kind === 'quiet') {
            this.quiet(arg === 'on');
            return;
        }
        if (kind === 'panel') {
            this.panel = arg;
            if (arg === 'launcher')
                this.refreshLauncher();
            if (arg === 'devices')
                this.refreshDevices();
            return;
        }
        if (this.dead || !this.allowed() || this.paused)
            return;
        if (kind === 'weather-refresh')
            return this.weather.refresh();
        if (kind === 'rain-accepted')
            return this.weather.acknowledgeRain(arg);
        if (kind === 'weather-source')
            return this.env.open('https://open-meteo.com/');
        if (kind === 'launcher-order')
            return this.saveLauncherOrder(arg);
        if (kind === 'launch') {
            if (!this.launcher.has(arg))
                return;
            const app = this.launcherApp(arg);
            if (app)
                app.activate();
            else
                this.refreshLauncher();
            return;
        }
        const {clipboard, selectionType, mixer} = this.env;
        const item = this.clips.get(arg);
        if (kind === 'copy-path')
            clipboard.set_text(selectionType, arg);
        if (kind === 'paste' && item) {
            if (item.kind === 'image')
                clipboard.set_content(selectionType, 'image/png', item.value);
            else
                clipboard.set_text(selectionType, item.value);
        }
        if (kind === 'star-clip' && item)
            item.star = !item.star;
        if (kind === 'clear-clips')
            this.purge();
        if (kind === 'folder' || kind === 'downloads') {
            if (this.downloads)
                this.env.open(Gio.File.new_for_path(this.downloads).get_uri());
        }
        if (kind === 'join') {
            const url = this.meetings.get(arg)?.url;
            if (url)
                this.env.open(url);
            else
                this.env.calendar();
        }
        if (kind === 'todo' && this.meetings.get(arg)?.task) {
            this.meetings.get(arg).done = true;
            this.send('event-remove', arg, '');
        }
        const output = this.outputs.get(arg);
        if (kind === 'output' && output && arg.startsWith('sink:')) {
            mixer.set_default_sink(output);
            this.refreshDevices();
        }
        if (kind === 'output' && output && arg.startsWith('bt:'))
            Gio.Subprocess.new(['gnome-control-center', 'bluetooth'], Gio.SubprocessFlags.NONE);
        if (kind === 'disconnect' && output && arg.startsWith('bt:')) {
            Gio.DBus.system.call('org.bluez', output, 'org.bluez.Device1', 'Disconnect',
                null, null, Gio.DBusCallFlags.NO_AUTO_START, 3000, null, (bus, res) => {
                    try {
                        bus.call_finish(res);
                    } catch {
                        // A disconnected device can disappear before the reply.
                    }
                    this.refreshDevices();
                });
        }
    }

    destroy() {
        this.dead = true;
        this.weather.destroy();
        if (this.appsChanged)
            this.env.appSystem.disconnect(this.appsChanged);
        if (this.favoritesChanged)
            this.env.favorites.disconnect(this.favoritesChanged);
        this.launcher.clear();
        this.stopTransfers();
        this.quiet(false);
        if (this.selection)
            this.env.selection.disconnect(this.selection);
        for (const monitor of this.monitors)
            monitor.cancel();
        for (const timer of this.timers.values())
            GLib.source_remove(timer);
        GLib.source_remove(this.tick);
        this.clips.clear();
    }
}
