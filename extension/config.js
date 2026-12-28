import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import {languages, resolveLanguage} from './i18n.js';

export const providers = ['Claude', 'ChatGPT', 'Gemini', 'DeepSeek'];
export const sizeKeys = ['scale', 'compactScale', 'noticeScale'];
const scaleGroup = /^Scale ([A-Za-z0-9_.:-]+)$/;
export const modules = {files: '文件暂存', focus: '专注计时', inbox: '最近提醒', music: '音乐播放',
    agenda: '日程', monitor: '系统监控', clipboard: '剪贴板', ai: 'AI 用量', devices: '音频设备', transfers: '传输'};

export const defaults = Object.freeze({
    theme: 'adaptive', duet: true, idle: 'auto', home: 'files', lightMotion: false, motionSpeed: 1, spinCover: false,
    workMinutes: 25, breakMinutes: 5, focusQuiet: false, focusSound: false,
    clipboard: false, clipMinutes: 15, clipExclude: '', screenshots: false, screenshotDir: '', dragWake: true,
    calendar: false, calendarFile: '', history: false, blockApps: '', historyMinutes: 30,
    sharePrivacy: true, eventMinutes: 5, progress: false, bluetooth: false, lyrics: false,
    shortcutKey: '<Super><Shift>i', aiHideEmpty: true, aiRemaining: false, noticeSeconds: 10,
    ...Object.fromEntries(Object.keys(modules).map((name, i) => [name + 'Rank', i + 1])),
    language: 'system', aiLayout: 'rings', aiSummary: false, aiAlerts: false, aiThreshold: 80,
    GeminiTarget: 50,
    ...Object.fromEntries(providers.flatMap((name, i) => [
        [name + 'Threshold', 0], [name + 'Order', i + 1],
        [name + 'Enabled', true], [name + 'Auto', false], [name + 'Manual', false], [name + 'Percent', 0],
    ])),
    layout: 'inline', effect: 'ripple', clockHover: true,
    connector: '', glow: 0.6, opacity: 1, radius: 28, hover: 150, leave: 400,
    scale: 1.25, compactScale: 1, noticeScale: 1.15, autoFit: true, displayScales: Object.freeze({}),
    animate: true, online: true, banners: true, privacy: false, tray: true, middle: true,
    levels: true, devices: true, summary: false, shortcut: true,
});
export const choices = {
    theme: {adaptive: '自适应', vinyl: '黑胶', black: '极夜黑', glass: '流光玻璃', aura: '动态氛围光'},
    idle: {auto: '自动', hidden: '完全隐藏', monitor: '系统监控', ai: 'AI 用量', focus: '专注计时',
        agenda: '日程', transfers: '传输', mix: '轮播已启用的摘要'},
    home: {last: '上次打开的面板', ...modules},
    shortcutKey: {'<Super><Shift>i': 'Super + Shift + I', '<Super><Shift>u': 'Super + Shift + U',
        '<Control><Alt>i': 'Ctrl + Alt + I'},
    language: languages,
    aiLayout: {list: 'A · 列表', rings: 'B · 圆环'},
    layout: {inline: 'A · 单行融合', stacked: 'B · 双行融合'},
    effect: {ripple: '水波涟漪', aurora: '极光流动', sparks: '星尘迸发', jelly: '弹性果冻', none: '仅展开'},
};
const ranges = {glow: [0, 1], opacity: [0.65, 1], radius: [8, 40],
    ...Object.fromEntries(sizeKeys.map(key => [key, [0.85, 1.6]])),
    motionSpeed: [0.5, 2], workMinutes: [1, 180], breakMinutes: [1, 60], clipMinutes: [1, 240],
    eventMinutes: [1, 60], historyMinutes: [1, 120], noticeSeconds: [2, 30],
    ...Object.fromEntries(Object.keys(modules).map(name => [name + 'Rank', [0, 10]])),
    ...Object.fromEntries(providers.flatMap(name => [[name + 'Threshold', [0, 100]], [name + 'Order', [1, 4]]])),
    hover: [0, 1000], leave: [0, 1500], aiThreshold: [1, 100], GeminiTarget: [1, 10000],
    ...Object.fromEntries(providers.map(name => [name + 'Percent', [0, 100]]))};

function read(path) {
    const file = new GLib.KeyFile();
    if (GLib.file_test(path, GLib.FileTest.EXISTS))
        file.load_from_file(path, GLib.KeyFileFlags.KEEP_COMMENTS);
    return file;
}

export const configPath = GLib.build_filenamev([GLib.get_user_config_dir(), 'island', 'config.ini']);

function readNumber(file, group, key, output) {
    const [min, max] = ranges[key];
    const n = file.get_double(group, key);
    if (Number.isFinite(n))
        output[key] = Math.max(min, Math.min(max, n));
}

export function loadConfig(path = configPath) {
    const settings = {...defaults, displayScales: Object.create(null)};
    const file = read(path);
    for (const group of file.get_groups()[0]) {
        const id = scaleGroup.exec(group)?.[1];
        if (!id)
            continue;
        const profile = {};
        for (const key of file.get_keys(group)[0].filter(k => sizeKeys.includes(k))) {
            try {
                readNumber(file, group, key, profile);
            } catch (e) {
                console.warn('Island: invalid display size ' + key);
            }
        }
        if (Object.keys(profile).length)
            settings.displayScales[id] = profile;
    }
    if (!file.has_group('Island'))
        return settings;
    const storedKeys = file.get_keys('Island')[0];
    for (const key of storedKeys) {
        if (!Object.hasOwn(defaults, key) || key === 'displayScales')
            continue;
        try {
            if (typeof defaults[key] === 'boolean')
                settings[key] = file.get_boolean('Island', key);
            else if (Object.hasOwn(choices, key)) {
                const value = file.get_string('Island', key);
                if (Object.hasOwn(choices[key], value))
                    settings[key] = value;
            } else if (typeof defaults[key] === 'string')
                settings[key] = file.get_string('Island', key);
            else
                readNumber(file, 'Island', key, settings);
        } catch (e) {
            console.warn('Island: invalid setting ' + key);
        }
    }
    if (!storedKeys.includes('idle') && (settings.aiSummary || settings.summary))
        settings.idle = settings.aiSummary ? 'ai' : 'monitor';
    return settings;
}

export function saveConfig(changes, path = configPath) {
    const file = read(path);
    for (const [key, value] of Object.entries(changes)) {
        if (!Object.hasOwn(defaults, key))
            continue;
        if (key === 'displayScales') {
            for (const group of file.get_groups()[0]) {
                const id = scaleGroup.exec(group)?.[1];
                if (!id)
                    continue;
                // Keep unrecognized settings and comments when clearing an override.
                for (const field of file.get_keys(group)[0]) {
                    if (sizeKeys.includes(field) && !Number.isFinite(value[id]?.[field]))
                        file.remove_key(group, field);
                }
                if (!file.get_keys(group)[0].length)
                    file.remove_group(group);
            }
            for (const [id, profile] of Object.entries(value)) {
                const group = 'Scale ' + id;
                if (scaleGroup.test(group)) {
                    for (const field of sizeKeys) {
                        if (Number.isFinite(profile[field]))
                            file.set_double(group, field, profile[field]);
                    }
                }
            }
            continue;
        }
        const setter = {boolean: 'set_boolean', number: 'set_double', string: 'set_string'}[typeof defaults[key]];
        file[setter]('Island', key, value);
    }
    GLib.mkdir_with_parents(GLib.path_get_dirname(path), 0o700);
    file.save_to_file(path);
}

// Use the connector that actually owns the island, including primary fallback.
// Shell coordinates already account for fractional scaling.
export function displaySettings(settings, monitor, panelHeight, lookup) {
    if (!monitor)
        return settings;
    const profiles = settings.displayScales;
    const id = Object.hasOwn(profiles, settings.connector) && lookup(settings.connector) === monitor.index
        ? settings.connector : Object.keys(profiles).find(name => lookup(name) === monitor.index);
    const width = monitor.width;
    const height = monitor.height - panelHeight;
    return {
        ...settings, ...(id ? profiles[id] : {}),
        availableWidth: Math.max(1, Math.floor(width * (settings.autoFit ? 0.9 : 1))),
        availableHeight: Math.max(1, Math.floor(height * (settings.autoFit ? 0.85 : 1))),
    };
}

export function packet(settings, integrated = true) {
    const values = {
        inline: new GLib.Variant('b', integrated && settings.layout === 'inline'),
        effect: new GLib.Variant('s', settings.effect),
        language: new GLib.Variant('s', resolveLanguage(settings.language)),
        aiLayout: new GLib.Variant('s', settings.aiLayout),
        theme: new GLib.Variant('s', settings.theme),
        idle: new GLib.Variant('s', settings.idle),
        home: new GLib.Variant('s', settings.home),
    };
    for (const [key, value] of Object.entries(settings)) {
        if (typeof value === 'number' || typeof value === 'boolean')
            values[key] = new GLib.Variant(typeof value === 'number' ? 'd' : 'b', value);
    }
    values.summary = new GLib.Variant('b', settings.idle === 'monitor');
    values.aiSummary = new GLib.Variant('b', settings.idle === 'ai' || settings.idle === 'mix');
    const exclusions = settings.blockApps.split(',').map(id => id.trim().toLowerCase().replace(/\.desktop$/, ''));
    values.hideWechat = new GLib.Variant('b', exclusions.some(id => ['wechat', 'com.tencent.wechat', 'weixin', '微信'].includes(id)));
    values.hideDing = new GLib.Variant('b', exclusions.some(id => ['dingtalk', 'com.alibabainc.dingtalk', '钉钉'].includes(id)));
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
