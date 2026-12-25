import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import {SystemEvents, levelEvent, batteryState} from '../extension/system.js';

function check(ok, label) {
    if (!ok)
        throw new Error(label);
}

const icon = name => new Gio.ThemedIcon({name: name + '-symbolic'});
const speaker = icon('audio-volume-medium');
check(levelEvent(icon('audio-volume-muted'), null)[1] === 0, 'mute without level');
check(levelEvent(icon('audio-volume-high'), 1.24)[1] === 124, 'amplified level');
check(levelEvent(icon('display-brightness'), 0.517)[1] === 52, 'brightness');
check(!levelEvent(icon('keyboard-brightness'), 0.4), 'leave unknown OSD alone');
check(!levelEvent(null, 0.4), 'absent icon');
check(!levelEvent(speaker, NaN), 'invalid percentage');

const messages = [];
let available = true;
let fallback = 0;
const native = () => fallback++;
const events = new SystemEvents(() => available, (name, args) => {
    check(args.get_type_string() === (name === 'Indicator' ? '(usis)' : '(u)'), 'D-Bus type');
    messages.push([name, ...args.deepUnpack()]);
});
available = false;
events.showLevel(speaker, 0.5, native);
check(fallback === 1 && messages.length === 0, 'blocked or fullscreen');
available = true;
events.showLevel(speaker, 0.5, native);
events.showLevel(speaker, 0.6, native);
events.reply('IndicatorPainted', messages[0][1]);
events.reply('IndicatorDeclined', messages[1][1]);
check(fallback === 2 && messages.at(-1)[0] === 'CancelIndicator', 'stale reply and drag');
events.showLevel(speaker, 0.8, native);
events.reply('IndicatorPainted', messages.at(-1)[1]);
events.cancel(true);
check(fallback === 2, 'painted OSD handled once');

const count = messages.length;
events.batteryChanged(batteryState(false, 2, 1, 20));
events.batteryChanged(batteryState(true, 3, 1, 20));
events.batteryChanged(batteryState(true, 2, 2, 50));
events.batteryChanged(batteryState(true, 2, 2, 49));
check(count === messages.length, 'no initial, UPS or percent change');
for (const [state, kind] of [[1,'charging'],[4,'charged'],[2,'battery']]) {
    events.batteryChanged(batteryState(true, 2, state, 100));
    check(messages.at(-1)[2] === kind, kind);
}

let port = 'analog-output-speaker';
const sink = {
    get_form_factor: () => 'internal',
    get_description: () => 'Studio',
    get_ports: () => [port],
    get_port: () => ({port}),
    connect: (_, cb) => { sink.callback = cb; return 1; },
    disconnect: () => { sink.callback = null; },
};
const mixer = {
    get_default_sink: () => sink,
    connect: (_, cb) => { mixer.callback = cb; return 1; },
    disconnect: () => { mixer.callback = null; },
};
events.watchAudio(mixer);
const initial = messages.length;
port = 'analog-output-headphones';
sink.callback();
mixer.callback();
check(messages.length === initial + 1 && messages.at(-1)[2] === 'headphones', 'deduplicate');
port = 'analog-output-speaker';
sink.callback();
check(messages.at(-1)[2] === 'output', 'back to speakers');

events.showLevel(speaker, 0.35, native);
const loop = new GLib.MainLoop(null, false);
GLib.timeout_add(GLib.PRIORITY_DEFAULT, 330, () => {
    loop.quit();
    return GLib.SOURCE_REMOVE;
});
loop.run();
check(fallback === 3 && messages.at(-1)[0] === 'CancelIndicator', 'missing ack');
events.showLevel(speaker, 0.45, native);
events.destroy();
check(!sink.callback && !mixer.callback && fallback === 4, 'remove listeners and restore OSD');
print('System events tests passed');
