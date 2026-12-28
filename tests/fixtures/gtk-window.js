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
for (const [key, lang] of [[1, 'zh-CN'], [3, 'zh-TW'], [4, 'ja'], [5, 'ko'], [2, 'en']]) {
    language.selected = key;
    const saved = loadConfig();
    if (saved.language !== lang || saved.connector !== 'HDMI-2' || saved.home !== 'last')
        throw new Error('Language change lost settings');
}
if (!(window instanceof Gtk.Window))
    throw new Error('GTK window missing');
window.destroy();
print('Real libadwaita window and language changes passed');
