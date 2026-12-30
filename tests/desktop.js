// Pure GJS checks with synthetic copy events. No access to the user's clipboard.
import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import {Desktop, agenda, excluded} from '../extension/desktop.js';
import {defaults} from '../extension/config.js';

function check(ok, label) {
    if (!ok)
        throw new Error(label);
}
check(excluded('org.keepassxc.KeePassXC.desktop', [], ''), 'password manager');
check(excluded('test', ['x-kde-passwordManagerHint'], ''), 'sensitive selection marker');
check(excluded('chat.desktop', [], 'other,chat'), 'user exclusion');
check(!excluded('text-editor', ['text/plain'], ''), 'unrestricted app');

const noon = GLib.DateTime.new_local(2026, 12, 28, 12, 0, 0).to_unix();
const events = agenda([
    'BEGIN:VCALENDAR', 'BEGIN:VEVENT', 'DTSTART:20261228T130000', 'SUMMARY:Example',
    'URL:https://example.org/join', 'END:VEVENT',
    'BEGIN:VEVENT', 'DTSTART:20261229T120000', 'SUMMARY:Tomorrow', 'END:VEVENT',
    'BEGIN:VTODO', 'SUMMARY:Buy tea', 'END:VTODO',
    'BEGIN:VEVENT', 'DTSTART:20261228T134000', 'SUMMARY:Canceled', 'STATUS:CANCELLED', 'END:VEVENT',
    'END:VCALENDAR',
].join('\r\n'), noon);
check(events.length === 2 && events[0].task && events[1].url === 'https://example.org/join', 'calendar');
check(events[1].time - noon === 3600, 'calendar time zone');
const data = [];
let text = 'hello';
let app = 'test';
let types = ['text/plain'];
let copied = '';
let pending;
const env = {
    selectionType: 1,
    selection: {connect() { return 1; }, disconnect() {}},
    appId: () => app,
    clipboard: {
        get_mimetypes: () => types,
        get_text: (_, callback) => { pending = () => callback(null, text); },
        set_text: (_, value) => { copied = value; },
        get_content: (_type, _mime, callback) => callback(null, new GLib.Bytes(new Uint8Array([1, 2, 3]))),
    },
};
const desk = new Desktop((...args) => data.push(args), () => true, env);
try {
    desk.configure(defaults);
    desk.capture();
    check(!pending && !desk.clips.size, 'off by default');
    desk.configure({...defaults, clipboard: true});
    desk.capture();
    pending();
    desk.capture();
    pending();
    check(desk.clips.size === 1, 'dedup');
    const id = [...desk.clips.keys()][0];
    desk.command('paste', id);
    check(copied === text, 'copy back');
    desk.command('star-clip', id);
    desk.clips.get(id).time = 0;
    desk.expire();
    check(desk.clips.size === 1, 'favorite retained');
    desk.command('star-clip', id);
    desk.expire();
    check(!desk.clips.size, 'TTL');
    text = 'sk-example';
    desk.capture();
    pending();
    check(!desk.clips.size, 'skip secret marker');
    types = ['image/png'];
    desk.capture();
    desk.capture();
    check(desk.clips.size === 1 && data.at(-1)[0] === 'image', 'PNG dedup');
    types = ['text/plain'];
    text = 'testing';
    desk.capture();
    desk.pause(true);
    pending();
    check(!desk.clips.size, 'lock invalidates pending reads');
    desk.pause(false);
    desk.capture();
    app = 'Bitwarden';
    pending();
    check(!desk.clips.size, 'changed foreground app');
    desk.obexUpdate('/mock', {
        Name: new GLib.Variant('s', 'Example.jpg'),
        Size: new GLib.Variant('t', 100),
        Transferred: new GLib.Variant('t', 32),
    });
    check(data.at(-1)[2].startsWith('0.32\nExample.jpg'), 'Bluetooth progress');
    desk.obexUpdate('/mock', {Status: new GLib.Variant('s', 'complete')});
    check(data.at(-1)[2].startsWith('1\n') && !desk.obex.size, 'Bluetooth completion');
} finally {
    desk.destroy();
}
print('Calendar, privacy defaults, clipboard TTL, pinning and cancellation passed');

// The desktop owner must publish privacy state before an opt-in request can start.
const forecasts = [], links = [];
const weatherDesk = new Desktop((kind, state) => {
    if (kind === 'weather')
        forecasts.push(state);
}, () => true, {open: url => links.push(url), canShowRain: () => true, canAlert: () => true});
let calls = 0;
weatherDesk.weather.get = async () => { calls++; return {results: []}; };
try {
    weatherDesk.configure({...defaults, weatherEnabled: true, weatherCity: 'Example'});
    weatherDesk.command('weather-refresh', '');
    check(!calls, 'no weather request before initial session state');
    weatherDesk.pause(false);
    check(calls === 1 && forecasts.at(-1) === 'loading', 'start weather after initial unlock');
    check(weatherDesk.weather.canAlert(), 'rain can be shown while the desktop is idle');
    weatherDesk.command('panel', 'weather');
    check(!weatherDesk.weather.canAlert(), 'do not interrupt an open panel');
    weatherDesk.command('panel', '');
    weatherDesk.env.canShowRain = () => false;
    check(!weatherDesk.weather.canAlert(), 'read current privacy and banner settings');
    weatherDesk.env.canShowRain = () => true;
    weatherDesk.env.canAlert = () => false;
    check(!weatherDesk.weather.canAlert(), 'respect system do not disturb');
    weatherDesk.env.canAlert = () => true;
    let accepted = '';
    weatherDesk.weather.acknowledgeRain = stamp => { accepted = stamp; };
    weatherDesk.command('rain-accepted','101');
    check(accepted === '101', 'forward the accepted report timestamp');
    weatherDesk.pause(true);
    weatherDesk.command('rain-accepted','102');
    check(!weatherDesk.weather.canAlert() && accepted === '101', 'ignore pending actions after locking');
    weatherDesk.command('weather-source', 'https://example.org/');
    check(!links.length && forecasts.at(-1) === 'off', 'no weather actions while locked');
    weatherDesk.pause(false);
    weatherDesk.command('weather-source', 'https://example.org/');
    check(links[0] === 'https://open-meteo.com/', 'fixed weather attribution link');
    weatherDesk.configure(defaults);
    weatherDesk.command('weather-refresh', '');
    check(calls === 2 && !weatherDesk.weather.pending, 'disabled weather cancels and ignores refresh');
} finally {
    weatherDesk.destroy();
}
print('Weather startup, session privacy and button routing passed');

// Shell favorites and applications are isolated from the user's desktop.
const listeners = new Map();
function source(signal) {
    return {
        connect(key, fn) {
            check(key === signal, 'launcher listens to the expected signal');
            listeners.set(key, fn);
            return key;
        },
        disconnect(key) { listeners.delete(key); },
    };
}
const ids = Array.from({length: 8}, (_, i) => 'org.example.App' + i + '.desktop');
let favorites = [ids[0], ids[0], 'missing.desktop', '../unsafe.desktop', ...ids.slice(1)];
const launched = [], saved = [], updates = [];
const apps = new Map(ids.map((id, i) => [id, {
    get_id: () => id,
    get_name: () => i ? 'App ' + i : '测试\n应用',
    get_app_info: () => ({
        should_show: () => i !== 2,
        get_icon: () => i === 1 ? Gio.FileIcon.new(Gio.File.new_for_path('/example/app.png')) :
            Gio.ThemedIcon.new('test-icon'),
    }),
    activate: () => launched.push(id),
}]));
let allowed = true;
const shell = {
    appSystem: {...source('installed-changed'), lookup_app: id => {
        check(!id.includes('/') && !id.includes(';'), 'reject malformed desktop ids before lookup');
        return apps.get(id);
    }},
    favorites: {...source('changed::favorite-apps'), get_strv: () => favorites},
    saveLauncher: order => saved.push(order),
};
const launcher = new Desktop((...args) => {
    if (args[0].startsWith('launcher-'))
        updates.push(args);
}, () => allowed, shell);
try {
    const auto = {...defaults, launcherRank: 10, launcherApps: ''};
    launcher.configure(auto);
    const visible = [ids[0], ids[1], ...ids.slice(3, 7)];
    check(updates.length === 7 && updates[0][0] === 'launcher-clear' &&
        updates.slice(1).map(u => u[1]).join(',') === visible.join(','), 'six visible favorites');
    check(updates[1][2] === '测试 应用\ntest-icon' &&
        updates[2][2] === 'App 1\n/example/app.png', 'localized names and real icons');
    updates.length = 0;
    launcher.configure({...auto, scale: 1.4});
    launcher.command('panel', 'launcher');
    listeners.get('installed-changed')();
    check(!updates.length, 'unchanged list does not rebuild icons');
    for (const id of [ids[2], ids[7], '../unsafe.desktop', 'evil;echo 1.desktop', ''])
        launcher.command('launch', id);
    allowed = false;
    launcher.command('launch', ids[0]);
    allowed = true;
    launcher.pause(true);
    launcher.command('launch', ids[0]);
    launcher.pause(false);
    check(!launched.length, 'block hidden, unknown and paused app launches');
    launcher.command('launch', ids[1]);
    check(launched.length === 1 && launched[0] === ids[1], 'activate selected app');
    favorites = [ids[1], ids[0]];
    listeners.get('changed::favorite-apps')();
    check(updates.length === 3 && updates[1][1] === ids[1], 'favorites update live');
    for (const bad of [[ids[1], ids[7]], [ids[0], ids[0]], [ids[1]]])
        launcher.command('launcher-order', bad.join(','));
    check(!saved.length, 'only permutations of displayed apps can be saved');
    launcher.command('launcher-order', ids.slice(0, 2).join(','));
    check(saved.length === 1 && saved[0] === ids.slice(0, 2).join(','), 'persist reordered desktop ids');
    launcher.configure({...auto, launcherApps: saved[0]});
    updates.length = 0;
    favorites = [ids[5]];
    listeners.get('changed::favorite-apps')();
    check(!updates.length, 'saved list independent of favorites');
    shell.saveLauncher = () => { throw Error('fixture'); };
    launcher.command('launcher-order', [ids[1],ids[0]].join(','));
    check(updates[1][1] === ids[0], 'save error restores authoritative order');
    apps.delete(ids[0]);
    launcher.command('launch', ids[0]);
    listeners.get('installed-changed')();
    check(launched.length === 1 && updates.at(-1)[1] === ids[1], 'removed application cannot be activated');
    launcher.configure({...auto, launcherRank: 0});
    launcher.command('launch', ids[1]);
    check(launched.length === 1 && updates.at(-1)[0] === 'launcher-clear', 'hidden launcher disabled');
} finally {
    launcher.destroy();
}
check(!listeners.size, 'launcher listeners disconnected');
print('Launcher favorites, icons, activation, ordering and cleanup passed');
