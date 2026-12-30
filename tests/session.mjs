// Exercise the actual Shell guide and settings bridge without a compositor or account.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';

const actors = new Set(), timers = new Map();
let seq = 0, seen = false;
const GLib = {
    FileTest: {EXISTS: 1}, get_user_state_dir: () => '/test',
    build_filenamev: parts => parts.join('/'), path_get_dirname: () => '/test/island',
    file_test: () => seen, mkdir_with_parents() {},
    file_set_contents(path) { assert.equal(path, '/test/island/welcome-seen'); seen = true; },
    timeout_add(_, delay, fn) { timers.set(++seq, {delay, fn}); return seq; },
    source_remove: id => timers.delete(id),
    Variant: class { constructor(_signature, args) { this.args = args; } },
    VariantType: class {},
};
function tick(ms) {
    const entry = [...timers].find(([,timer]) => timer.delay === ms);
    assert.ok(entry, 'expected a timer for ' + ms);
    timers.delete(entry[0]);
    entry[1].fn();
}
class Actor {
    children = [];
    constructor(props) { Object.assign(this, props); this.clutter_text = {}; }
    add_child(child) { this.children.push(child); }
    set_position(x, y) { Object.assign(this, {x, y}); }
    get_preferred_height() { return [90, 116]; }
    destroy() { assert.ok(actors.delete(this)); }
}
const pending = [];
let service, signal;
const bus = {
    signal_subscribe(_name, _iface, _signal, _path, _arg, _flags, fn) { signal = fn; return 7; },
    signal_unsubscribe(id) { assert.equal(id, 7); signal = null; },
    call(name, path, iface, method, params, _type, _flags, _timeout, _cancel, finish) {
        assert.equal(name, 'org.gnome.Shell');
        assert.equal(path, '/io/github/island/Session');
        assert.equal(iface, 'io.github.island.Session');
        const value = service?.[method](...params?.args ?? []);
        pending.push(() => finish(bus, {deepUnpack: () => [value]}));
    },
    call_finish(result) { return result; },
};
const Gio = {
    DBus: {session: bus}, DBusCallFlags: {}, DBusSignalFlags: {},
    DBusExportedObject: {wrapJSObject(xml, handler) {
        assert.match(xml, /interface name="io.github.island.Session"/);
        return {
            export(connection) { assert.equal(connection, bus); service = handler; },
            unexport() { service = null; },
            emit_signal(name) { assert.equal(name, 'Changed'); signal?.(); },
        };
    }},
};
const imports = {
    'gi://GLib': {default: GLib}, 'gi://Gio': {default: Gio},
    'gi://Clutter': {default: {}},
    'gi://St': {default: {BoxLayout: Actor, Label: Actor, Widget: Actor}},
    'gi://Pango': {default: {EllipsizeMode: {}, WrapMode: {}}},
    './config.js': {choices: {shortcutKey: {'<Super><Shift>i': 'Super + Shift + I'}}},
    'resource:///org/gnome/shell/ui/main.js': {uiGroup: {add_child: actor => actors.add(actor)}},
};
async function load(name) {
    const source = readFileSync(new URL('../extension/' + name + '.js', import.meta.url), 'utf8');
    const module = new vm.SourceTextModule(source);
    await module.link(spec => {
        const values = imports[spec];
        return new vm.SyntheticModule(Object.keys(values), function() {
            for (const [key, val] of Object.entries(values))
                this.setExport(key, val);
        });
    });
    await module.evaluate();
    return module.namespace;
}
const {Guidance, hintText} = await load('guidance');
const primary = {index: 1, x: 0, y: 0, width: 1920, height: 1080};
const left = {index: 0, x: -1400, y: -120, width: 1400, height: 900};
const settings = {translate: key => key, clockHover: true, edgeHover: true, edgeWidth: 168, edgeDelay: 260};
const state = {ready: true, allowed: true, monitor: left, primary, shortcut: 'active', shortcutKey: '<Super><Shift>i'};
const reports = [];
const tip = new Guidance(state => reports.push(state));
const sync = options => tip.sync({...state,...options}, settings, -700, -120, 300);
sync({allowed:false});
assert.equal(timers.size,0);
sync();
sync();
assert.equal(timers.size,1);
tick(1400);
assert.equal(actors.size,2);
assert.ok(seen);
assert.equal(tip.card.x,-874);
assert.equal(tip.line.y,-120);
assert.equal(tip.line.width,168);
assert.match(tip.card.children[2].text,/260/);
assert.ok([...actors].every(a => !a.reactive));
assert.deepEqual(reports,['watch']);
tip.activated('notice');
assert.ok(!tip.opened);
tip.activated('temporary');
assert.deepEqual(reports,['watch','stop']);
assert.equal(actors.size,1);
assert.ok(tip.opened);
tick(5500);
assert.equal(actors.size,0);
assert.equal(new Guidance().pending,false);
assert.equal(tip.show('guide'),true);
tip.activated('panel');
assert.ok(!tip.card.children[2].text.includes('图钉'));
sync({allowed:false});
assert.equal(timers.size+actors.size,0);
assert.equal(tip.show('test'),false);
sync({fallback:true});
tip.show('locate');
assert.match(tip.card.children[2].text,/未连接/);
tick(2400);
tip.sync({...state,monitor:primary}, settings, 960, 32, 300);
tip.show('test');
assert.equal(tip.line.x,904);
assert.match(tip.card.children[2].text,/时钟/);
const disabled = hintText('test',{...state,shortcut:'conflict'},{...settings,edgeHover:false},false);
assert.equal(disabled.shortcut,'');
assert.match(disabled.body,/已关闭/);
tip.clear();
assert.equal(actors.size+timers.size,0);

const {exportSession, watchSession, requestSession} = await load('session');
const values = [];
const channel = exportSession(bus, () => state, action => tip.show(action));
const unsubscribe = watchSession(value => values.push(value));
channel.changed();
channel.changed();
assert.equal(pending.length,2,'one initial read and one change, duplicates coalesced');
state.shortcut = 'conflict';
channel.changed();
const flush = async () => {
    while (pending.length)
        pending.pop()();
    await Promise.resolve();
};
await flush();
assert.equal(values.length,1);
assert.equal(values[0].shortcut,'conflict','an old reply cannot overwrite current state');
assert.equal(service.Show('launch'),false);
assert.equal(await requestSession('not-a-command'),false);
const test = requestSession('test');
await flush();
assert.equal(await test,true);
tip.clear();
state.ready = false;
channel.changed();
unsubscribe();
await flush();
assert.equal(values.length,1);
assert.equal(signal,null);
channel.destroy();
assert.equal(service,null);
console.log('Onboarding, display hints, privacy, session updates and cleanup passed');
