// Exercise the same PNG pipe used by GNOME preferences without needing a display.
import Gio from 'gi://Gio';
import Gdk from 'gi://Gdk?version=4.0';
import {choices} from '../extension/config.js';
import {translator} from '../extension/i18n.js';

function render(scene, theme, scale, tint, radius = 28) {
    const proc = Gio.Subprocess.new(['./target/release/island', '--appearance-preview',
        scene, theme, String(scale), String(radius), '1', '0.6', tint, 'zh-CN'],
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
    for (const scene of ['player','compact','inline','focus','duet','notice','spectrum','launcher']) {
        if (!render(scene, theme, 1.25, 'art'))
            throw new Error('Missing preview for ' + theme + '/' + scene);
    }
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
print('All 48 native appearance preview combinations, accent, size and radius passed');
