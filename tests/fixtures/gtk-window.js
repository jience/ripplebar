import Adw from 'gi://Adw';
import Gtk from 'gi://Gtk?version=4.0';
import GLib from 'gi://GLib';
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
const order = rows.filter(w => w instanceof Adw.SpinRow && w.adjustment.upper === 12);
if (order.length !== 12 || !order.some(w => w.title === 'Weather'))
    throw new Error('Expected twelve navigation rows including weather');
const edge = rows.find(w => w instanceof Adw.SwitchRow && w.title === 'Open at the top edge');
const delay = rows.find(w => w instanceof Adw.SpinRow && w.title === 'Hover delay (ms)');
const width = rows.find(w => w instanceof Adw.SpinRow && w.title === 'Trigger width (logical pixels)');
if (!edge?.active || delay?.value !== 260 || width?.value !== 168)
    throw new Error('Secondary display gesture defaults missing');
edge.active = false;
if (delay.sensitive || width.sensitive || loadConfig().edgeHover)
    throw new Error('Turning off top edge hover did not disable both controls');
edge.active = true;
const unit = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Temperature unit');
if (!unit || unit.selected !== 0 || loadConfig().weatherEnabled)
    throw new Error('Weather must use Celsius and start offline');
unit.selected = 1;
if (loadConfig().weatherUnit !== 'f')
    throw new Error('Weather unit did not persist');
const picture = rows.find(w => w instanceof Gtk.Picture && w.name === 'island-preview');
const apps = rows.filter(w => w instanceof Adw.ComboRow && /^App [1-6]$/.test(w.title));
if (apps.length !== 6 || !apps.every(w => w.enable_search))
    throw new Error('Launcher selectors missing');
const theme = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Theme');
const finish = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Glass finish');
theme.selected = theme.model.get_n_items()-1;
if (!finish.visible || loadConfig().theme !== 'liquid')
    throw new Error('Liquid theme controls did not appear');
if (!picture || !rows.some(w => w instanceof Adw.ExpanderRow))
    throw new Error('Preview or expandable groups missing');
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
window.present();
const loop = new GLib.MainLoop(null, false);
const guard = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 6000, () => {
    loop.quit();
    return GLib.SOURCE_REMOVE;
});
picture.connect('notify::paintable', () => loop.quit());
if (!picture.paintable)
    loop.run();
if (picture.paintable?.get_intrinsic_width() !== 832)
    throw new Error('Preferences did not display the native preview');
GLib.source_remove(guard);
window.close();
print('Real libadwaita window and language changes passed');
