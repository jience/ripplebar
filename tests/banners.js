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
let last, details;
const bridge = new Banners(tray, 3, {height: 1080}, (args, info) => {
    check(args.get_type_string() === '(ubsss)', 'unexpected wire signature');
    last = args.deepUnpack();
    details = info;
    check(details.serial === last[0], 'source metadata must match the render serial');
    if (!last[1] || !last[2])
        check(!details.history && !details.client, 'native or idle state never carries metadata');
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
check(details.client === 'wechat' && !details.history, 'source does not depend on history');
bridge.sync(true);
bridge.reply('Painted',last[0]);
check(details.client === 'wechat', 'every render serial retains its client');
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
check(hints.length===1 && !details.client && !details.history,'no source or unread hint while sharing');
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

const signal = name => {
    const matched = [...handlers.values()].filter(([key]) => key === name);
    check(matched.length === 1, 'one active handler for ' + name);
    matched[0][1]();
};
const flush = () => {
    for (let i = 0; i < 10 && bridge._pending; i++)
        GLib.MainContext.default().iteration(false);
    check(!bridge._pending, 'notification update was flushed');
};
const file = new Gio.FileIcon({file:Gio.File.new_for_path('/tmp/private/avatar.png')});
const incoming = {
    ...note, source:{app:{get_id:() => 'Com.Tencent.WeChat.desktop', get_name:() => 'WeChat'},
        icon:file, title:'Private conversation'},
    datetime:GLib.DateTime.new_from_unix_utc(1800000000), gicon:file,
};
const historySettings = {banners:true, history:true};
bridge.settings = historySettings;
tray._notification = incoming;
bridge.sync(true);
const first = last[0];
check(details.history.app === 'wechat\tWeChat' && details.history.text === '林夏\t你好 & welcome' &&
    details.client === 'wechat', 'normalized app metadata excludes conversation titles and avatar paths');
const unread = [];
bridge.onChat = (client, serial) => unread.push([client, serial]);
bridge.reply('Painted', first);
bridge.sync(true);
check(last[0] !== first && !details.history && details.client === 'wechat' && bin.translation_y === 7,
    'repeat sync re-renders the note without recording it');
bridge.reply('Painted', last[0]);
check(unread.length === 1, 'same message is announced once');
incoming.body = 'second\tmessage\nupdated';
signal('notify::body');
signal('notify::title');
const previous = last[0];
flush();
check(last[0] === previous + 1 && details.history.text === '林夏\tsecond message updated',
    'coalesce property changes and preserve a same-second body update');
bridge.reply('Painted', last[0]);
check(unread.length === 2, 'new content with an identical timestamp is unread');
incoming.datetime = incoming.datetime.add(1);
signal('notify::datetime');
flush();
check(details.history && last[3] === 'second message updated', 'subsecond timestamp identifies a new revision');
bridge.reply('Painted', last[0]);
check(unread.length === 3, 'new revision receives its own paint acknowledgment');
tray._notification = {...incoming};
bridge.sync(true);
check(details.history, 'different notification objects do not share deduplication state');
bridge.settings = {...historySettings, blockApps:'other, WECHAT.desktop'};
bridge.sync(true);
check(!last[1] && handlers.size === 0 && !details.client && !details.history,
    'a blocked client alias stays entirely with the native tray');

bridge.settings = {...historySettings, privacy:true};
tray._notification = {...incoming, source:{...incoming.source, app:{
    get_id:() => 'com.alibabainc.dingtalk.desktop', get_name:() => 'DingTalk',
}}};
bridge.sync(true);
check(details.history.app === 'dingtalk\tDingTalk' && details.history.text === 'DingTalk\t收到一条新通知' &&
    last[2] === 'DingTalk' && last[3] === '收到一条新通知' && !last[4], 'private history uses only the application');
bridge.sharing = true;
tray._notification = {...incoming};
bridge.sync(true);
check(!details.history && !details.client && !last[4] && last[3] === '收到一条新通知',
    'sharing suppresses history, chat metadata and the source icon');
bridge.sharing = false;
for (const app of [undefined, {get_id:() => '/tmp/private.desktop', get_name:() => 'file:///tmp/private'},
    {is_window_backed:() => true, get_name:() => 'Private conversation', get_id:() => 'window:7'}]) {
    tray._notification = {...incoming, source:{title:'Private conversation', icon:file, app}};
    bridge.sync(true);
    check(details.history.app === '\t' && details.history.text === '通知\t收到一条新通知' && last[2] === '通知' &&
        !last[4], 'unknown, file and window sources never expose names or paths');
}
bridge.settings = historySettings;
tray._notification = {...note, source:{app:{get_name:() => 'Example Mail'}, title:'Private conversation'}};
bridge.sync(true);
check(details.history.app === 'example mail\tExample Mail', 'trusted app name when desktop ID is missing');
tray._notification = {...note, source:{app:{get_id:() => 'Org.Example.Mail.desktop'}, title:'Private conversation'}};
bridge.sync(true);
check(details.history.app === 'org.example.mail\torg.example.mail',
    'display a desktop ID rather than a conversation title when the application name is unavailable');
tray._notification = {...note, title:'a'.repeat(511) + '😀X', body:'\u202eA\tB\rC\u0000D',
    source:{app:{get_id:() => 'Org.Example.Mail.desktop',get_name:() => 'Example\t' + 'X'.repeat(90)}}};
bridge.sync(true);
const [key, label] = details.history.app.split('\t');
check(key === 'org.example.mail' && label.length === 80 && label.startsWith('Example ') &&
    details.history.text === 'a'.repeat(511) + '😀\tA B C D' && last[2].endsWith('😀'),
    'limit Unicode by character and remove control characters before framing');
bridge.reply('Painted', last[0]);
signal('notify::body');
tray._notification.urgency = 3;
signal('notify::urgency');
check(!last[1] && !bridge._pending && handlers.size === 0 && bin.translation_y === 7,
    'an urgency upgrade cancels pending updates and restores the native controls');
tray._notification = {...note};
bridge.sync(true);
bridge.reply('Painted',last[0]);
tray._notification.actions = ['reply'];
signal('action-added');
check(!last[1] && !details.history && bin.translation_y === 7 && !handlers.size,
    'new action buttons immediately give control back to the native tray');
delete tray._expandActiveNotification;
tray._notification = {...incoming, actions:['reply']};
bridge.sync(true);
check(!last[1] && !details.history && !handlers.size, 'keep chat controls native if expansion is unsupported');
bridge.restore();
print('Notification sources, per-revision history, privacy, updates and native fallback passed');
