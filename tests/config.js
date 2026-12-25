import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import {loadConfig, saveConfig, packet, watchConfig, selectMonitor} from '../extension/config.js';

function check(ok, message) {
    if (!ok)
        throw new Error(message);
}
const dir = GLib.dir_make_tmp('island-config-XXXXXX');
const path = dir + '/config.ini';
try {
    const fallback = loadConfig(path);
    check(fallback.layout === 'inline' && fallback.effect === 'ripple', 'clock defaults');
    check(packet(fallback).deepUnpack()[0].inline.unpack(), 'primary integration');
    check(!packet(fallback, false).deepUnpack()[0].inline.unpack(), 'no clock on second monitor');
    check(fallback.glow === 0.6 && !fallback.summary && fallback.connector === '', 'defaults');
    GLib.file_set_contents(path, '[Island]\nscale=9\nhover=-500\nonline=false\n# keep\ncustom=hello\n');
    const old = loadConfig(path);
    check(!old.online && old.scale === 1.2 && old.hover === 0, 'old config and limits');
    saveConfig({summary: true, radius: 34, connector: 'DP-2', layout: 'stacked', effect: 'jelly'}, path);
    const config = loadConfig(path);
    check(config.connector === 'DP-2' && config.summary && !config.online, 'merge');
    const raw = new TextDecoder().decode(GLib.file_get_contents(path)[1]);
    check(raw.includes('custom=hello') && raw.includes('# keep'), 'keep unrelated settings');
    const wire = packet(config);
    check(wire.get_type_string() === '(a{sv})', 'variant signature');
    const [dict] = wire.deepUnpack();
    check(!dict.inline.unpack() && dict.effect.unpack() === 'jelly', 'stacked with animation');
    saveConfig({layout: 'unknown', effect: 'constructor'}, path);
    check(loadConfig(path).layout === 'inline' && loadConfig(path).effect === 'ripple', 'unknown choices');
    check(dict.summary.unpack() === true && dict.radius.unpack() === 34, 'typed settings');
    const screens = [{index: 0}, {index: 1}];
    const primary = screens[1];
    check(selectMonitor(screens, primary, '', () => 0) === primary, 'primary');
    check(selectMonitor(screens, primary, 'DP-2', () => 0) === screens[0], 'secondary');
    check(selectMonitor(screens, primary, 'DP-2', () => -1) === primary, 'unplug');
    const loop = new GLib.MainLoop(null, false);
    let current = null;
    const stop = watchConfig(data => {
        current = data;
        loop.quit();
    }, path);
    const guard = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1500, () => {
        loop.quit();
        return GLib.SOURCE_REMOVE;
    });
    saveConfig({scale: 1.1}, path);
    saveConfig({scale: 1.15}, path);
    loop.run();
    stop();
    check(current?.scale === 1.15, 'live reload');
    GLib.source_remove(guard);
    print('Configuration, live reload and monitor tests passed');
} finally {
    Gio.File.new_for_path(path).delete(null);
    Gio.File.new_for_path(dir).delete(null);
}
