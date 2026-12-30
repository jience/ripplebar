// Exercise preferences callbacks using real GJS configuration and synchronous widget notifications.
// No compositor, session bus or user's configuration is required.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import {choices, defaults, loadConfig, providers, modules, saveConfig, sizeKeys} from '../extension/config.js';
import {translator} from '../extension/i18n.js';

function check(ok, message) {
    if (!ok)
        throw new Error(message);
}

class Widget {
    children = [];
    signals = new Map();
    constructor(props) { Object.assign(this, props); }
    connect(key, fn) {
        const previous = this.signals.get(key);
        this.signals.set(key, () => { previous?.(); return fn(); });
    }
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
    monitors.get_item = i => ({get_connector: () => connectors[i],
        get_geometry: () => ({width: 1920, height: 1080})});
    monitors.disconnect = () => monitors.signals.delete('items-changed');
    let applied, previews = 0;
    const variables = {
        mountLooks: (_group, _current, apply) => { applied = apply; },
        mountPreview: () => ({refresh() { previews++; }, localize() {}, show() {}}),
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
        Adw: Object.fromEntries(['PreferencesGroup', 'PreferencesPage', 'SwitchRow', 'SpinRow',
            'ComboRow', 'EntryRow', 'PasswordEntryRow', 'ExpanderRow', 'Toast'].map(key => [key, Widget])),
        Gtk: {Button: Widget, Align: {}, StringList: {new: labels => labels}},
        Gdk: {Display: {get_default: () => ({get_monitors: () => monitors})}},
        GObject, moduleUrl: prefs.get_uri(), ExtensionPreferences: class {}, choices, defaults, providers, modules, translator, sizeKeys,
        loadConfig: () => loadConfig(path), saveConfig: changes => saveConfig(changes, path),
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
    check(order.length === 12 && order.every((r,i) => r.title === Object.values(modules)[i]), 'all navigation rows including weather');
    order[7].value = 0;
    check(loadConfig(path).aiRank === 0, 'AI navigation visibility saved');
    order[7].value = 8;
    const fold = (page, i) => page.children[i].children[0].children;
    const weather = window.children[4].children.map(g => g.children[0]).find(row => row.title === '天气');
    const [city, unit, online] = weather.children;
    check(!online.active && city.show_apply_button && unit.selected === 0, 'weather starts offline in Celsius');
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
    const idle = fold(appearance, 1).find(row => row.title === '空闲显示');
    idle.selected = idle.model.indexOf('天气');
    const home = fold(controls, 0).find(row => row.title === '默认面板');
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
    const language = appearance.children[0].children[0];
    language.selected = 2;
    check(appearance.title === 'Appearance' && controls.title === 'Interaction' && alerts.title === 'Alerts', 'translated tabs');
    check(edge.title === 'Secondary display gestures' && edgeHover.title === 'Open at the top edge' &&
        edgeDelay.title === 'Hover delay (ms)' && edgeWidth.title === 'Trigger width (logical pixels)' &&
        !edgeHover.active && edgeDelay.value === 320 && edgeWidth.value === 216, 'edge controls follow language changes');
    check(weather.title === 'Weather' && unit.title === 'Temperature unit' && unit.selected === 1 &&
        city.text === '南京, 中国' && online.title === 'Enable online weather' && online.subtitle.includes('Open-Meteo') &&
        idle.model[idle.selected] === 'Weather', 'weather choices survive language changes');
    check(fold(appearance,1)[0].model[1] === 'B · Stacked', 'translated choices');
    const theme=fold(appearance,4).find(row=>row.title==='Theme');
    const duet=fold(appearance,1).find(row=>row.title==='Dual islands');
    check(theme.model.includes('Adaptive')&&theme.model.includes('Vinyl')&&duet.active,'new theme controls');
    const finish=fold(appearance,4).find(row=>row.title==='Glass finish');
    theme.selected=theme.model.indexOf('Liquid Glass');
    check(finish.visible && loadConfig(path).theme==='liquid','glass controls visible');
    finish.selected=0;
    check(loadConfig(path).liquidTone==='airy','save liquid tone');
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
    check(loadConfig(path).followSystem && theme.selected===0 && duet.active && previews>0, 'apply appearance');
    const display = fold(appearance,2)[0];
    const [scope, preset, expanded, compact, notice, inherit, fit] = fold(appearance,3);
    check(scope.selected===2 && preset.selected===1 && expanded.value===125 &&
        compact.value===100 && notice.value===115 && fit.active, 'sizes on selected monitor');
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
    await password.signals.get('apply')();
    check(password.text === '' && window.toast.title === 'Saved to the system keyring' &&
        !new TextDecoder().decode(GLib.file_get_contents(path)[1]).includes('example-key'), 'keyring save');
    check(!deepRefresh.sensitive, 'balance query requires opt-in');
    deepAuto.active = true;
    await deepRefresh.signals.get('clicked')();
    check(window.toast.title==='API balance updated', 'balance refresh');
    const refreshAll = ai.children[1].children[0];
    await refreshAll.signals.get('clicked')();
    check(window.toast.title==='Updated' && refreshAll.sensitive,'refresh all connected sources');
    const deepRows=fold(ai,5);
    deepRows[6].value=30;
    deepRows[7].value=7;
    check(loadConfig(path).DeepSeekLowCny===30 && loadConfig(path).DeepSeekLowUsd===7,'currency-specific alerts');
    check(!used.sensitive && enabled.active, 'manual entry disabled by default');
    manual.active = true;
    used.value = 73;
    ai.children[0].children[0].selected = 0;
    language.selected = 4;
    const saved = loadConfig(path);
    check(used.sensitive && saved.ClaudePercent === 73 && saved.ClaudeManual && saved.aiLayout === 'list', 'AI preferences persisted');
    check(controls.title === '操作' && saved.language === 'ja' && saved.effect === 'jelly', 'live language change');
    check(preset.model[3]==='カスタム' && scope.selected===2 && expanded.value===155 &&
        saved.displayScales['DP-2'].scale===1.55, 'language change keeps monitor sizes');
    controls.children.at(-1).children[0].signals.get('clicked')();
    check(loadConfig(path).language === 'system' && !used.sensitive && used.value === 0, 'restore defaults');
    check(edgeHover.active && edgeDelay.sensitive && edgeWidth.sensitive &&
        edgeDelay.value === 260 && edgeWidth.value === 168, 'restore secondary display gestures');
    check(!online.active && city.text === '' && unit.selected === 0 && !loadConfig(path).weatherEnabled,
        'restore disables weather requests and clears the city');
    check(preset.selected===1 && expanded.value===125 && compact.value===100 && scope.selected===0 &&
        !Object.keys(loadConfig(path).displayScales).length,'restore default sizes and clear overrides');
    window.signals.get('close-request')();
    check(!monitors.signals.has('items-changed'),'monitor listener removed');
    print('Preferences layout, translation callbacks and AI controls passed');
} finally {
    Gio.File.new_for_path(path).delete(null);
    Gio.File.new_for_path(dir).delete(null);
}
