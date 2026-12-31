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
const map = rows.find(w => w instanceof Gtk.DrawingArea && w.name === 'ripplebar-displays');
const locate = rows.find(w => w instanceof Gtk.Button && w.label === 'Locate island');
const guide = rows.find(w => w instanceof Gtk.Button && w.label === 'Replay introduction');
if (!map || map.content_height < 120 || !locate || !guide)
    throw new Error('Monitor map or session actions missing');
const display = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Display');
const follow = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Display behavior');
const dwell = rows.find(w => w instanceof Adw.SpinRow && w.title === 'Pointer dwell across displays (ms)');
if (!display || follow?.model.get_string(3) !== 'Summon on demand' || follow.selected !== 0 ||
    dwell?.value !== 185 || dwell.sensitive || dwell.adjustment.step_increment !== 5)
    throw new Error('Display behavior or pointer dwell defaults missing');
follow.selected = 1;
if (!dwell.sensitive)
    throw new Error('Follow pointer did not enable dwell');
dwell.value = 315;
follow.selected = 3;
if (dwell.sensitive || display.title !== 'Startup display' || !follow.subtitle?.includes('shortcut') ||
    loadConfig().followMode !== 'summon' || loadConfig().followDelay !== 315)
    throw new Error('Summon settings did not persist');
const appearance = rows.find(w => w instanceof Adw.PreferencesPage && w.title === 'Appearance');
window.visible_page = appearance;
const search = [...walk(appearance)].find(w => w instanceof Gtk.SearchEntry && w.name === 'ripplebar-query');
if (!search || !search.placeholder_text.includes('Ctrl+F'))
    throw new Error('Cross-page preferences search missing');
const order = rows.filter(w => w instanceof Adw.SpinRow && w.adjustment.upper === 13);
if (order.length !== 13 || !order.some(w => w.title === 'Weather') || !order.some(w => w.title === 'Dashboard'))
    throw new Error('Expected thirteen navigation rows including Weather and Dashboard');
const widgets = rows.filter(w => w instanceof Adw.SpinRow && w.adjustment.upper === 7);
const smart = rows.find(w => w instanceof Adw.SwitchRow && w.title === 'Smart ordering');
if (!smart?.active || widgets.length !== 7 || widgets[0].title !== 'Weather' || widgets[1].title !== 'Focus timer')
    throw new Error('Missing dashboard controls');
widgets[0].value = 0;
smart.active = false;
if (loadConfig().dashboardWeather !== 0 || loadConfig().dashboardSmart || loadConfig().weatherRank !== 13 ||
    loadConfig().dashboardRank !== 1 || loadConfig().musicRank !== 2 || loadConfig().filesRank !== 3)
    throw new Error('Dashboard visibility changed navigation order');
const layout = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Dashboard layout');
const featured = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Featured card');
const boardName = rows.find(w => w instanceof Adw.EntryRow && w.title?.startsWith('Name a dashboard preset'));
const boardList = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Saved dashboard presets');
if (layout?.model.get_string(0) !== 'Spotlight' || featured?.model.get_n_items() !== 8 ||
    !featured.sensitive || !boardName || !boardList || boardList.visible)
    throw new Error('Dashboard presets or featured card selector missing');
featured.selected = 3;
layout.selected = 1;
boardName.text = 'Work';
boardName.emit('apply');
if (featured.sensitive || loadConfig().dashboardLayout !== 'grid' || loadConfig().dashboardFeatured !== 'agenda' ||
    !boardList.visible || boardList.model.get_string(0) !== 'Work')
    throw new Error('Dashboard layout and preset did not persist');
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
const air = rows.find(w => w instanceof Adw.SwitchRow && w.title === 'Show air quality (US AQI)');
const rain = rows.find(w => w instanceof Adw.SwitchRow && w.title === 'Precipitation alerts for the next hour');
const threshold = rows.find(w => w instanceof Adw.SpinRow && w.title === 'Precipitation threshold (%)');
if (!air || !rain || air.active || rain.active || threshold?.value !== 70 || threshold.sensitive)
    throw new Error('Air quality and precipitation alerts must require opt-in');
if (!unit || unit.selected !== 0 || loadConfig().weatherEnabled)
    throw new Error('Weather must use Celsius and start offline');
unit.selected = 1;
if (loadConfig().weatherUnit !== 'f')
    throw new Error('Weather unit did not persist');
const picture = rows.find(w => w instanceof Gtk.Picture && w.name === 'island-preview');
const profile = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Motion profile');
const fluid = rows.find(w => w instanceof Adw.SwitchRow && w.title === 'Fluid transitions for dual islands');
const duet = rows.find(w => w instanceof Adw.SwitchRow && w.title === 'Dual islands');
const reduced = rows.find(w => w instanceof Adw.SwitchRow && w.title === 'Reduced motion');
if (profile?.model.get_string(0) !== 'Balanced' || profile.selected !== 0 || !fluid?.active || !fluid.sensitive)
    throw new Error('Motion controls missing or incorrect defaults');
profile.selected = 1;
fluid.active = false;
if (!duet.active || loadConfig().motionProfile !== 'soft' || loadConfig().fluidSplit)
    throw new Error('Motion edits changed the dual layout or did not persist');
duet.active = false;
if (fluid.sensitive || !profile.sensitive)
    throw new Error('Only the fluid transition depends on the dual layout');
duet.active = true;
reduced.active = true;
if (fluid.sensitive || profile.sensitive)
    throw new Error('Reduced motion should suppress motion controls');
reduced.active = false;
const apps = rows.filter(w => w instanceof Adw.ComboRow && /^App [1-6]$/.test(w.title));
if (apps.length !== 6 || !apps.every(w => w.enable_search))
    throw new Error('Launcher selectors missing');
const theme = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Theme');
const finish = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Glass finish');
const scene = rows.find(w => w instanceof Adw.ComboRow && w.title === 'Preview scene');
if (theme.model.get_string(5) !== 'Liquid Glass' || theme.model.get_string(6) !== 'Morning Mist' ||
    scene?.model.get_n_items() !== 22 || scene.model.get_string(15) !== 'Music sources' ||
    scene.model.get_string(16) !== 'Files' || scene.model.get_string(17) !== 'Dual islands · Files' ||
    scene.model.get_string(18) !== 'Dual islands · Dashboard' || scene.model.get_string(19) !== 'Compact dual islands' ||
    scene.model.get_string(20) !== 'File categories' || scene.model.get_string(21) !== 'Drop preview')
    throw new Error('Expected the new theme and preview scenes after the existing choices');
theme.selected = 5;
if (!finish.visible || loadConfig().theme !== 'liquid')
    throw new Error('Liquid theme controls did not appear');
theme.selected = 6;
scene.selected = 17;
if (finish.visible || loadConfig().theme !== 'mist' || loadConfig().liquidTone !== 'mist')
    throw new Error('Morning Mist should leave liquid glass settings intact');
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
        saved.followMode !== 'summon' || follow.selected !== 3 || dwell.sensitive || dwell.value !== 315 ||
        expanded.value !== 160 || saved.displayScales['HDMI-2']?.scale !== 1.6 ||
        saved.theme !== 'mist' || theme.selected !== 6 || scene.selected !== 17 ||
        profile.selected !== 1 || saved.motionProfile !== 'soft' || fluid.active || !fluid.sensitive ||
        layout.selected !== 1 || featured.selected !== 3 || featured.sensitive || boardList.model.get_string(0) !== 'Work')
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
if (!scene.subtitle?.includes('Twin Islands'))
    throw new Error('Unavailable dual-island previews should explain the single-island fallback');
GLib.source_remove(guard);
const sync = new GLib.MainLoop(null, false);
const updated = layout.connect('notify::selected', () => sync.quit());
const syncGuard = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 2500, () => {
    sync.quit();
    return GLib.SOURCE_REMOVE;
});
saveConfig({connector:'DP-2', followMode:'pointer', followDelay:225, displayScales:{'DP-2':{scale:1.35}},
    dashboardLayout:'auto', dashboardFeatured:'files', dashboardWeather:2, dashboardSmart:true,
    motionProfile:'snappy', fluidSplit:true});
sync.run();
layout.disconnect(updated);
if (layout.selected !== 0 || !featured.sensitive || featured.selected !== 6 ||
    widgets[0].value !== 2 || !smart.active || theme.selected !== 6 || scene.selected !== 17)
    throw new Error('External dashboard edits did not synchronize with the open window');
if (profile.selected !== 2 || !fluid.active)
    throw new Error('External motion edits did not synchronize with the open window');
if (follow.selected !== 1 || !dwell.sensitive || dwell.value !== 225 || expanded.value !== 135 ||
    display.title !== 'Display' || !display.model.get_string(display.selected).startsWith('DP-2') ||
    loadConfig().displayScales['HDMI-2']?.scale !== 1.6)
    throw new Error('External placement updates lost the selected screen or its independent scale');
GLib.source_remove(syncGuard);
search.text = 'interaction spectrum';
search.emit('search-changed');
const matches = [...walk(window.visible_page)].filter(w => w instanceof Adw.ActionRow &&
    w.title === 'Live music spectrum' && w.subtitle === 'Interaction → Playback');
if (matches.length !== 1)
    throw new Error('Nested settings search result missing');
matches[0].emit('activated');
const playback = [...walk(window.visible_page)].find(w => w instanceof Adw.ExpanderRow && w.title === 'Playback');
if (window.visible_page.title !== 'Interaction' || !playback?.expanded || search.text || loadConfig().spectrum)
    throw new Error('Search did not navigate to the original row without changing the setting');
window.close();
print('Real libadwaita window and language changes passed');
