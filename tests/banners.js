// Exercise the real GJS/GLib signal payload, timeout and cleanup, with a stand-in
// for GNOME Shell's private tray. Run without a desktop: gjs -m tests/banners.js
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import {Banners} from '../extension/banners.js';

function check(condition, message) {
    if (!condition)
        throw new Error(message);
}

const handlers = new Map();
let count = 0;
let clicks = 0;
const note = {
    title: '林夏',
    body: '<b>你好</b> &amp; welcome',
    gicon: new Gio.ThemedIcon({name: 'mail-unread'}),
    actions: [],
    urgency: 1,
    connect(name, cb) {
        handlers.set(++count, [name, cb]);
        return count;
    },
    disconnect(id) {
        check(handlers.delete(id), 'duplicate disconnect');
    },
    activate() { clicks++; },
};
const bin = {translation_y: 7};
const tray = {_notification: note, _bannerBin: bin, _banner: {}, visible: false};
let last;
const bridge = new Banners(tray, 3, {height: 1080}, args => {
    check(args.get_type_string() === '(ubsss)', 'unexpected wire signature');
    last = args.deepUnpack();
});

bridge.sync(true);
check(last[1] && last[2] === '', 'idle');
tray.visible = true;
bridge.settings = {banners:false};
bridge.sync(true);
check(!last[1] && !last[2] && handlers.size===0, 'notifications disabled');
bridge.settings = {banners:true, privacy:true};
bridge.sync(true);
check(last[2] === '通知' && last[3] === '收到一条新通知' && last[4]==='', 'hide private content and avatar');
bridge.settings = {banners:true, privacy:false};
bridge.sync(true);
check(last[2] === '林夏' && last[3] === '你好 & welcome' && last[4] === 'mail-unread', 'payload');
check(bin.translation_y === 7, 'keep the native banner until Rust paints');
bridge.reply('Painted', last[0] - 1);
check(bin.translation_y === 7, 'stale ack');
bridge.reply('Painted', last[0]);
check(bin.translation_y < -1080, 'handoff');
bridge.reply('Open', last[0]);
check(clicks === 1, 'open');
bridge.sync(false);
check(!last[1] && bin.translation_y === 7 && handlers.size === 0, 'lock screen');
for (const cause of [{urgency: 3}, {resident: true}, {actions: ['reply']}, {source: {policy: {forceExpanded: true}}}]) {
    tray._notification = {...note, ...cause};
    bridge.sync(true);
    check(!last[1] && !last[2] && handlers.size === 0, 'native fallback');
}
const ding = {app: {get_id: () => 'com.alibabainc.dingtalk.desktop'}};
const wechat = {app: {get_id: () => 'wechat.desktop'}};
const hints = [];
let expired = 0;
bridge.onChat = c => hints.push(c);
tray._expireNotification = () => { expired++; };
tray._notification = {...note,source:wechat};
bridge.sync(true);
bridge.reply('Painted',last[0]);
bridge.sync(true);
bridge.reply('Painted',last[0]);
check(hints.join(',')==='wechat','one unread hint for a repeated sync');
bridge.reply('Snooze',last[0]-1);
check(expired===0,'ignore stale snooze');
bridge.reply('Snooze',last[0]);
check(expired===1 && clicks===1,'snooze must not activate the banner');
bridge.restore();
bridge.sharing=true;
tray._notification={...note,source:ding};
bridge.sync(true);
bridge.reply('Painted',last[0]);
check(hints.length===1,'no unread hint while sharing');
bridge.sharing=false;
bridge.restore();
for (const source of [ding, wechat, {title: '钉钉'}, {title: 'WeChat'}]) {
    tray._notification = {...note, source, resident: true};
    bridge.sync(true);
    check(last[1] && last[2] === note.title, 'chat resident notification should reach Island');
    bridge.reply('Painted', last[0]);
    check(bin.translation_y < 0, 'hide resident banner only after paint');
    bridge.restore();
}
let expanded = 0;
tray._expandActiveNotification = () => expanded++;
tray._notification = {...note, source: ding, actions: ['reply', 'read']};
bridge.sync(true);
check(last[1] && last[2] === note.title, 'DingTalk action notification');
bridge.reply('Painted', last[0]);
check(bin.translation_y < 0, 'chat actions preview');
bridge.reply('Open', last[0]);
check(!last[1] && bin.translation_y === 7 && expanded === 1 && clicks === 1,
    'show native buttons without invoking default action');
bridge.sync(true);
check(!last[1], 'do not cover native controls again during a resync');
for (const cause of [{urgency: 3}, {source: {...ding, policy: {forceExpanded: true}}},
    {source: {app: {get_id: () => 'other.desktop'}, title: '钉钉'}}]) {
    tray._notification = {...note, source: ding, actions: ['reply'], ...cause};
    bridge.sync(true);
    check(!last[1] && !last[2] && handlers.size === 0, 'retain important native controls');
}
tray._notification = note;
bridge.sync(true);
bridge.reply('Painted', last[0]);
bridge.restore();
check(bin.translation_y === 7 && handlers.size === 0, 'disconnect while banner active');
bridge.sync(true);
const loop = new GLib.MainLoop(null, false);
GLib.timeout_add(GLib.PRIORITY_DEFAULT, 520, () => {
    loop.quit();
    return GLib.SOURCE_REMOVE;
});
loop.run();
check(!last[1] && handlers.size === 0 && bin.translation_y === 7, 'missing acknowledgment');
print('GJS banner handoff tests passed');
