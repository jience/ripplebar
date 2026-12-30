// Exercise the same PNG pipe used by GNOME preferences without needing a display.
import Gio from 'gi://Gio';
import Gdk from 'gi://Gdk?version=4.0';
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

for (const theme of Object.keys(choices.theme)) {
    for (const scene of ['player','compact','inline','focus','duet','notice','spectrum','launcher','weather']) {
        if (!render(scene, theme, 1.25, 'art'))
            throw new Error('Missing preview for ' + theme + '/' + scene);
    }
}
function player(scene, theme, spectrum, style = 'bars') {
    const bytes = render(scene, theme, 1.25, 'art', 28, 'mist', style, spectrum);
    if (!bytes)
        throw new Error('Missing player preview for ' + [scene, theme, style, spectrum].join('/'));
    return bytes;
}

const duet = player('duet', 'adaptive', 'on');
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
if (!player('spectrum', 'adaptive', 'off').equal(player('spectrum', 'adaptive', 'on')))
    throw new Error('Explicit spectrum preview must be independent of the playback setting');

const weather = unit => render('weather', 'adaptive', 1.25, 'art', 28, 'mist', 'bars', 'off', unit);
if (weather('c').equal(weather('f')))
    throw new Error('Weather preview ignored the selected temperature unit');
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
print('All 54 native preview combinations, dual-island spectrum settings, accent, size and radius passed');
