import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import {languages, resolveLanguage} from './i18n.js';

export const providers = ['Claude', 'ChatGPT', 'Gemini', 'DeepSeek'];

export const defaults = Object.freeze({
    language: 'system', aiLayout: 'rings', aiSummary: false, aiAlerts: false, aiThreshold: 80,
    ...Object.fromEntries(providers.flatMap(name => [
        [name + 'Enabled', true], [name + 'Manual', false], [name + 'Percent', 0],
    ])),
    layout: 'inline', effect: 'ripple', clockHover: true,
    connector: '', glow: 0.6, opacity: 1, scale: 1, radius: 28, hover: 150, leave: 400,
    animate: true, online: true, banners: true, privacy: false, tray: true, middle: true,
    levels: true, devices: true, summary: false, shortcut: true,
});
export const choices = {
    language: languages,
    aiLayout: {list: 'A · 列表', rings: 'B · 圆环'},
    layout: {inline: 'A · 单行融合', stacked: 'B · 双行融合'},
    effect: {ripple: '水波涟漪', aurora: '极光流动', sparks: '星尘迸发', jelly: '弹性果冻', none: '仅展开'},
};
const ranges = {glow: [0, 1], opacity: [0.65, 1], scale: [0.85, 1.2], radius: [8, 40],
    hover: [0, 1000], leave: [0, 1500], aiThreshold: [1, 100],
    ...Object.fromEntries(providers.map(name => [name + 'Percent', [0, 100]]))};

function read(path) {
    const file = new GLib.KeyFile();
    if (GLib.file_test(path, GLib.FileTest.EXISTS))
        file.load_from_file(path, GLib.KeyFileFlags.KEEP_COMMENTS);
    return file;
}

export const configPath = GLib.build_filenamev([GLib.get_user_config_dir(), 'island', 'config.ini']);

export function loadConfig(path = configPath) {
    const settings = {...defaults};
    const file = read(path);
    if (!file.has_group('Island'))
        return settings;
    for (const key of file.get_keys('Island')[0]) {
        if (!Object.hasOwn(defaults, key))
            continue;
        try {
            if (typeof defaults[key] === 'boolean')
                settings[key] = file.get_boolean('Island', key);
            else if (Object.hasOwn(choices, key)) {
                const value = file.get_string('Island', key);
                if (Object.hasOwn(choices[key], value))
                    settings[key] = value;
            } else if (key === 'connector')
                settings[key] = file.get_string('Island', key);
            else {
                const [min, max] = ranges[key];
                const n = file.get_double('Island', key);
                if (Number.isFinite(n))
                    settings[key] = Math.max(min, Math.min(max, n));
            }
        } catch (e) {
            console.warn('Island: invalid setting ' + key);
        }
    }
    return settings;
}

export function saveConfig(changes, path = configPath) {
    const file = read(path);
    for (const [key, value] of Object.entries(changes)) {
        if (!Object.hasOwn(defaults, key))
            continue;
        const setter = {boolean: 'set_boolean', number: 'set_double', string: 'set_string'}[typeof defaults[key]];
        file[setter]('Island', key, value);
    }
    GLib.mkdir_with_parents(GLib.path_get_dirname(path), 0o700);
    file.save_to_file(path);
}

export function packet(settings, integrated = true) {
    const values = {
        inline: new GLib.Variant('b', integrated && settings.layout === 'inline'),
        effect: new GLib.Variant('s', settings.effect),
        language: new GLib.Variant('s', resolveLanguage(settings.language)),
        aiLayout: new GLib.Variant('s', settings.aiLayout),
    };
    for (const [key, value] of Object.entries(settings)) {
        if (typeof value === 'number' || typeof value === 'boolean')
            values[key] = new GLib.Variant(typeof value === 'number' ? 'd' : 'b', value);
    }
    return new GLib.Variant('(a{sv})', [values]);
}

export function watchConfig(onChange, path = configPath) {
    const dir = GLib.path_get_dirname(path);
    GLib.mkdir_with_parents(dir, 0o700);
    const monitor = Gio.File.new_for_path(dir).monitor_directory(Gio.FileMonitorFlags.WATCH_MOVES, null);
    let pending = 0;
    monitor.connect('changed', (_, file, other) => {
        if (file?.get_path() !== path && other?.get_path() !== path)
            return;
        if (pending)
            GLib.source_remove(pending);
        pending = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 100, () => {
            pending = 0;
            try {
                onChange(loadConfig(path));
            } catch (e) {
                console.warn('Island: cannot reload configuration: ' + e.message);
            }
            return GLib.SOURCE_REMOVE;
        });
    });
    return () => {
        if (pending)
            GLib.source_remove(pending);
        monitor.cancel();
    };
}

export function selectMonitor(monitors, primary, connector, lookup) {
    if (connector) {
        const index = lookup(connector);
        if (index >= 0 && monitors[index])
            return monitors[index];
    }
    return primary;
}
