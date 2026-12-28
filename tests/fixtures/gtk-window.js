import Adw from 'gi://Adw';
import Gtk from 'gi://Gtk?version=4.0';
import Prefs from './prefs.js';
import {loadConfig, saveConfig} from './config.js';

Adw.init();
saveConfig({language: 'en', connector: 'HDMI-2', home: 'last'});
const window = new Adw.PreferencesWindow();
new Prefs().fillPreferencesWindow(window);
function* walk(widget) {
    yield widget;
    for (let child = widget.get_first_child(); child; child = child.get_next_sibling())
        yield* walk(child);
}
const language = [...walk(window)].find(w => w instanceof Adw.ComboRow && w.title === 'Language');
if (!language)
    throw new Error('Language selector missing');
const rows = [...walk(window)];
const preset = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Expanded preset');
const expanded = rows.find(w => w instanceof Adw.SpinRow && w.title === 'Expanded size (%)');
if (!preset || !expanded || preset.selected !== 1 || expanded.value !== 125)
    throw new Error('Default size missing');
preset.selected = 2;
if (expanded.value !== 140 || loadConfig().displayScales['HDMI-2']?.scale !== 1.4)
    throw new Error('Display preset failed');
expanded.value = 160;
if (preset.selected !== 3 || loadConfig().displayScales['HDMI-2']?.scale !== 1.6)
    throw new Error('Custom size failed');
for (const [key, lang] of [[1, 'zh-CN'], [3, 'zh-TW'], [4, 'ja'], [5, 'ko'], [2, 'en']]) {
    language.selected = key;
    const saved = loadConfig();
    if (saved.language !== lang || saved.connector !== 'HDMI-2' || saved.home !== 'last' ||
        expanded.value !== 160 || saved.displayScales['HDMI-2']?.scale !== 1.6)
        throw new Error('Language change lost settings');
}
if (!(window instanceof Gtk.Window))
    throw new Error('GTK window missing');
window.destroy();
print('Real libadwaita window and language changes passed');
