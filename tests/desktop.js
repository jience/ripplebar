// Pure GJS checks with synthetic copy events. No access to the user's clipboard.
import GLib from 'gi://GLib';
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
