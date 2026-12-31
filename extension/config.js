import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import {languages, resolveLanguage} from './i18n.js';
import {selectedCity} from './weather.js';

export const providers = ['Claude', 'ChatGPT', 'Gemini', 'DeepSeek'];
export const sizeKeys = ['scale', 'compactScale', 'noticeScale'];
const scaleGroup = /^Scale ([A-Za-z0-9_.:-]+)$/;
const themes = {adaptive: '自适应', vinyl: '黑胶', black: '极夜黑', glass: '流光玻璃', aura: '动态氛围光',
    liquid: '液态玻璃', mist: '晨雾'};
export const lookKeys = ['theme', 'lightTheme', 'followSystem', 'colorMode', 'accentColor', 'duet',
    'layout', 'effect', 'opacity', 'radius', 'glow', 'animate', 'motionProfile', 'motionSpeed',
    'fluidSplit', 'lightMotion', 'spinCover',
    'magnet', 'liquidTone', 'liquidBlur', 'spectrumStyle'];
export const modules = {dashboard: '智能首页', music: '音乐播放', files: '文件暂存', focus: '专注计时', inbox: '消息中心',
    agenda: '日程', monitor: '系统监控', clipboard: '剪贴板', ai: 'AI 用量', devices: '音频设备', transfers: '传输',
    launcher: '快捷启动器', weather: '天气'};
const ranks = names => Object.fromEntries(names.map((name, i) => [name + 'Rank', i + 1]));
const navigation = ranks(Object.keys(modules));
const legacyNavigation = ranks(['files', 'focus', 'inbox', 'music', 'agenda', 'monitor', 'clipboard',
    'ai', 'devices', 'transfers', 'launcher', 'weather', 'dashboard']);
const hasRanks = keys => keys.some(key => Object.hasOwn(navigation, key));
const cards = {
    weather: modules.weather, focus: modules.focus, agenda: modules.agenda, transfers: modules.transfers,
    ai: modules.ai, files: modules.files, monitor: modules.monitor,
};
export const dashboardWidgets = Object.fromEntries(Object.entries(cards).map(([id, title]) =>
    ['dashboard' + id[0].toUpperCase() + id.slice(1), title]));
export const dashboardKeys = ['dashboardLayout', 'dashboardFeatured', 'dashboardSmart', ...Object.keys(dashboardWidgets)];
export const dashboardLimit = 5;
export const cityLimit = 5;

export const defaults = Object.freeze({
    theme: 'adaptive', duet: true, idle: 'auto', home: 'files', lightMotion: false, motionSpeed: 1, spinCover: false,
    motionProfile: 'balanced', fluidSplit: true,
    workMinutes: 25, breakMinutes: 5, focusQuiet: false, focusSound: false,
    clipboard: false, clipMinutes: 15, clipExclude: '', screenshots: false, screenshotDir: '', dragWake: true,
    calendar: false, calendarFile: '', history: false, blockApps: '', historyMinutes: 30,
    weatherEnabled: false, weatherCity: '', weatherLocation: '', weatherCities: '', weatherUnit: 'c',
    weatherMotion: true, weatherAir: false, weatherRain: false, weatherRainThreshold: 70,
    dashboardLayout: 'auto', dashboardFeatured: 'auto', dashboardSmart: true,
    ...Object.fromEntries(Object.keys(dashboardWidgets).map((name, i) => [name, i + 1])),
    sharePrivacy: true, eventMinutes: 5, progress: false, bluetooth: false, lyrics: false,
    shortcutKey: '<Super><Shift>i', aiHideEmpty: true, aiRemaining: false, noticeSeconds: 10,
    ...navigation,
    language: 'system', aiLayout: 'rings', aiSummary: false, aiAlerts: false, aiThreshold: 80,
    GeminiTarget: 50,
    DeepSeekLowCny: 0, DeepSeekLowUsd: 0,
    followSystem: false, lightTheme: 'glass', colorMode: 'art', accentColor: '#70efcf',
    followMode: 'fixed', followDelay: 185, magnet: 'normal', liquidTone: 'mist', liquidBlur: 22,
    spectrum: false, spectrumStyle: 'bars', unreadLight: true, launcherApps: '',
    ...Object.fromEntries(providers.flatMap((name, i) => [
        [name + 'Threshold', 0], [name + 'Order', i + 1],
        [name + 'Enabled', true], [name + 'Auto', false], [name + 'Manual', false], [name + 'Percent', 0],
    ])),
    layout: 'inline', effect: 'ripple', clockHover: true,
    edgeHover: true, edgeDelay: 260, edgeWidth: 168,
    connector: '', glow: 0.6, opacity: 1, radius: 28, hover: 150, leave: 400,
    scale: 1.25, compactScale: 1, noticeScale: 1.15, autoFit: true, displayScales: Object.freeze({}),
    animate: true, online: true, banners: true, privacy: false, tray: true, middle: true,
    levels: true, devices: true, summary: false, shortcut: true,
});
export const choices = {
    theme: themes, lightTheme: themes,
    motionProfile: {balanced: '均衡', soft: '柔和', snappy: '迅捷'},
    dashboardLayout: {auto: '重点', grid: '等分', compact: '紧凑'},
    dashboardFeatured: {auto: '自动', ...cards},
    followMode: {fixed: '固定显示位置', pointer: '跟随鼠标', window: '跟随活动窗口', summon: '按需唤出'},
    magnet: {off: '关闭', soft: '轻微', normal: '自然', strong: '强烈'},
    liquidTone: {airy: '清透', mist: '柔雾', ink: '深色'},
    spectrumStyle: {bars: '渐变柱状', wave: '波浪', orbit: '环形', particles: '粒子', liquid: '液态波浪'},
    colorMode: {art: '专辑封面取色', theme: '主题原色', custom: '自定义'},
    idle: {auto: '自动', hidden: '完全隐藏', monitor: '系统监控', ai: 'AI 用量', focus: '专注计时',
        agenda: '日程', transfers: '传输', weather: '天气', dashboard: '智能首页', mix: '轮播已启用的摘要'},
    weatherUnit: {c: '摄氏度（°C）', f: '华氏度（°F）'},
    home: {last: '上次打开的面板', ...modules},
    shortcutKey: {'<Super><Shift>i': 'Super + Shift + I', '<Super><Shift>u': 'Super + Shift + U',
        '<Control><Alt>i': 'Ctrl + Alt + I'},
    language: languages,
    aiLayout: {list: 'A · 列表', rings: 'B · 圆环'},
    layout: {inline: 'A · 单行融合', stacked: 'B · 双行融合'},
    effect: {ripple: '水波涟漪', aurora: '极光流动', sparks: '星尘迸发', jelly: '弹性果冻', none: '仅展开'},
};
const ranges = {glow: [0, 1], opacity: [0.65, 1], radius: [8, 40],
    DeepSeekLowCny: [0, 100000], DeepSeekLowUsd: [0, 100000],
    ...Object.fromEntries(sizeKeys.map(key => [key, [0.85, 1.6]])),
    motionSpeed: [0.5, 2], workMinutes: [1, 180], breakMinutes: [1, 60], clipMinutes: [1, 240],
    eventMinutes: [1, 60], historyMinutes: [1, 120], noticeSeconds: [2, 30],
    liquidBlur: [0, 48], followDelay: [80, 1000], edgeDelay: [100, 1000], edgeWidth: [80, 400],
    weatherRainThreshold: [10, 100],
    ...Object.fromEntries(Object.keys(dashboardWidgets).map(name => [name, [0, Object.keys(dashboardWidgets).length]])),
    ...Object.fromEntries(Object.keys(modules).map(name => [name + 'Rank', [0, Object.keys(modules).length]])),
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

export function effectiveTheme(settings, scheme) {
    return settings.followSystem && scheme !== 'prefer-dark' ? settings.lightTheme : settings.theme;
}

export function accent(settings) {
    if (settings.colorMode !== 'custom')
        return settings.colorMode;
    return /^#[0-9a-f]{6}$/i.test(settings.accentColor) ? settings.accentColor : defaults.accentColor;
}

// Keep the two preset types independent. Neither may restore a data source,
// account, file path, display setting or navigation rank.
const appearancePresets = {group: 'Looks', keys: lookKeys};
const dashboardPresets = {group: 'DashboardLayouts', keys: dashboardKeys, limit: dashboardLimit};

function presetValues(source, keys) {
    const values = {};
    for (const key of keys) {
        const v = source?.[key];
        if (typeof v !== typeof defaults[key])
            continue;
        if (key === 'accentColor' && !/^#[0-9a-f]{6}$/i.test(v))
            continue;
        if (Object.hasOwn(choices, key) && !Object.hasOwn(choices[key], v))
            continue;
        if (typeof v === 'number' && !(v >= ranges[key][0] && v <= ranges[key][1]))
            continue;
        if (Object.hasOwn(dashboardWidgets, key) && !Number.isInteger(v))
            continue;
        values[key] = v;
    }
    return values;
}

function readPresets(file, {group, keys, limit = Infinity}) {
    const presets = new Map();
    if (!file.has_group(group))
        return presets;
    for (const key of file.get_keys(group)[0]) {
        try {
            const name = decodeURIComponent(key);
            const values = presetValues(JSON.parse(file.get_string(group, key)), keys);
            if (name && Object.keys(values).length)
                presets.set(name, values);
            if (presets.size >= limit)
                break;
        } catch {
            // Ignore malformed profiles without losing other user settings.
        }
    }
    return presets;
}

function writePreset(store, name, settings, path) {
    if (!name.trim() || name.length > 48 || /[\r\n\0]/.test(name))
        throw new Error('Invalid profile name');
    const file = read(path);
    const id = encodeURIComponent(name);
    if (settings) {
        if (store.limit) {
            const existing = readPresets(file, store);
            if (existing.size >= store.limit && !existing.has(name))
                throw new Error('Preset limit reached');
        }
        file.set_string(store.group, id, JSON.stringify(presetValues(settings, store.keys)));
    } else if (file.has_group(store.group)) {
        file.remove_key(store.group, id);
    }
    GLib.mkdir_with_parents(GLib.path_get_dirname(path), 0o700);
    file.save_to_file(path);
}

export function savedLooks(path = configPath) {
    return readPresets(read(path), appearancePresets);
}

export function saveLook(name, settings, path = configPath) {
    writePreset(appearancePresets, name, settings, path);
}

export function savedDashboards(path = configPath) {
    return readPresets(read(path), dashboardPresets);
}

export function saveDashboard(name, settings, path = configPath) {
    writePreset(dashboardPresets, name, settings, path);
}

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
    // Through 1.9 only edited ranks were stored. Preserve the rest of that
    // order for these profiles, including any gaps left by hidden tools.
    if (hasRanks(storedKeys))
        Object.assign(settings, legacyNavigation);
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
    // Record the full order on first edit so it cannot look like a 1.9 profile.
    if (hasRanks(Object.keys(changes)) &&
        (!file.has_group('Island') || !hasRanks(file.get_keys('Island')[0])))
        changes = {...navigation, ...changes};
    for (const [key, value] of Object.entries(changes)) {
        if (!Object.hasOwn(defaults, key))
            continue;
        if (key === 'displayScales') {
            // Partial updates merge with the file just read, not the window's old snapshot.
            // A null profile removes one connector. An empty map resets all connectors.
            const reset = !Object.keys(value).length;
            for (const group of file.get_groups()[0]) {
                const id = scaleGroup.exec(group)?.[1];
                if (!id || (!reset && value[id] !== null))
                    continue;
                // Keep unrecognized settings and comments when clearing an override.
                for (const field of file.get_keys(group)[0]) {
                    if (sizeKeys.includes(field))
                        file.remove_key(group, field);
                }
                if (!file.get_keys(group)[0].length)
                    file.remove_group(group);
            }
            for (const [id, profile] of Object.entries(value)) {
                const group = 'Scale ' + id;
                if (profile && scaleGroup.test(group)) {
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

// Preserve list order across switches. Migrate an existing confirmed city in
// memory, without storing GNOME locations or unconfirmed search results.
export function weatherPlaces(settings) {
    const current = selectedCity(settings);
    const places = [];
    const indexOf = place => places.findIndex(p => p.latitude === place.latitude && p.longitude === place.longitude);
    const raw = settings.weatherCities;
    if (raw && raw.length <= 12288) {
        try {
            const entries = JSON.parse(raw);
            if (Array.isArray(entries)) {
                for (const item of entries.slice(0, cityLimit)) {
                    const place = selectedCity({weatherCity: item?.query, weatherLocation: JSON.stringify(item)});
                    if (place?.name && indexOf(place) === -1)
                        places.push({query: item.query, ...place});
                }
            }
        } catch {
            // Keep the active location even when a hand-edited list is invalid.
        }
    }
    let active = current?.name ? indexOf(current) : -1;
    if (current?.name && active < 0) {
        places.unshift({query: settings.weatherCity, ...current});
        places.splice(cityLimit);
        active = 0;
    }
    return {places, active};
}

export function nextWeatherCity(settings) {
    const {places, active} = weatherPlaces(settings);
    if (!settings.weatherEnabled || !settings.weatherRank || active < 0 || places.length < 2)
        return null;
    const next = places[(active + 1) % places.length];
    return {weatherCity: next.query, weatherLocation: JSON.stringify(next)};
}

export function packet(settings, integrated = true) {
    const {places, active} = weatherPlaces(settings);
    const values = {
        inline: new GLib.Variant('b', integrated && settings.layout === 'inline'),
        effect: new GLib.Variant('s', settings.effect),
        motionProfile: new GLib.Variant('s', settings.motionProfile),
        language: new GLib.Variant('s', resolveLanguage(settings.language)),
        aiLayout: new GLib.Variant('s', settings.aiLayout),
        dashboardLayout: new GLib.Variant('s', settings.dashboardLayout),
        dashboardFeatured: new GLib.Variant('s', settings.dashboardFeatured),
        theme: new GLib.Variant('s', settings.theme),
        liquidTone: new GLib.Variant('s', settings.liquidTone),
        spectrumStyle: new GLib.Variant('s', settings.spectrumStyle),
        weatherUnit: new GLib.Variant('s', settings.weatherUnit),
        weatherCityCount: new GLib.Variant('d', settings.weatherEnabled && settings.weatherRank && active >= 0 ? places.length : 0),
        accent: new GLib.Variant('s', accent(settings)),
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
    values.hideDing = new GLib.Variant('b', exclusions.some(id => ['dingtalk', 'dingding', 'com.alibabainc.dingtalk', '钉钉'].includes(id)));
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
    if (!connector)
        return primary;
    const index = lookup(connector);
    if (!Number.isInteger(index) || index < 0)
        return primary;
    // A connector resolves to a Shell index. Only index-free arrays can be
    // addressed by position after the list has been filtered or reordered.
    if (monitors.some(monitor => monitor?.index != null))
        return monitors.find(monitor => monitor?.index === index) ?? primary;
    return monitors[index] ?? primary;
}
