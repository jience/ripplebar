// Test actual placement and routing logic with synthetic GNOME monitor, focus and blur actors.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';

const display = {get_monitor_in_fullscreen: () => false};
const layout = {primaryIndex: 1, panelBox: {height: 32}};
const main = {layoutManager: layout, sessionMode: {}};
const timers = new Map(), launches = [];
let serial = 0;
const GLib = {
    FileTest: {IS_EXECUTABLE: 1}, file_test: () => true, SOURCE_CONTINUE: true,
    timeout_add_seconds(_, seconds, fn) {
        assert.equal(seconds, 300);
        timers.set(++serial, fn);
        return serial;
    },
    source_remove: id => timers.delete(id),
};
const Gio = {
    SubprocessFlags: {STDOUT_SILENCE: 1, STDERR_SILENCE: 2},
    Subprocess: {new(args, flags) {
        assert.equal(flags, 3);
        const proc = {args: Array.from(args), wait_finish() {},
            wait_async(_, done) {this.done = () => done(this, {});},
            send_signal(signal) {this.signal = signal;}};
        launches.push(proc);
        return proc;
    }},
};
const shell = {BlurEffect: class {}, BlurMode: {BACKGROUND: 1}};
let backdrop;
class Widget {
    constructor(opts) {Object.assign(this,opts);backdrop=this;}
    set_size(w,h) {this.size=[w,h];}
    set_position(x,y) {this.position=[x,y];}
    add_effect() {}
    destroy() {this.gone=true;}
}
const stub = {'./desktop.js':{Desktop:class{}},'./banners.js':{Banners:class{}},'./clock.js':{Clock:class{}},
    './config.js': {defaults:{},loadConfig(){},selectMonitor(){},watchConfig(){},
        packet(settings) {
            const key=JSON.stringify(settings);
            return {key, equal: other=>other.key===key};
        },
        displaySettings:s=>s,effectiveTheme:s=>s.theme},
    './system.js': {SystemEvents:class{}},'./i18n.js':{translator(){}},
    'gi://Shell':{default:shell},'gi://St':{default:{Widget}},
    'gi://GLib':{default:GLib},'gi://Gio':{default:Gio}};
const context = vm.createContext({global:{display,get_current_time:()=>1}});
const mod = new vm.SourceTextModule(readFileSync(new URL('../extension/extension.js',import.meta.url),'utf8'),{context});
await mod.link(async spec=>{
    const values=stub[spec]??(spec.startsWith('gi://')?{default:{}}:
        spec.endsWith('/main.js')?main:{Extension:class{},InjectionManager:class{},Urgency:{},getMixerControl(){}});
    return new vm.SyntheticModule(Object.keys(values),function(){
        for(const [key,v] of Object.entries(values))this.setExport(key,v);
    },{context});
});
await mod.evaluate();
const island=new mod.namespace.default();
let monitor={index:1,x:1920,y:120,width:2048};
let anchor=2984;
const rect={width:512,x:0,y:0};
const parent={insert_child_below() {}};
island._window={get_frame_rect:()=>rect,move_frame:(_,x,y)=>Object.assign(rect,{x,y}),
    get_compositor_private:()=>({get_parent:()=>parent})};
island._settings={theme:'glass',radius:28,scale:1.2};
island._clock={center:()=>anchor};
island._monitor=()=>monitor;
island._position(false);
assert.deepEqual([rect.x,rect.y],[2728,152]);
rect.width=624;
island._position(false);
assert.equal(rect.x+rect.width/2,anchor);
rect.width=512;
island._position(false);
island._action('glass','470,271');
assert.equal(backdrop.reactive,false);
assert.deepEqual(backdrop.position,[2783,152]);
rect.width=832;
island._position(false);
island._action('glass','627,362,45');
assert.deepEqual(backdrop.size,[537,360]);
assert.equal(backdrop.position[0],rect.x+Math.round((832-627)/2)+45);
monitor={index:0,x:-700,y:0,width:700};
anchor=null;
island._position(false);
assert.equal(rect.x+rect.width/2,-350);
rect.width=512;
monitor={index:0,x:-1536,y:0,width:1536};
anchor=null;
island._glassSize='470,271';
island._position(false);
assert.deepEqual([rect.x,rect.y],[-1024,0]);
assert.deepEqual(backdrop.position,[-969,0]);
layout.primaryIndex=0;
anchor=-1500;
island._position(false);
assert.deepEqual([rect.x,rect.y],[-1536,32]);
main.sessionMode.isLocked=true;
island._glass('470,271');
assert.ok(backdrop.gone);
assert.ok(!island._allowed());
main.sessionMode.isLocked=false;
display.get_monitor_in_fullscreen=()=>true;
assert.ok(!island._allowed());
console.log('Monitor offsets, scale, primary display changes and blur cleanup passed');
island.path='/home/test/extension';
island._usageJobs=new Map();
island._settings={aiRank:8, ChatGPTEnabled:true, DeepSeekEnabled:true, ClaudeAuto:true, GeminiAuto:true};
island._syncUsage(false);
assert.equal(launches.length,0);
Object.assign(island._settings,{ChatGPTAuto:true,DeepSeekAuto:true,DeepSeekManual:true});
island._syncUsage(false);
island._syncUsage(false);
assert.deepEqual(launches[0].args,['/home/test/extension/island-usage','codex','--auto']);
assert.equal(timers.size,1);
timers.get(1)();
assert.equal(launches.length,1);
launches[0].done();
display.get_monitor_in_fullscreen=()=>false;
island._action('refresh-usage','');
timers.get(1)();
assert.equal(launches.length,2);
island._settings.DeepSeekManual=false;
island._syncUsage(false);
assert.equal(launches[2].args[1],'deepseek');
island._settings.ChatGPTEnabled=false;
island._syncUsage(false);
assert.equal(launches[1].signal,15);
assert.equal(timers.size,1);
island._syncUsage(true);
assert.equal(launches[2].signal,15);
assert.equal(timers.size,0);
island._settings.aiRank=0;
island._syncUsage(false);
assert.equal(launches.length,3);
console.log('Automatic queries, overlapping requests, manual override, privacy and timer cleanup passed');
const config = new mod.namespace.default();
let repositions=0,packets=0,desktopChanges=0;
const base={theme:'adaptive',layout:'inline',scale:1.25};
Object.assign(config,{
    _owner:':test',_banners:{},_events:{},_settings:base,
    _interface:{get_string:()=> 'default'},_clock:{configure(){}},
    _privacy(){},_position(){repositions++;},_monitor:()=>monitor,
    _desktop:{configure(){desktopChanges++;}},_bus:{emit_signal(){packets++;}},
});
config._applyConfig(base,true);
config._applyConfig({...base,scale:1.4});
config._applyConfig({...base,scale:1.4});
assert.deepEqual([repositions,packets,desktopChanges],[1,2,1]);
config._applyConfig({...base,scale:1.4,privacy:true,calendar:true});
assert.deepEqual([repositions,packets,desktopChanges],[2,3,2]);
console.log('Visual-only settings preserve desktop state and identical packets are skipped');
