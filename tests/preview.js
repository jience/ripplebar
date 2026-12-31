// Exercise the same PNG pipe used by GNOME preferences without needing a display.
import Gio from 'gi://Gio';
import Gdk from 'gi://Gdk?version=4.0';
import GdkPixbuf from 'gi://GdkPixbuf';
import {choices} from '../extension/config.js';
import {translator} from '../extension/i18n.js';

function render(scene, theme, scale, tint, radius = 28, ...extra) {
    const proc = Gio.Subprocess.new(['./target/release/island', '--appearance-preview',
        scene, theme, String(scale), String(radius), '1', '0.6', tint, 'zh-CN', ...extra],
    Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
    const [, bytes] = proc.communicate(null, null);
    if (!proc.get_successful())
        return null;
    const tex = Gdk.Texture.new_from_bytes(bytes);
    if (tex.get_width() !== 832 || tex.get_height() !== 448)
        throw new Error('Incorrect preview bounds');
    return bytes;
}

const scenes = ['player','compact','inline','focus','duet','notice','spectrum','launcher','more',
    'weather','weather-hourly','weather-details','dashboard','dashboard-next','dashboard-summary',
    'inbox','inbox-group','inbox-later','inbox-edit','music-lyrics','music-sources',
    'files','duet-files','duet-dashboard','compact-duet','files-filter','files-documents','files-drop','dashboard-drag'];
for (const theme of Object.keys(choices.theme)) {
    for (const scene of scenes) {
        if (!render(scene, theme, 1.25, 'art'))
            throw new Error('Missing preview for ' + theme + '/' + scene);
    }
}

// The preview has a 42 px top bar. Sample fully covered rows and compare the
// outer pixels with the same wallpaper painted behind a smaller island.
function pixelSource(scene, theme, scale) {
    const stream = Gio.MemoryInputStream.new_from_bytes(render(scene, theme, scale, 'art'));
    const image = GdkPixbuf.Pixbuf.new_from_stream(stream, null);
    const pixels = image.get_pixels();
    return (x, y) => {
        const offset = y * image.rowstride + x * image.n_channels;
        return pixels.slice(offset, offset + 3);
    };
}
const wallpaper = pixelSource('inline', 'adaptive', 1);
for (const theme of ['glass', 'liquid']) {
    for (const scale of [0.85, 1.25, 1.6]) {
        const pixel = pixelSource('focus', theme, scale);
        const bottom = 42 + 226 * scale;
        const y = Math.floor(bottom) - 1;
        const above = pixel(416, y - 1);
        if (pixel(416, y).some((v, i) => v > above[i] + 8))
            throw new Error(`Bright bottom rule on ${theme} at ${scale}`);
        for (const [x, row] of [[416, Math.ceil(bottom)], [Math.floor(416 - 196 * scale) - 1, 128],
            [Math.ceil(416 + 196 * scale), 128]]) {
            const bg = wallpaper(x, row);
            if (pixel(x, row).some((v, i) => v !== bg[i]))
                throw new Error(`Glass outline spilled onto the desktop at ${x},${row} (${theme}, ${scale})`);
        }
    }
}
function player(scene, theme, spectrum, style = 'bars') {
    const bytes = render(scene, theme, 1.25, 'art', 28, 'mist', style, spectrum);
    if (!bytes)
        throw new Error('Missing player preview for ' + [scene, theme, style, spectrum].join('/'));
    return bytes;
}

const duet = player('duet', 'adaptive', 'on');
for (const theme of ['adaptive','mist','vinyl']) {
    const states=['files','files-filter','files-documents','files-drop'].map(scene=>render(scene,theme,1.25,'art'));
    if (states.some((page,i)=>states.slice(i+1).some(other=>page.equal(other))))
        throw new Error('File shelf state not rendered in ' + theme);
}
for (const [single,split] of [['files','duet-files'],['dashboard','duet-dashboard'],['compact','compact-duet']]) {
    const ink=render(single,'adaptive',1.25,'art');
    const mist=render(single,'mist',1.25,'art');
    if (ink.equal(mist) || ink.equal(render(split,'adaptive',1.25,'art')))
        throw new Error('Missing distinct treatments for ' + single);
    if (single !== 'compact' && !mist.equal(render(split,'mist',1.25,'art')))
        throw new Error('Mist incorrectly split the ' + single + ' island');
}
if (duet.equal(player('player', 'adaptive', 'on')))
    throw new Error('Spectrum replaced the adaptive companion card');
const plain = player('duet', 'adaptive', 'off');
if (duet.equal(plain) || !plain.equal(render('duet', 'adaptive', 1.25, 'art')))
    throw new Error('Duet spectrum flag or its default was ignored');
if (!player('duet', 'vinyl', 'on').equal(player('player', 'vinyl', 'on')))
    throw new Error('Non-adaptive player unexpectedly switched to dual islands');
for (const style of ['wave', 'orbit']) {
    if (duet.equal(player('duet', 'adaptive', 'on', style)))
        throw new Error('Duet spectrum style was ignored: ' + style);
}
for (const scene of ['player', 'duet', 'spectrum']) {
    const rendered = ['bars', 'wave', 'orbit'].map(style => player(scene, 'adaptive', 'on', style));
    for (const style of ['particles', 'liquid']) {
        const image = player(scene, 'adaptive', 'on', style);
        if (rendered.some(other => image.equal(other)))
            throw new Error('Duplicate spectrum rendering: ' + scene + '/' + style);
        rendered.push(image);
        const expected = scene === 'spectrum' ? image : player(scene, 'adaptive', 'off');
        if (!player(scene, 'adaptive', 'off', style).equal(expected))
            throw new Error('Spectrum opt-in ignored: ' + scene + '/' + style);
    }
}
if (!player('spectrum', 'adaptive', 'off').equal(player('spectrum', 'adaptive', 'on')))
    throw new Error('Explicit spectrum preview must be independent of the playback setting');

const weather = unit => render('weather', 'adaptive', 1.25, 'art', 28, 'mist', 'bars', 'off', unit);
if (weather('c').equal(weather('f')))
    throw new Error('Weather preview ignored the selected temperature unit');
const dashboard = (...args) => render('dashboard','adaptive',1.25,'art',28,'mist','bars','off','c',...args);
for (const scene of ['dashboard','duet-dashboard']) {
    for (const theme of ['adaptive','mist','vinyl']) {
        const cards=(layout,featured='auto')=>render(scene,theme,1.25,'art',28,'mist','bars','off','c',
            'on','1','2','3','4','5','6','7',layout,featured);
        const spotlight=cards('auto'), grid=cards('grid'), compact=cards('compact');
        if (spotlight.equal(grid) || spotlight.equal(compact) || compact.equal(grid) ||
            spotlight.equal(cards('auto','files')) || !grid.equal(cards('grid','files')) ||
            !spotlight.equal(cards('unknown','bogus')))
            throw new Error('Inconsistent dashboard layout or featured card: '+scene+'/'+theme);
    }
}
if (dashboard().equal(render('dashboard-drag','adaptive',1.25,'art')))
    throw new Error('Dashboard drag feedback was missing');
const monitorOnly = dashboard('on','0','0','0','0','0','0','7');
const monitorWeather = dashboard('on','1','0','0','0','0','0','7');
const empty = dashboard('on','0','0','0','0','0','0','0');
if (empty.equal(monitorOnly) || monitorOnly.equal(monitorWeather) || empty.equal(monitorWeather))
    throw new Error('Dashboard should adapt to zero, one or two available cards');
if (!dashboard().equal(dashboard('on','1','2','3','4','5','6','7')) ||
    dashboard().equal(dashboard('off')) ||
    dashboard('off').equal(dashboard('off','0','1','2','3','4','5','6')))
    throw new Error('Dashboard preview ignored the saved order, priority or hidden widgets');
for (const group of [['weather','weather-hourly','weather-details'],['dashboard','dashboard-next','dashboard-summary'],
    ['inbox','inbox-group','inbox-later','inbox-edit'],['music-lyrics','music-sources','player']]) {
    const pages=group.map(scene=>render(scene,'adaptive',1.25,'art'));
    if (pages.some((page,i)=>pages.slice(i+1).some(other=>page.equal(other))))
        throw new Error('Duplicate pages in ' + group);
}
const normal = render('player', 'adaptive', 1.25, 'art');
for (const other of [render('player','adaptive',1.25,'#55aaff'),
    render('player','adaptive',1.6,'art'), render('player','adaptive',1.25,'art',10)]) {
    if (!other || normal.equal(other))
        throw new Error('Accent, size or radius change was ignored');
}
if (render('player', 'adaptive', 3, 'art'))
    throw new Error('Bad scale accepted');
for (const language of ['en','zh-TW','ja','ko']) {
    const t = translator(language);
    if (t('实时预览') === '实时预览' || t('五小时额度') === '五小时额度')
        throw new Error('Missing translations for ' + language);
}
print(`All ${scenes.length * Object.keys(choices.theme).length} native previews, dashboard, weather, spectrum, accent, size and radius passed`);
