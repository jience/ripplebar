// Exercise preferences callbacks using real GJS configuration and synchronous widget notifications.
// No compositor, session bus or user's configuration is required.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import {choices, defaults, loadConfig, providers, modules, saveConfig} from '../extension/config.js';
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
    set_default_size() {}
    add_toast(child) { this.toast = child; }
    bind_property(key, other, prop) {
        this.binding = () => { other[prop] = this[key]; };
        this.binding();
    }
    set model(value) { this._model = value; this.selected = 0; }
    get model() { return this._model; }
    static new_with_range() { return new Widget(); }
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
    const variables = {
        Gio: {
            SubprocessFlags: Gio.SubprocessFlags,
            Subprocess: Gio.Subprocess,
            File: {new_for_uri: () => ({get_parent: () => ({
                get_child: () => ({query_exists: () => true, get_path: () => executable}),
            })})},
        },
        Adw: Object.fromEntries(['PreferencesGroup', 'PreferencesPage', 'SwitchRow', 'SpinRow',
            'ComboRow', 'EntryRow', 'Toast'].map(key => [key, Widget])),
        Gtk: {Button: Widget, Align: {}, StringList: {new: labels => labels}},
        Gdk: {Display: {get_default: () => ({get_monitors: () => ({get_n_items: () => 0})})}},
        GObject, moduleUrl: prefs.get_uri(), ExtensionPreferences: class {}, choices, defaults, providers, modules, translator,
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
    const language = appearance.children[0].children[0];
    language.selected = 2;
    check(appearance.title === 'Appearance' && controls.title === 'Interaction' && alerts.title === 'Alerts', 'translated tabs');
    check(appearance.children[1].children[0].model[1] === 'B · Stacked', 'translated choices');
    const theme=appearance.children[1].children.find(row=>row.title==='Theme');
    const duet=appearance.children[1].children.find(row=>row.title==='Dual islands');
    check(theme.model.includes('Adaptive')&&theme.model.includes('Vinyl')&&duet.active,'new theme controls');
    theme.selected=theme.model.indexOf('Vinyl');
    duet.active=false;
    check(loadConfig(path).theme==='vinyl'&&!loadConfig(path).duet,'theme settings persist');
    check(loadConfig(path).layout === 'stacked' && loadConfig(path).connector === 'HDMI-2', 'retain configuration');
    const [enabled, manual, used] = ai.children[1].children;
    const [,chatManual,,refresh] = ai.children[2].children;
    check(refresh.sensitive && refresh.label === 'Refresh Codex limits', 'opt-in refresh');
    await refresh.signals.get('clicked')();
    check(window.toast.title === 'Codex limits updated' && refresh.sensitive, 'refresh success');
    executable = '/usr/bin/false';
    await refresh.signals.get('clicked')();
    check(window.toast.title.startsWith('Check the Codex CLI') && refresh.sensitive, 'refresh failure');
    chatManual.active = true;
    check(!refresh.sensitive, 'manual mode disables online queries');
    check(!used.sensitive && enabled.active, 'manual entry disabled by default');
    manual.active = true;
    used.value = 73;
    ai.children[0].children[0].selected = 0;
    language.selected = 4;
    const saved = loadConfig(path);
    check(used.sensitive && saved.ClaudePercent === 73 && saved.ClaudeManual && saved.aiLayout === 'list', 'AI preferences persisted');
    check(controls.title === '操作' && saved.language === 'ja' && saved.effect === 'jelly', 'live language change');
    controls.children.at(-1).children[0].signals.get('clicked')();
    check(loadConfig(path).language === 'system' && !used.sensitive && used.value === 0, 'restore defaults');
    print('Preferences layout, translation callbacks and AI controls passed');
} finally {
    Gio.File.new_for_path(path).delete(null);
    Gio.File.new_for_path(dir).delete(null);
}
