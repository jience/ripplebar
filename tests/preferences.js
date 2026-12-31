// Exercise preferences callbacks using real GJS configuration and synchronous widget notifications.
// No compositor, session bus or user's configuration is required.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import Cairo from 'cairo';
import {choices, dashboardWidgets, defaults, loadConfig, providers, modules, saveConfig, sizeKeys} from '../extension/config.js';
import {dashboardKeys, dashboardLimit, savedDashboards, saveDashboard} from '../extension/config.js';
import {translator} from '../extension/i18n.js';
import {mountLooks, previewOptions} from '../extension/appearance.js';
import {mountCityChoices} from '../extension/cities.js';
import {mountDisplays, displayLayout} from '../extension/displays.js';
import {mountSearch} from '../extension/search.js';

function check(ok, message) {
    if (!ok)
        throw new Error(message);
}

const previewSettings = {...defaults, language: 'en', followSystem: true, lightTheme: 'mist',
    compactScale: 0.9, weatherUnit: 'f', dashboardSmart: false, dashboardWeather: 0,
    dashboardLayout: 'grid', dashboardFeatured: 'files'};
for (const [index, dual, single] of [
    [1, 'duet', 'player'], [17, 'duet-files', 'files'], [18, 'duet-dashboard', 'dashboard'],
    [19, 'compact-duet', 'inline'],
]) {
    const dark = previewOptions(index, previewSettings, 'prefer-dark');
    const light = previewOptions(index, previewSettings, 'default');
    const off = previewOptions(index, {...previewSettings, duet:false}, 'prefer-dark');
    check(!dark.fallback && dark.args[0] === dual && dark.args[1] === 'adaptive' &&
        light.fallback && light.args[0] === single && light.args[1] === 'mist' &&
        off.fallback && off.args[0] === single, 'preview respects actual theme and dual island switch ' + dual);
    check([dark, light, off].every(p => p.args[2] === (index === 19 ? '0.9' : '1.25')),
        'preserve scene scale after fallback ' + dual);
    if (index === 18) {
        const solo = previewOptions(8, previewSettings, 'prefer-dark');
        check([dark, light, off, solo].every(p => p.args.slice(11).join() === 'f,off,0,2,3,4,5,6,7,grid,files'),
            'dashboard preview keeps temperature, smart ordering, ranks, layout and featured card in order');
    }
}
check(previewOptions(20,previewSettings,'default').args[0] === 'files-filter' &&
    previewOptions(21,previewSettings,'default').args[0] === 'files-drop','standalone file previews');
check(previewOptions(16, previewSettings, 'default').args[0] === 'files' &&
    previewOptions(19, {...previewSettings, layout:'stacked'}, 'default').args[0] === 'compact',
    'separate files scene and stacked compact fallback');

class Widget {
    children = [];
    styles = new Set();
    text = '';
    signals = new Map();
    constructor(props) { Object.assign(this, props); }
    connect(key, fn) {
        const previous = this.signals.get(key);
        this.signals.set(key, (...args) => { previous?.(...args); return fn(this, ...args); });
        return key;
    }
    disconnect(key) { this.signals.delete(key); }
    add_css_class(name) { this.styles.add(name); }
    remove_css_class(name) { this.styles.delete(name); }
    set_cursor_from_name(value) { this.cursor = value; }
    set_draw_func(draw) { this.draw = draw; }
    queue_draw() {}
    get_width() { return 500; }
    get_height() { return 152; }
    get_ancestor() { return null; }
    scroll_to_top() { this.top = true; }
    set_propagation_phase() {}
    add_controller(controller) { this.controller = controller; }
    append(child) { this.add(child); }
    remove_all() { this.children = []; }
    add(child) { this.children.push(child); }
    add_row(child) { this.add(child); }
    set_default_size() {}
    grab_focus() { this.focused = true; }
    add_toast(child) { this.toast = child; }
    bind_property(key, other, prop) {
        const previous = this.binding;
        this.binding = () => { previous?.(); other[prop] = this[key]; };
        this.binding();
    }
    set model(value) { this._model = value; this.selected = 0; }
    get model() { return this._model; }
    static new_with_range(min, max, step) { return new Widget({min, max, step}); }
}
for (const key of ['selected', 'value', 'active']) {
    Object.defineProperty(Widget.prototype, key, {
        get() { return this['_' + key]; },
        set(value) {
            if (this[key] === value)
                return;
            this['_' + key] = value;
            this.signals.get('notify::' + key)?.();
            this.binding?.();
        },
    });
}

const dir = GLib.dir_make_tmp('island-prefs-XXXXXX');
const path = dir + '/config.ini';
const initial = {language: 'zh-CN', connector: 'HDMI-2', layout: 'stacked', effect: 'jelly'};
try {
    saveConfig(initial, path);
    const prefs = Gio.File.new_for_uri(import.meta.url).get_parent().get_parent().resolve_relative_path('extension/prefs.js');
    const body = new TextDecoder().decode(prefs.load_contents(null)[1]);
    let executable = '/usr/bin/true';
    const monitors = new Widget();
    let connectors = ['DP-2', 'HDMI-2'];
    monitors.get_n_items = () => connectors.length;
    const left = {x: -1600, y: -180, width: 1600, height: 900};
    const right = {x: 0, y: 0, width: 1920, height: 1080};
    const screen = id => new Widget({get_connector: () => id,
        get_geometry: () => id === 'DP-2' ? left : right});
    const outputs = {'DP-2': screen('DP-2'), 'HDMI-2': screen('HDMI-2')};
    monitors.get_item = i => outputs[connectors[i]];
    const requests = [];
    let statusChanged, configChanged, stopped = false, configStopped = false;
    let applied, previews = 0, writes = 0;
    const variables = {
        mountPreview: () => ({refresh() { previews++; }, localize() {}, show() {}}),
        mountSearch, mountDisplays,
        mountCityChoices: opts => mountCityChoices({...opts, search: async () => []}),
        watchSession: callback => {
            statusChanged = callback;
            return () => { stopped = true; };
        },
        watchConfig: callback => {
            configChanged = callback;
            return () => { configStopped = true; };
        },
        requestSession: async action => { requests.push(action); return true; },
        Gio: {
            AppInfo: {get_all: () => ['A','B','C'].map(name=>({should_show:()=>true,
                get_id:()=>name+'.desktop',get_display_name:()=>name}))},
            SubprocessFlags: Gio.SubprocessFlags,
            Subprocess: {new(args, flags) {
                if (args[0] === '/usr/bin/secret-tool') {
                    check(!args.join(' ').includes('example-key') && Boolean(flags & Gio.SubprocessFlags.STDIN_PIPE),
                        'secret only passed through stdin');
                    return Gio.Subprocess.new(['/usr/bin/cat'], flags);
                }
                return Gio.Subprocess.new(args, flags);
            }},
            File: {new_for_uri: () => ({get_parent: () => ({
                get_child: () => ({query_exists: () => true, get_path: () => executable}),
            })})},
        },
        Adw: {StyleManager: {get_default: () => ({dark: false})},
            ...Object.fromEntries(['PreferencesGroup', 'PreferencesPage', 'SwitchRow', 'SpinRow',
                'ComboRow', 'EntryRow', 'PasswordEntryRow', 'ExpanderRow', 'Toast', 'ActionRow'].map(key => [key, Widget]))},
        Gtk: {Button: Widget, Box: Widget, DrawingArea: Widget, SearchEntry: Widget, ListBox: Widget,
            GestureClick: Widget, EventControllerKey: Widget, Align: {}, Orientation: {}, SelectionMode: {},
            PropagationPhase: {}, accelerator_get_default_mod_mask: () => 15, StringList: {new: labels => labels}},
        Gdk: {KEY_f: 102, ModifierType: {CONTROL_MASK: 4}, Display: {get_default: () => ({get_monitors: () => monitors})}},
        GObject, moduleUrl: prefs.get_uri(), ExtensionPreferences: class {}, choices, dashboardWidgets,
        dashboardKeys, dashboardLimit, savedDashboards: () => savedDashboards(path),
        saveDashboard: (name, settings) => saveDashboard(name, settings, path),
        defaults, providers, modules, translator, sizeKeys,
        loadConfig: () => loadConfig(path), saveConfig: changes => { writes++; saveConfig(changes, path); },
    };
    // Exercise the actual preset callbacks with synchronous widget signals.
    const mountPresets = new Function('Gtk', 'Adw', 'return (' + mountLooks.toString() + ')')(variables.Gtk, variables.Adw);
    variables.mountLooks = (...args) => {
        if (args[6])
            return mountPresets(...args);
        applied = args[2];
    };
    const Preferences = new Function(...Object.keys(variables), body.replace(/^import .+;$/gm, '')
        .replace('import.meta.url', 'moduleUrl').replace('export default class', 'return class'))(...Object.values(variables));
    const window = new Widget();
    window.visible = true;
    new Preferences().fillPreferencesWindow(window);
    const [appearance, controls, alerts, ai] = window.children;
    check(window.children.length === 6 && ai.title === 'AI' && window.children[4].title==='功能' &&
        window.children[5].title==='关于', 'existing preferences window with features and about');
    const order = window.children[4].children.at(-1).children[0].children;
    const slots = window.children[4].children.at(-2).children[0].children;
    slots[0].selected = 1;
    slots[1].selected = 2;
    slots[0].selected = 2;
    check(loadConfig(path).launcherApps==='B.desktop,A.desktop','launcher selection swaps duplicates');
    slots[6].signals.get('clicked')();
    check(loadConfig(path).launcherApps==='', 'restore shell favorites');
    check(order.length === 13 && order.every((r,i) => r.title === Object.values(modules)[i] &&
        r.max === 13 && r.value === i+1),
        'all navigation rows including weather and dashboard');
    const ranks = Object.fromEntries(Object.keys(modules).map((key, i) => [key, order[i]]));
    ranks.ai.value = 0;
    check(loadConfig(path).aiRank === 0, 'AI navigation visibility saved');
    ranks.ai.value = defaults.aiRank;
    const groups = page => page.children.filter(group => group.name !== 'ripplebar-search');
    const fold = (page, i) => groups(page)[i].children[0].children;
    const placement = groups(appearance)[2].children[0];
    const [displayRow, followMode, followDelay, map, displayStatus, actions] = placement.children;
    const [locate, test] = actions.children;
    check(followMode.selected === 0 && followMode.model[3] === '按需唤出' && displayRow.title === '显示器' &&
        placement.subtitle === map.tooltip_text && placement.subtitle.includes('固定位置') &&
        followDelay.min === 80 && followDelay.max === 1000 && followDelay.step === 5 &&
        followDelay.value === 185 && !followDelay.sensitive, 'fixed mode and pointer dwell defaults');
    const [shortcut, keyCombo, ,guide] = fold(controls, 0);
    const live = {ready:true, allowed:true, primary:right, monitor:right, connector:initial.connector,
        fallback:false, shortcut:'active', shortcutKey:defaults.shortcutKey};
    check(!guide.sensitive && !locate.sensitive && !test.sensitive, 'actions wait for the live session');
    statusChanged(live);
    check(guide.sensitive && test.sensitive && locate.sensitive &&
        displayStatus.subtitle.includes('HDMI-2') && displayStatus.subtitle.includes('主屏'), 'current monitor');
    await locate.signals.get('clicked')();
    await test.signals.get('clicked')();
    await guide.signals.get('clicked')();
    check(requests.join(',') === 'locate,test,guide', 'session controls route to the active extension');
    statusChanged({...live, allowed:false, reason:'fullscreen'});
    check(!locate.sensitive && !test.sensitive && !guide.sensitive && displayStatus.subtitle.includes('全屏'),
        'explain why session actions are blocked');
    statusChanged({...live, shortcut:'conflict'});
    check(shortcut.styles.has('warning') && shortcut.subtitle.includes('Super + Shift + I') &&
        shortcut.subtitle.includes('占用'), 'conflict warns with the attempted combination');
    keyCombo.selected = 1;
    check(!shortcut.styles.has('warning') && shortcut.subtitle.includes('Super + Shift + U') &&
        loadConfig(path).shortcutKey === '<Super><Shift>u', 'shortcut selection clears stale conflict');
    statusChanged({...live, shortcutKey:'<Super><Shift>u'});
    check(shortcut.subtitle.includes('已生效') && shortcut.subtitle.includes('Super + Shift + U'),
        'active shortcut follows the live session');
    shortcut.active = false;
    check(!keyCombo.sensitive && shortcut.subtitle.includes('已关闭'), 'shortcut can be disabled');
    shortcut.active = true;
    keyCombo.selected = 0;
    statusChanged(live);
    const tiles = displayLayout([{id:'DP-2',...left}, {id:'HDMI-2',...right}], 500, 152, 'DP-2', live);
    const [a,b] = tiles;
    check(a.selected && !a.primary && !a.current && !b.selected && b.primary && b.current &&
        a.x + a.width < b.x && a.y < b.y && Math.abs((a.width+6)/(b.width+6) - 1600/1920) < 0.001,
        'negative origin, vertical offset, relative widths and distinct selected/live markers');
    const surface = new Cairo.ImageSurface(Cairo.Format.ARGB32, 500, 152);
    const cr = new Cairo.Context(surface);
    map.draw(map,cr,500,152);
    cr.$dispose();
    followMode.selected = 1;
    check(followDelay.sensitive, 'pointer dwell enabled for Follow pointer');
    followDelay.value = 425;
    map.controller.signals.get('released')(1, a.x+5, a.y+5);
    check(displayRow.selected === 1 && loadConfig(path).connector === 'DP-2' &&
        followMode.selected === 0 && loadConfig(path).followMode === 'fixed' &&
        !followDelay.sensitive && loadConfig(path).followDelay === 425,
        'click a screen to pin placement without forgetting pointer dwell');
    map.controller.signals.get('released')(1, 0, 0);
    check(displayRow.selected === 1,'outside map click has no effect');
    map.controller.signals.get('released')(1, b.x+5, b.y+5);
    check(displayRow.selected === 2 && loadConfig(path).connector === 'HDMI-2', 'reselect HDMI');
    followMode.selected = 2;
    check(!followDelay.sensitive && loadConfig(path).followMode === 'window', 'window mode ignores pointer dwell');
    followMode.selected = 3;
    check(!followDelay.sensitive && placement.subtitle === map.tooltip_text &&
        placement.subtitle.includes('启动屏幕') && displayRow.title === '启动屏幕' &&
        followMode.subtitle.includes('主屏时钟') && followMode.subtitle.includes('副屏顶部中央') &&
        followMode.subtitle.includes('快捷键'), 'summon explains each activation method');
    map.controller.signals.get('released')(1, a.x+5, a.y+5);
    check(displayRow.selected === 1 && loadConfig(path).connector === 'DP-2' && followMode.selected === 3 &&
        loadConfig(path).followMode === 'summon', 'map changes startup display without pinning in summon mode');
    displayRow.selected = 2;
    const beforeSummon = writes;
    statusChanged({...live, monitor:left});
    check(displayRow.selected === 2 && loadConfig(path).connector === 'HDMI-2' && followMode.selected === 3 &&
        displayStatus.subtitle.includes('DP-2') && displayStatus.subtitle.includes('已临时移至其他屏幕') &&
        writes === beforeSummon,
        'the live display can move without rewriting the startup selection');
    statusChanged(live);
    check(!displayStatus.subtitle.includes('已临时移至其他屏幕'), 'returning to the startup display clears temporary status');
    window.visible_page = appearance;
    const [query, results] = appearance.children[0].children[0].children;
    const search = value => {
        query.text = value;
        query.signals.get('search-changed')();
        return results.children;
    };
    check(window.controller.signals.get('key-pressed')(102,0,4) && query.focused && appearance.top,
        'Ctrl+F focuses the search entry');
    check(search('交互 音乐播放 频谱').some(row=>row.title==='实时音乐频谱'), 'index nested controls by page and section');
    search('交互 音乐播放 频谱').find(row=>row.title==='实时音乐频谱').signals.get('activated')();
    check(window.visible_page === controls && groups(controls)[1].children[0].expanded &&
        fold(controls,1)[0].focused && query.text === '' && !results.visible && !loadConfig(path).spectrum,
        'navigate and expand without activating a switch');
    window.visible_page = appearance;
    check(search('测试唤出').some(row=>row.title==='测试唤出'), 'display commands are searchable');
    check(search('按需唤出').some(row => row.title === '跨屏跟随') &&
        search('启动屏幕').some(row => row.title === '启动屏幕'), 'summon and startup display are searchable');
    check(search('液态玻璃').some(row=>row.title==='主题'), 'static choices are searchable');
    check(search('晨雾').some(row=>row.title==='主题') && search('墨影').some(row=>row.title==='主题') &&
        search('双栖').some(row=>row.title==='双岛并行'), 'search for light and adaptive theme names');
    check(search('动画与特效 柔和').some(row=>row.title==='动效手感') &&
        search('双岛流体过渡').some(row=>row.subtitle==='外观 → 动画与特效'),
        'motion profiles and fluid split are indexed in the existing motion section');
    check(search('天气')[0].subtitle === '功能 → 天气', 'weather group takes precedence over a combo choice');
    check(search('智能首页')[0].subtitle === '功能 → 智能首页', 'dashboard controls before navigation choices');
    search('');
    const dashboard = window.children[4].children.map(g=>g.children[0]).find(row=>row.title==='智能首页');
    const [layout, featured, smart] = dashboard.children;
    const widgets = dashboard.children.filter(row => row.max === 7);
    const [presetName, presetList, presetButtons] = dashboard.children.slice(-3);
    const [applyBoard, removeBoard] = presetButtons.children;
    check(layout.model.join() === '重点,等分,紧凑' && layout.selected === 0 && featured.selected === 0 &&
        featured.sensitive && featured.model.join() === ['自动', ...Object.values(dashboardWidgets)].join() &&
        search('等分').some(row => row.title === '首页布局'), 'dashboard layout and featured choices are searchable');
    search('');
    check(smart.active && widgets.length === 7 && widgets.every((row, i) =>
        row.title === Object.values(dashboardWidgets)[i] && row.min === 0 && row.max === 7 && row.value === i+1),
        'seven dashboard widgets with deterministic order');
    smart.active = false;
    widgets[1].value = 0;
    ranks.dashboard.value = 8;
    check(!loadConfig(path).dashboardSmart && !loadConfig(path).dashboardFocus &&
        loadConfig(path).dashboardRank === 8, 'independent dashboard and widget placement');
    featured.selected = 3;
    layout.selected = 2;
    check(!featured.sensitive && loadConfig(path).dashboardFeatured === 'agenda' &&
        loadConfig(path).dashboardLayout === 'compact', 'non-Spotlight layout retains the featured preference');
    presetName.text = 'Workspace 1';
    presetName.signals.get('apply')();
    check(presetList.visible && presetList.model[0] === 'Workspace 1' &&
        savedDashboards(path).get('Workspace 1').dashboardFocus === 0, 'save current dashboard with hidden card');
    presetName.text = 'Workspace 1';
    presetName.signals.get('apply')();
    check(window.toast.title.includes('不重复') && presetList.model.length === 1, 'duplicate names rejected');
    const writesBefore = writes;
    const rendersBefore = previews;
    saveConfig({dashboardLayout:'auto', dashboardFeatured:'weather', dashboardSmart:true,
        dashboardWeather:6, dashboardFocus:4, dashboardFiles:0}, path);
    configChanged(loadConfig(path));
    check(writes === writesBefore && previews === rendersBefore + 1 && layout.selected === 0 &&
        featured.sensitive && featured.selected === 1 && smart.active && widgets[0].value === 6 &&
        widgets[1].value === 4 && widgets[5].value === 0, 'synchronize external dashboard edits once without echoing them');
    configChanged(loadConfig(path));
    check(previews === rendersBefore + 1 && writes === writesBefore, 'unchanged file notifications do not repaint');
    for (let i = 2; i <= 6; i++) {
        presetName.text = 'Workspace ' + i;
        presetName.signals.get('apply')();
    }
    check(presetList.model.length === 5 && window.toast.title.includes('最多保存 5 份'),
        'reject a sixth dashboard in preferences');
    presetList.selected = 0;
    applyBoard.signals.get('clicked')();
    check(writes === writesBefore + 1 && layout.selected === 2 && !featured.sensitive && featured.selected === 3 &&
        !smart.active && widgets[1].value === 0 && widgets[5].value === 6 && loadConfig(path).dashboardRank === 8,
        'applying a dashboard writes once and leaves the navigation rank intact');
    removeBoard.signals.get('clicked')();
    check(!savedDashboards(path).has('Workspace 1') && presetList.model.length === 4 &&
        loadConfig(path).dashboardLayout === 'compact', 'deleting a preset preserves the applied dashboard');
    saveDashboard('External', loadConfig(path), path);
    configChanged(loadConfig(path));
    check(presetList.model.includes('External') && search('External')[0].title === '未找到匹配的设置',
        'external preset changes refresh the list without indexing personal names');
    search('');
    const weather = window.children[4].children.map(g => g.children[0]).find(row => row.title === '天气');
    const [city, unit, online] = weather.children;
    check(!online.active && city.show_apply_button && unit.selected === 0, 'weather starts offline in Celsius');
    const [motion, air, rain, threshold] = weather.children.slice(-4);
    check(!air.active && !rain.active && !air.sensitive && !rain.sensitive && !threshold.sensitive &&
        motion.active && threshold.value === 70 && air.subtitle.includes('Open-Meteo') &&
        air.subtitle.includes('CAMS ENSEMBLE'), 'air quality and precipitation alerts start disabled');
    city.text = '  南京, 中国  ';
    check(loadConfig(path).weatherCity === '', 'editing the city does not submit incomplete searches');
    city.signals.get('apply')();
    check(loadConfig(path).weatherCity === '南京, 中国' && !loadConfig(path).weatherEnabled, 'applying a city does not opt in');
    for (const invalid of ['a'.repeat(81), 'A\u202eB']) {
        city.text = invalid;
        city.signals.get('apply')();
        check(city.text === '南京, 中国' && loadConfig(path).weatherCity === city.text, 'invalid city leaves previous value intact');
    }
    unit.selected = 1;
    online.active = true;
    check(motion.sensitive && air.sensitive && rain.sensitive && !threshold.sensitive, 'show opt-in controls');
    rain.active = true;
    air.active = true;
    threshold.value = 80;
    motion.active = false;
    check(threshold.sensitive && loadConfig(path).weatherAir && loadConfig(path).weatherRain &&
        loadConfig(path).weatherRainThreshold === 80 && !loadConfig(path).weatherMotion, 'weather enhancements persist');
    ranks.weather.value = 0;
    check(!rain.sensitive && !air.sensitive && !motion.sensitive && !threshold.sensitive, 'hidden weather inhibits updates');
    ranks.weather.value = defaults.weatherRank;
    const idle = fold(appearance, 1).find(row => row.title === '空闲显示');
    const home = fold(controls, 0).find(row => row.title === '默认面板');
    idle.selected = idle.model.indexOf('智能首页');
    home.selected = home.model.indexOf('智能首页');
    check(loadConfig(path).idle === 'dashboard' && loadConfig(path).home === 'dashboard',
        'dashboard is available as default panel and idle summary');
    idle.selected = idle.model.indexOf('天气');
    home.selected = home.model.indexOf('天气');
    const edge = controls.children.find(g => g.title === '副屏手势');
    const [edgeHover, edgeDelay, edgeWidth] = edge.children;
    check(edgeHover.title === '屏幕顶部唤出' && edgeHover.active && edgeDelay.value === 260 &&
        edgeWidth.value === 168 && edgeDelay.sensitive && edgeWidth.sensitive, 'secondary display controls');
    check(edgeDelay.min === 100 && edgeDelay.max === 1000 && edgeDelay.step === 10 &&
        edgeWidth.min === 80 && edgeWidth.max === 400 && edgeWidth.step === 8, 'edge gesture ranges');
    edgeDelay.value = 320;
    edgeWidth.value = 216;
    edgeHover.active = false;
    const savedEdge = loadConfig(path);
    check(!savedEdge.edgeHover && !edgeDelay.sensitive && !edgeWidth.sensitive &&
        savedEdge.edgeDelay === 320 && savedEdge.edgeWidth === 216 && savedEdge.clockHover,
        'disabling edge hover preserves the chosen delay, width and primary clock setting');
    const savedWeather = loadConfig(path);
    check(savedWeather.weatherEnabled && savedWeather.weatherUnit === 'f' &&
        savedWeather.idle === 'weather' && savedWeather.home === 'weather', 'weather controls and navigation persist');
    const language = groups(appearance)[0].children[0];
    language.selected = 2;
    check(appearance.title === 'Appearance' && controls.title === 'Interaction' && alerts.title === 'Alerts', 'translated tabs');
    check(followMode.model[followMode.selected] === 'Summon on demand' && displayRow.title === 'Startup display' &&
        placement.subtitle.includes('startup display') && followDelay.value === 425 && !followDelay.sensitive,
        'summon placement survives language changes');
    check(search('features weather TEMPERATURE').some(r=>r.title === 'Temperature unit'),
        'search uses the new language and case-insensitive terms');
    query.signals.get('activate')();
    check(window.visible_page === window.children[4] && weather.expanded && unit.focused,
        'Enter reveals the first match in the selected locale');
    window.visible_page = appearance;
    check(search('南京')[0].title === 'No matching settings', 'city values do not enter search');
    query.signals.get('stop-search')();
    check(!results.visible && !query.text, 'Escape clears the query');
    check(edge.title === 'Secondary display gestures' && edgeHover.title === 'Open at the top edge' &&
        edgeDelay.title === 'Hover delay (ms)' && edgeWidth.title === 'Trigger width (logical pixels)' &&
        !edgeHover.active && edgeDelay.value === 320 && edgeWidth.value === 216, 'edge controls follow language changes');
    check(weather.title === 'Weather' && unit.title === 'Temperature unit' && unit.selected === 1 &&
        city.text === '南京, 中国' && online.title === 'Enable online weather' && online.subtitle.includes('Open-Meteo') &&
        idle.model[idle.selected] === 'Weather', 'weather choices survive language changes');
    check(dashboard.title === 'Dashboard' && widgets[1].value === 0 && !smart.active && threshold.value === 80,
        'dashboard order, weather alert threshold and labels survive language changes');
    check(layout.title === 'Dashboard layout' && layout.model[layout.selected] === 'Compact' &&
        featured.title === 'Featured card' && featured.model[featured.selected] === 'Agenda' &&
        !featured.sensitive && presetList.title === 'Saved dashboard presets' && presetList.model.length === 5,
        'dashboard presentation and saved layouts survive a language change');
    const selected = {name:'Oslo', query:'Oslo', latitude:59.91, longitude:10.75};
    configChanged({...loadConfig(path),weatherLocation:JSON.stringify(selected),
        weatherCity:'Oslo',weatherCities:JSON.stringify([selected])});
    check(city.text==='Oslo' && search('Oslo')[0].title==='No matching settings',
        'external city changes update the selector without entering the search index');
    search('');
    check(fold(appearance,1)[0].model[1] === 'B · Stacked', 'translated choices');
    const theme=fold(appearance,4).find(row=>row.title==='Theme');
    const duet=fold(appearance,1).find(row=>row.title==='Dual islands');
    const movement = groups(appearance).map(g => g.children[0]).find(row => row.title === 'Motion and effects');
    const profile = movement.children.find(row => row.title === 'Motion profile');
    const fluid = movement.children.find(row => row.title === 'Fluid transitions for dual islands');
    const animate = movement.children.find(row => row.title === 'Spring animation and waveform');
    const reduced = movement.children.find(row => row.title === 'Reduced motion');
    const speed = movement.children.find(row => row.title === 'Animation speed (%)');
    check(profile.model.join() === 'Balanced,Soft,Snappy' && profile.selected === 0 && profile.sensitive &&
        fluid.sensitive && fluid.active && !reduced.active && animate.active, 'balanced motion controls by default');
    search('Snappy')[0].signals.get('activated')();
    check(movement.expanded && profile.focused && profile.selected === 0, 'search reveals profile without changing it');
    profile.selected = 1;
    fluid.active = false;
    check(loadConfig(path).motionProfile === 'soft' && !loadConfig(path).fluidSplit &&
        loadConfig(path).duet && speed.value === 100, 'fluid transition opt-out keeps both islands and animation speed');
    duet.active = false;
    check(!fluid.sensitive && profile.sensitive && !fluid.active, 'only fluid split depends on dual islands');
    duet.active = true;
    check(fluid.sensitive && !fluid.active, 'restoring dual islands preserves fluid transition preference');
    for (const [row, off] of [[animate, false], [reduced, true]]) {
        row.active = off;
        check(!profile.sensitive && !fluid.sensitive && profile.selected === 1 && !fluid.active &&
            speed.sensitive !== false && duet.sensitive !== false, 'suppress new motion controls without discarding values');
        row.active = !off;
        check(profile.sensitive && fluid.sensitive && !fluid.active, 'restore motion controls');
    }
    const beforeMotion = writes;
    saveConfig({motionProfile:'snappy', fluidSplit:true, duet:false, motionSpeed:1.2}, path);
    configChanged(loadConfig(path));
    check(writes === beforeMotion && profile.selected === 2 && fluid.active && !fluid.sensitive &&
        !duet.active && speed.value === 120, 'synchronize external motion edits without writing back');
    applied({duet:true, motionSpeed:1, motionProfile:'soft', fluidSplit:false});
    check(duet.active && profile.selected === 1 && fluid.sensitive && !fluid.active && speed.value === 100,
        'appearance preset restores the two motion preferences');
    check(theme.model.includes('Adaptive') && theme.model.includes('Vinyl') &&
        theme.model[6] === 'Morning Mist' && duet.active && duet.subtitle.includes('Ink') &&
        duet.subtitle.includes('Twin Islands'), 'new theme controls');
    const finish=fold(appearance,4).find(row=>row.title==='Glass finish');
    theme.selected=theme.model.indexOf('Liquid Glass');
    check(finish.visible && loadConfig(path).theme==='liquid','glass controls visible');
    finish.selected=0;
    check(loadConfig(path).liquidTone==='airy','save liquid tone');
    theme.selected = theme.model.indexOf('Morning Mist');
    check(!finish.visible && loadConfig(path).theme === 'mist' && loadConfig(path).liquidTone === 'airy',
        'Morning Mist is independent of liquid glass finishes');
    const spectrum=fold(controls,1).find(row=>row.title==='Live music spectrum');
    check(!spectrum.active,'spectrum requires opt-in');
    spectrum.active=true;
    check(loadConfig(path).spectrum,'enable output monitor');
    theme.selected=theme.model.indexOf('Vinyl');
    check(!finish.visible,'hide unrelated glass controls');
    duet.active=false;
    check(loadConfig(path).theme==='vinyl'&&!loadConfig(path).duet,'theme settings persist');
    check(loadConfig(path).layout === 'stacked' && loadConfig(path).connector === 'HDMI-2', 'retain configuration');
    applied({theme:'adaptive', duet:true, followSystem:true, lightTheme:'vinyl',colorMode:'custom',accentColor:'#aabbee'});
    check(loadConfig(path).followSystem && theme.selected===0 && duet.active && previews>0 &&
        profile.selected === 1 && !fluid.active, 'apply old appearance preset without replacing new motion preferences');
    const light = fold(appearance,4).find(row => row.title === 'Light mode theme');
    applied({theme:'liquid', duet:true, followSystem:true, lightTheme:'mist', liquidTone:'mist'});
    check(light.visible && light.selected === 6 && finish.visible && finish.selected === 1 &&
        loadConfig(path).lightTheme === 'mist' && loadConfig(path).theme === 'liquid',
        'presets restore a light Morning Mist theme and a dark liquid glass finish');
    theme.selected = 0;
    check(!finish.visible && search('morning mist').some(row=>row.title==='Light mode theme'),
        'light and dark theme controls remain searchable');
    search('');
    const display = fold(appearance,2)[0];
    const [scope, preset, expanded, compact, notice, inherit, fit] = fold(appearance,3);
    check(scope.selected===2 && preset.selected===1 && expanded.value===125 &&
        compact.value===100 && notice.value===115 && fit.active, 'sizes on selected monitor');
    const beforeDisplaySync = writes;
    saveConfig({connector:'DP-2', followMode:'pointer', followDelay:320}, path);
    configChanged(loadConfig(path));
    check(display.selected === 1 && scope.selected === 1 && display.title === 'Display' &&
        followMode.selected === 1 && followDelay.sensitive && followDelay.value === 320,
        'external placement updates an editor still linked to the selected display');
    saveConfig({connector:'HDMI-2', followMode:'summon'}, path);
    configChanged(loadConfig(path));
    check(display.selected === 2 && scope.selected === 2 && writes === beforeDisplaySync &&
        !followDelay.sensitive && followDelay.value === 320, 'external placement updates never echo into config');
    preset.selected = 2;
    notice.value = 120;
    check(expanded.value===140 && inherit.visible && loadConfig(path).displayScales['HDMI-2'].noticeScale===1.2,
        'preset changes expanded size only');
    scope.selected = 1;
    check(expanded.value===125 && notice.value===115 && display.selected===2, 'independent scope');
    preset.selected = 3;
    check(expanded.focused,'custom preset focuses size control');
    saveConfig({displayScales: {...loadConfig(path).displayScales, 'HDMI-2': {scale:1.5,noticeScale:1.2}}}, path);
    expanded.value = 155;
    check(preset.selected===3 && loadConfig(path).displayScales['DP-2'].scale===1.55,'custom scale');
    connectors = ['DP-2'];
    monitors.signals.get('items-changed')();
    check(display.model[2].includes('disconnected') && expanded.value===155, 'hot unplug retains target');
    statusChanged({...live, primary:left, monitor:left, fallback:true});
    check(displayStatus.subtitle.includes('DP-2') && displayStatus.subtitle.includes('disconnected') &&
        !outputs['HDMI-2'].signals.has('notify::geometry'), 'primary fallback and unplugged monitor cleanup');
    connectors = ['HDMI-2','DP-2'];
    monitors.signals.get('items-changed')();
    check(scope.selected===2 && display.selected===1 && expanded.value===155, 'reordered monitors');
    display.selected = 2;
    display.selected = 1;
    check(scope.selected===1 && expanded.value===150 && notice.value===120, 'retain concurrent HDMI edits while editing DP');
    inherit.signals.get('clicked')();
    check(!inherit.visible && notice.value===115 && expanded.value===125 &&
        loadConfig(path).displayScales['DP-2'].scale===1.55, 'reset only one screen');
    scope.selected = 0;
    preset.selected = 0;
    compact.value = 90;
    check(loadConfig(path).scale===1 && loadConfig(path).compactScale===0.9, 'global sizes');
    scope.selected = 2;
    check(expanded.value===155 && compact.value===90, 'partial display override');
    const beforeSizes = writes;
    saveConfig({connector:'', autoFit:false, compactScale:0.95, displayScales:{
        'DP-2':{scale:1.35}, 'HDMI-2':{noticeScale:1.3}, 'USB-C-4':{compactScale:1.2},
    }}, path);
    configChanged(loadConfig(path));
    check(display.selected === 0 && scope.selected === 2 && expanded.value === 135 && compact.value === 95 &&
        !fit.active && scope.model[3].includes('USB-C-4') && writes === beforeSizes,
        'reload global and per-display sizes without switching an independent size editor');
    saveConfig({displayScales:{'DP-2':{scale:1.55}, 'USB-C-4':null}}, path);
    configChanged(loadConfig(path));
    check(expanded.value === 155 && scope.model.length === 3 && writes === beforeSizes,
        'profile-only changes update sizes and remove stale disconnected outputs');
    notice.value = 125;
    const profilesAfterEdit = loadConfig(path).displayScales;
    check(profilesAfterEdit['HDMI-2'].noticeScale === 1.3 && profilesAfterEdit['DP-2'].scale === 1.55 &&
        profilesAfterEdit['DP-2'].noticeScale === 1.25, 'editing one size preserves concurrent overrides on both displays');
    const [enabled, claudeAuto, manual, used] = fold(ai,2);
    const [,chatAuto,chatManual,chatValue,refresh] = fold(ai,3);
    check(refresh.sensitive && refresh.label === 'Refresh Codex limits', 'opt-in refresh');
    await refresh.signals.get('clicked')();
    check(window.toast.title === 'Codex limits updated' && refresh.sensitive, 'refresh success');
    executable = '/usr/bin/false';
    await refresh.signals.get('clicked')();
    check(window.toast.title.startsWith('Check the Codex CLI') && refresh.sensitive, 'refresh failure');
    chatManual.active = true;
    chatValue.value = 86;
    check(!refresh.sensitive, 'manual mode disables online queries');
    chatAuto.active = true;
    check(loadConfig(path).ChatGPTAuto && !loadConfig(path).ChatGPTManual &&
        !chatManual.sensitive && refresh.sensitive && !chatValue.sensitive, 'automatic replaces manual');
    chatAuto.active = false;
    check(chatManual.sensitive && loadConfig(path).ChatGPTPercent === 86, 'manual value preserved');
    const toggleHook = async value => {
        claudeAuto.active = value;
        for (let i = 0; !claudeAuto.sensitive && i < 100; i++)
            await new Promise(resolve => GLib.timeout_add(GLib.PRIORITY_DEFAULT, 10, () => {
                resolve();
                return GLib.SOURCE_REMOVE;
            }));
        check(claudeAuto.sensitive, 'hook operation completed');
    };
    await toggleHook(true);
    check(!claudeAuto.active && !loadConfig(path).ClaudeAuto, 'failed hook restores switch');
    executable = '/usr/bin/true';
    await toggleHook(true);
    check(claudeAuto.active && !manual.sensitive && loadConfig(path).ClaudeAuto, 'hook connected');
    await toggleHook(false);
    check(!loadConfig(path).ClaudeAuto && manual.sensitive, 'hook disconnected');
    const [,deepAuto,,,password,deepRefresh] = fold(ai,5);
    password.text = 'example-key';
    check(search(password.text)[0].title === 'No matching settings', 'credential values never enter search');
    search('');
    await password.signals.get('apply')();
    check(password.text === '' && window.toast.title === 'Saved to the system keyring' &&
        !new TextDecoder().decode(GLib.file_get_contents(path)[1]).includes('example-key'), 'keyring save');
    check(!deepRefresh.sensitive, 'balance query requires opt-in');
    deepAuto.active = true;
    await deepRefresh.signals.get('clicked')();
    check(window.toast.title==='API balance updated', 'balance refresh');
    const refreshAll = groups(ai)[1].children[0];
    await refreshAll.signals.get('clicked')();
    check(window.toast.title==='Updated' && refreshAll.sensitive,'refresh all connected sources');
    const deepRows=fold(ai,5);
    deepRows[6].value=30;
    deepRows[7].value=7;
    check(loadConfig(path).DeepSeekLowCny===30 && loadConfig(path).DeepSeekLowUsd===7,'currency-specific alerts');
    check(!used.sensitive && enabled.active, 'manual entry disabled by default');
    manual.active = true;
    used.value = 73;
    groups(ai)[0].children[0].selected = 0;
    language.selected = 4;
    const saved = loadConfig(path);
    check(used.sensitive && saved.ClaudePercent === 73 && saved.ClaudeManual && saved.aiLayout === 'list', 'AI preferences persisted');
    check(controls.title === '操作' && saved.language === 'ja' && saved.effect === 'jelly', 'live language change');
    check(profile.model[1] === 'やわらか' && profile.selected === 1 && saved.motionProfile === 'soft' &&
        !saved.fluidSplit, 'translation preserves the selected profile and split settings');
    check(preset.model[3]==='カスタム' && scope.selected===2 && expanded.value===155 &&
        saved.displayScales['DP-2'].scale===1.55, 'language change keeps monitor sizes');
    controls.children.at(-1).children[0].signals.get('clicked')();
    check(loadConfig(path).language === 'system' && !used.sensitive && used.value === 0, 'restore defaults');
    check(profile.selected === 0 && profile.sensitive && fluid.active && fluid.sensitive && duet.active &&
        loadConfig(path).motionProfile === 'balanced' && loadConfig(path).fluidSplit, 'restore motion defaults');
    check(edgeHover.active && edgeDelay.sensitive && edgeWidth.sensitive &&
        edgeDelay.value === 260 && edgeWidth.value === 168, 'restore secondary display gestures');
    check(followMode.selected === 0 && !followDelay.sensitive && followDelay.value === 185 &&
        loadConfig(path).followMode === 'fixed' && loadConfig(path).followDelay === 185,
        'restore default placement and pointer dwell');
    check(!online.active && city.text === '' && unit.selected === 0 && !loadConfig(path).weatherEnabled,
        'restore disables weather requests and clears the city');
    check(!air.active && !rain.active && !threshold.sensitive && motion.active && threshold.value===70 &&
        !loadConfig(path).weatherCities && smart.active && widgets[1].value===2 &&
        layout.selected === 0 && featured.selected === 0 && featured.sensitive &&
        ranks.dashboard.value===1 && ranks.music.value===2 && ranks.files.value===3 && ranks.weather.value===13,
        'restore removes recent cities and resets weather and dashboard preferences');
    check(preset.selected===1 && expanded.value===125 && compact.value===100 && scope.selected===0 &&
        !Object.keys(loadConfig(path).displayScales).length,'restore default sizes and clear overrides');
    window.signals.get('close-request')();
    configChanged({...saved, weatherCity:'Closed window', dashboardLayout:'grid', dashboardFeatured:'agenda'});
    check(city.text === '' && layout.selected === 0 && featured.selected === 0,
        'queued city and dashboard changes are ignored after preferences close');
    check(stopped && configStopped && !monitors.signals.has('items-changed') &&
        !Object.values(outputs).some(m=>m.signals.has('notify::geometry')), 'session and monitor listeners removed');
    print('Preferences search, display map, shortcuts, translation callbacks and AI controls passed');
} finally {
    Gio.File.new_for_path(path).delete(null);
    Gio.File.new_for_path(dir).delete(null);
}
