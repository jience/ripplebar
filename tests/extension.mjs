// Test actual placement and routing logic with synthetic GNOME monitor, focus and blur actors.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';

const restacks = new Set();
const display = {
    get_monitor_in_fullscreen: () => false,
    connect(signal, fn) {
        assert.equal(signal, 'restacked');
        restacks.add(fn);
        return fn;
    },
    disconnect(id) {assert.ok(restacks.delete(id));},
    restack() {for (const fn of [...restacks]) fn();},
};
const layout = {primaryIndex: 1, panelBox: {height: 32}};
const main = {layoutManager: layout, sessionMode: {}, messageTray:{visible:false}, wm:{}};
const watches = new Set();
const pointer = {
    addWatch(interval, callback) {
        const watch = {interval, callback, remove() { watches.delete(watch); }};
        watches.add(watch);
        return watch;
    },
};
let xy = [5, 50];
const timers = new Map(), launches = [];
const edgeTimers = new Map(), hints = new Set();
main.uiGroup = {add_child: actor => hints.add(actor)};
let serial = 0, lastFollowDelay;
const GLib = {
    FileTest: {IS_EXECUTABLE: 1}, file_test: () => true, SOURCE_CONTINUE: true,
    timeout_add(_, ms, fn) {
        if (ms === 260 || ms === 410) {
            edgeTimers.set(++serial, {ms, fn});
            return serial;
        }
        assert.ok([185, 375].includes(ms), 'unexpected follow delay: ' + ms);
        lastFollowDelay = ms;
        timers.set(++serial, fn);
        return serial;
    },
    timeout_add_seconds(_, seconds, fn) {
        assert.equal(seconds, 300);
        timers.set(++serial, fn);
        return serial;
    },
    source_remove: id => timers.delete(id) || edgeTimers.delete(id),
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
const shell = {BlurEffect: class {}, BlurMode: {BACKGROUND: 1}, ActionMode: {NONE:0,NORMAL:1}};
let backdrop;
class Widget {
    constructor(opts) {Object.assign(this,opts);backdrop=this;}
    set_size(w,h) {this.size=[w,h];}
    set_position(x,y) {this.position=[x,y];}
    set_pivot_point() {}
    ease(params) {this.animation=params;}
    add_effect(effect) {this.effect=effect;}
    get_parent() {return this.parent;}
    connect(signal, fn) {assert.equal(signal,'destroy');this.onDestroy=fn;}
    destroy() {
        this.gone=true;
        if (hints.delete(this)) return;
        this.parent.children.splice(this.parent.children.indexOf(this),1);
        this.parent=null;
        this.onDestroy?.();
    }
}
const cityWrites=[], savedCities={weatherCity:'Tokyo'};
let configStore={load:()=>savedCities, save:changes=>cityWrites.push(changes)};
const widgetFields=['dashboardWeather','dashboardFocus','dashboardAgenda','dashboardTransfers',
    'dashboardAi','dashboardFiles','dashboardMonitor'];
const stub = {'./desktop.js':{Desktop:class{}},'./banners.js':{Banners:class{}},'./clock.js':{Clock:class{}},
    './session.js':{exportSession(){}},'./guidance.js':{Guidance:class{}},
    'gi://Meta':{default:{KeyBindingFlags:{NONE:0},external_binding_name_for_action:id=>'key-'+id}},
    './config.js': {defaults:{},dashboardWidgets:Object.fromEntries(widgetFields.map(k=>[k,k])),
        loadConfig:()=>configStore.load(),saveConfig:changes=>configStore.save(changes),watchConfig(){},
        nextWeatherCity:current=>current===savedCities ? {weatherCity:'Paris',weatherLocation:'Paris, FR'} : null,
        selectMonitor(monitors, primary, connector) {
            return monitors?.find(m=>m.connector===connector) ?? primary;
        },
        packet(settings) {
            const key=JSON.stringify(settings);
            return {key, equal: other=>other.key===key};
        },
        displaySettings:s=>s,effectiveTheme:s=>s.theme},
    './system.js': {SystemEvents:class{}},'./i18n.js':{translator(){}},
    'gi://Clutter':{default:{ModifierType:{BUTTON1_MASK:256,BUTTON2_MASK:512,BUTTON3_MASK:1024,
        BUTTON4_MASK:2048,BUTTON5_MASK:4096},AnimationMode:{EASE_OUT_QUAD:1}}},
    'gi://Shell':{default:shell},'gi://St':{default:{Widget,Settings:{get:()=>({enable_animations:true})}}},
    'gi://GLib':{default:GLib},'gi://Gio':{default:Gio},
    'resource:///org/gnome/shell/ui/pointerWatcher.js':{getPointerWatcher:()=>pointer}};
const context = vm.createContext({global:{display,get_current_time:()=>1,get_pointer:()=>xy}});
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
class WindowGroup {
    children=[];
    moves=0;
    insert_child_below(child, sibling) {
        assert.ok(this.children.includes(sibling));
        assert.ok(!child.get_parent());
        child.parent=this;
        this.children.splice(this.children.indexOf(sibling),0,child);
    }
    set_child_below_sibling(child, sibling) {
        assert.equal(child.get_parent(),this);
        this.children.splice(this.children.indexOf(child),1);
        this.children.splice(this.children.indexOf(sibling),0,child);
        this.moves++;
    }
}
let parent=new WindowGroup();
const actor={
    get_parent:()=>parent,
    get_previous_sibling:()=>parent?.children[parent.children.indexOf(actor)-1] ?? null,
};
const app={};
parent.children=[app,actor];
island._window={get_frame_rect:()=>rect,move_frame:(_,x,y)=>Object.assign(rect,{x,y}),
    get_compositor_private:()=>actor};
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
assert.equal(actor.get_previous_sibling(),backdrop);
// Mutter can move the windows below the backdrop without a new Rust geometry packet.
const glassBackdrop=backdrop;
parent.children=[app,actor,backdrop];
display.restack();
assert.equal(actor.get_previous_sibling(),glassBackdrop,'glass must stay behind the island when idle');
assert.equal(parent.children[0],app);
display.restack();
assert.equal(parent.moves,1,'stable ordering should not trigger another restack');
rect.width=832;
island._position(false);
island._action('glass','627,362,45');
assert.deepEqual(backdrop.size,[537,360]);
assert.equal(backdrop.position[0],rect.x+Math.round((832-627)/2)+45);
island._settings.theme='liquid';
island._settings.liquidBlur=48;
island._settings.liquidTone='airy';
island._action('glass','627,362,45');
assert.equal(backdrop.effect.radius,48);
assert.equal(backdrop.effect.brightness,0.92);
parent.children=[app,actor,backdrop];
island._position(false);
assert.equal(actor.get_previous_sibling(),backdrop,'position refresh also repairs liquid blur');
const oldGroup=parent;
oldGroup.children.splice(oldGroup.children.indexOf(actor),1);
parent=null;
display.restack();
assert.ok(glassBackdrop.gone);
assert.deepEqual(oldGroup.children,[app]);
parent=new WindowGroup();
parent.children=[actor];
display.restack();
assert.equal(actor.get_previous_sibling(),backdrop,'restore blur after a temporary unparent');
assert.equal(restacks.size,1);
// The fourth field in new packets is the inset for both sides and the bottom.
island._action('glass','490,283,35,12');
assert.deepEqual(backdrop.size,[466,271]);
assert.deepEqual(backdrop.position,[rect.x+(832-490)/2+12,rect.y]);
island._action('glass','320,42,28,7');
assert.deepEqual(backdrop.size,[306,35]);
island._settings.theme='mist';
island._action('glass','320,42,28,7');
assert.ok(backdrop.gone);
assert.equal(restacks.size,0,'Morning Mist uses no Shell blur, even with a stale glass geometry packet');
assert.deepEqual(parent.children,[actor]);
island._settings.theme='liquid';
island._action('glass','320,42,28,7');
assert.equal(actor.get_previous_sibling(),backdrop);
island._settings.liquidBlur=0;
island._action('glass','627,362,45');
assert.ok(backdrop.gone);
assert.equal(restacks.size,0);
island._settings.theme='glass';
island._action('glass','627,362,45');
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
anchor=2984;
island._position(false);
assert.equal(rect.x+rect.width/2,-768,'use the new primary centre until its clock is allocated');
anchor=-1500;
island._position(false);
assert.deepEqual([rect.x,rect.y],[-1536,32]);
main.sessionMode.isLocked=true;
island._glass('470,271');
assert.ok(backdrop.gone);
assert.equal(restacks.size,0);
display.restack();
assert.deepEqual(parent.children,[actor]);
assert.ok(!island._allowed());
main.sessionMode.isLocked=false;
display.get_monitor_in_fullscreen=()=>true;
assert.ok(!island._allowed());
console.log('Monitor offsets, scale, primary display changes and glass restacking passed');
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
const weatherSettings={...base,scale:1.4,privacy:true,calendar:true,weatherEnabled:true,weatherRank:12};
config._applyConfig(weatherSettings);
config._applyConfig({...weatherSettings,weatherCity:'Tokyo'});
config._applyConfig({...weatherSettings,weatherCity:'Tokyo',weatherUnit:'f'});
assert.equal(desktopChanges,4,'weather and city changes reconfigure the source, local units do not');
config._applyConfig({...weatherSettings,weatherCity:'Tokyo',weatherRank:0});
assert.equal(desktopChanges,5,'a hidden weather panel stops updates');
config._applyConfig({...weatherSettings,weatherCity:'Tokyo',weatherRank:0,weatherLocation:'Tokyo, JP'});
assert.equal(desktopChanges,6,'choosing between cities with the same name updates the source');
config._applyConfig({...weatherSettings,weatherAir:true,weatherRain:true});
config._applyConfig({...weatherSettings,weatherAir:true,weatherRain:true,weatherRainThreshold:80});
config._applyConfig({...weatherSettings,weatherAir:true,weatherRain:true,weatherRainThreshold:80,weatherMotion:false});
assert.equal(desktopChanges,8,'alerts, thresholds and air quality reach the source, motion stays local');
config._allowed=()=>false;
config._desktop.command=()=>{};
config._action('weather-next-city','');
config._allowed=()=>true;
config._desktop.paused=true;
config._action('weather-next-city','');
assert.deepEqual(cityWrites,[],'never change the selected city while locked or sharing');
config._desktop.paused=false;
config._action('weather-next-city','ignored external city');
assert.deepEqual(cityWrites,[{weatherCity:'Paris',weatherLocation:'Paris, FR'}]);
console.log('Visual-only settings preserve desktop state and identical packets are skipped');

const follower=new mod.namespace.default();
const left={index:0,connector:'DP-2',x:-1400,y:-180,width:1400,height:920};
const right={index:1,connector:'HDMI-2',x:0,y:0,width:1920,height:1080};
Object.assign(layout,{primaryIndex:1,primaryMonitor:right,monitors:[left,right]});
let fsIndex=-1;
display.get_monitor_in_fullscreen=i=>fsIndex===i;
const trackedRect={width:614,x:0,y:0};
const mapped=[];
let light,requested;
const surface={
    get_compositor_private:()=>null,
    get_frame_rect:()=>trackedRect,
    move_frame:(_,x,y)=>Object.assign(trackedRect,{x,y}),
    disconnect(){},
};
Object.assign(follower,{
    _owner:':test',_settings:base,_window:surface,_usageJobs:new Map(),
    _banners:{sync(v){mapped.push(v);},restore(){}},_events:{cancel(){}},
    _clock:{
        configure(v){this.enabled=v;}, center(){return this.enabled?950:null;},
        visible(v){this.shown=v;}, approach(){}, unread(v){light=v;},progress(){},cancel(){},
    },
    _interface:{get_string:()=> 'default'}, _bus:{emit_signal(){}},
    _desktop:{configure(){},command(k,v){requested=[k,v];},destroy(){}},
    _client:{owns_window:win=>win.private},_process:{},_privacy(){},
});
const mode=m=>follower._applyConfig({...base,followMode:m});
const point=(x,y,buttons=0)=>{
    xy=[x,y,buttons];
    for (const w of [...watches])
        w.callback(x,y);
};
const settle=(instance=follower)=>{
    const id=instance._followDelay;
    const fn=timers.get(id);
    assert.ok(fn);
    timers.delete(id);
    fn();
};
mode('pointer');
assert.equal(follower._monitor(),right);
assert.equal(watches.size,1);
point(-35,100);
const dwell=follower._followDelay;
point(-150,50);
assert.equal(follower._followDelay,dwell,'dwell applies to a monitor, not an exact pixel');
point(10,55);
assert.equal(timers.size,0,'brief crossings do not move the island');
point(-10,900);
assert.equal(timers.size,0,'ignore gaps outside the logical monitors');
point(-60,25,256);
assert.equal(timers.size,0,'a pressed button keeps the slider or drag on its original screen');
point(-60,32);
const beforeDelayChange=follower._followDelay;
assert.equal(lastFollowDelay,185);
follower._applyConfig({...base,followMode:'pointer',followDelay:375});
assert.ok(!timers.has(beforeDelayChange) && timers.has(follower._followDelay));
assert.equal(lastFollowDelay,375);
xy=[-60,32,256];
settle();
assert.equal(follower._monitor(),right,'recheck button state even if the pointer is stationary');
for (const reason of ['_grabbing','_dragging']) {
    point(-90,31);
    follower[reason]=true;
    settle();
    assert.equal(follower._monitor(),right);
    point(-60,30);
    assert.equal(timers.size,0);
    follower[reason]=false;
    follower._resumeFollow();
    assert.ok(timers.has(follower._followDelay));
    point(20,70);
}
point(-100,-50);
settle();
assert.equal(follower._monitor(),left);
assert.equal(follower._clock.enabled,false);
assert.deepEqual([trackedRect.x+307,trackedRect.y],[-700,-180]);
point(100,30);
settle();
assert.deepEqual([trackedRect.x+307,trackedRect.y],[950,32]);
assert.equal(follower._clock.enabled,true);
fsIndex=0;
point(-50,70);
settle();
assert.equal(mapped.at(-1),false);
assert.equal(watches.size,1,'follow can exit fullscreen monitor');
point(90,30);
settle();
assert.equal(mapped.at(-1),true);
point(-55,250);
main.sessionMode.isLocked=true;
follower._sync();
assert.equal(timers.size,0);
assert.equal(watches.size,0);
assert.equal(follower._clock.shown,false);
main.sessionMode.isLocked=false;
fsIndex=-1;
follower._sync();
assert.equal(timers.size,1);
mode('window');
assert.equal(timers.size,0);
assert.equal(watches.size,0);
let active=0;
const other={get_monitor:()=>active};
display.focus_window=other;
follower._grabbing=true;
follower._followWindow(other);
assert.equal(follower._monitor(),right);
follower._grabbing=false;
follower._resumeFollow();
assert.equal(follower._monitor(),left);
follower._focus();
assert.equal(follower._monitor(),left);
follower._followWindow(surface);
follower._followWindow({private:true,get_monitor:()=>1});
assert.equal(follower._monitor(),left,'ignore all own windows');
active=1;
follower._followWindow(other);
assert.equal(follower._monitor(),right);
active=0;
follower._followWindow(other);
layout.monitors=[right];
assert.equal(follower._monitor(),right,'unplug falls back to primary');
layout.monitors=[left,right];
mode('fixed');
follower._followWindow(other);
assert.equal(follower._monitor(),right);
follower._action('unread','wechat');
assert.equal(light,'wechat');
follower._action('launch','slot');
assert.deepEqual(requested,['launch','slot']);
follower._action('launcher-order','3,2,1');
assert.deepEqual(requested,['launcher-order','3,2,1']);
mode('pointer');
surface.get_compositor_private=()=>actor;
follower._settings={...follower._settings,theme:'liquid',liquidBlur:22};
follower._action('glass','470,271,24');
assert.equal(actor.get_previous_sibling(),backdrop);
follower._overview=true;
follower._sync();
assert.ok(backdrop.gone);
assert.equal(restacks.size,0);
follower._overview=false;
follower._sync();
assert.equal(actor.get_previous_sibling(),backdrop,'restore cached bounds after overview');
assert.equal(restacks.size,1);
parent.children=[actor,backdrop];
display.restack();
assert.equal(actor.get_previous_sibling(),backdrop,'liquid must stay behind the island when idle');
point(12,10);
follower._detach();
assert.equal(restacks.size,0);
assert.deepEqual(parent.children,[actor]);
assert.equal(follower._glassSize,'');
assert.equal(light,'');
assert.equal(timers.size,0);
assert.equal(watches.size,0);
console.log('Pointer dwell, active window, fullscreen, hot unplug, launcher routing and teardown passed');

// A fixed secondary display has no date menu and no pointer-follow watcher.
const edges=[];
const secondary=new mod.namespace.default();
const edgeSettings={...base,connector:'DP-2',edgeHover:true,edgeWidth:168,edgeDelay:260,
    animate:true,magnet:'normal',followMode:'fixed'};
const useEdge=(changes={},force=false)=>secondary._applyConfig({...edgeSettings,...changes},force);
const finishDwell=()=>{
    assert.equal(edgeTimers.size,1);
    const [id,{fn}]=[...edgeTimers][0];
    edgeTimers.delete(id);
    fn();
};
Object.assign(secondary,{
    _owner:':test',_window:surface,_settings:base,_usageJobs:new Map(),
    _banners:{sync(){},restore(){}},_events:{cancel(){}},_desktop:{configure(){},destroy(){}},
    _clock:follower._clock,_bus:{emit_signal(){}},_interface:follower._interface,
    _privacy(){},_sendDesktop(...args){if(args[0]==='edge')edges.push(args.slice(1));},
});
point(-700,-100);
useEdge({},true);
assert.equal(secondary._monitor(),left);
assert.equal(watches.size,1,'edge works without clock magnetism or follow mode');
point(960,0);
point(-700,-181);
point(-700,-177);
point(-785,-179);
point(-616,-179);
assert.equal(edgeTimers.size,0,'only the selected screen and top three pixels');
point(-724,-178);
assert.equal(edgeTimers.size,1);
assert.equal(hints.size,1);
assert.equal([...hints][0].reactive,false);
const first=[...edgeTimers.keys()][0];
point(-718,-178);
assert.ok(edgeTimers.has(first),'small drift is tolerated');
point(-680,-180);
assert.ok(!edgeTimers.has(first),'a horizontal sweep restarts dwell');
point(-680,-175);
assert.equal(edgeTimers.size+hints.size,0,'a quick pass leaves no timer or glow');
point(-709,-179);
xy=[-709,-170,0];
finishDwell();
assert.equal(edges.length,0,'check actual coordinates again at timeout');
point(-710,-179);
finishDwell();
assert.deepEqual(edges,[['enter','-10']]);
assert.equal(hints.size,0);
point(-709,-180);
assert.equal(edgeTimers.size,0,'one trigger per visit');
point(-709,-160);
assert.equal(edges.at(-1)[0],'leave');
useEdge({edgeHover:false});
assert.equal(edges.at(-1)[0],'cancel','cancel even after handoff to GTK');
assert.equal(watches.size,0);
useEdge({lightMotion:true,edgeWidth:80,edgeDelay:410});
point(-750,-180);
assert.equal(edgeTimers.size,0);
point(-700,-180);
assert.equal([...edgeTimers.values()][0].ms,410);
assert.equal(hints.size,0,'reduced motion keeps the gesture without the animation');
xy=[-700,-180,256];
finishDwell();
assert.equal(edges.length,3,'a button pressed during dwell suppresses opening');
point(-701,-179);
assert.equal(edgeTimers.size,0,'release at the edge must not retrigger');
point(-701,-140);
point(-701,-179,1024);
assert.equal(edgeTimers.size,0);
point(-701,-120);
useEdge();
for (const [obj,key] of [[secondary,'_dragging'],[secondary,'_grabbing'],[secondary._desktop,'panel']]) {
    point(-700,-180);
    assert.equal(edgeTimers.size,1);
    obj[key]=true;
    secondary._edge.sample();
    assert.equal(edgeTimers.size+hints.size,0,'file DND, window grabs and explicit panels take priority');
    obj[key]=false;
    point(-698,-179);
    assert.equal(edgeTimers.size,0,'a new visit is required after the gesture');
    point(-698,-130);
}
point(-704,-179);
xy=[-670,-179,0];
finishDwell();
assert.equal(edgeTimers.size,1,'a last-moment horizontal move restarts the timer');
assert.equal(edges.length,3);
point(-670,-160);
for(const [obj,key] of [[main.sessionMode,'isLocked'],[main.messageTray,'visible'],
    [secondary,'_overview'],[secondary._banners,'sharing']]){
    point(-700,-179);
    assert.equal(edgeTimers.size,1);
    obj[key]=true;
    secondary._sync();
    assert.equal(watches.size+edgeTimers.size+hints.size,0);
    point(-700,-150);
    obj[key]=false;
    secondary._sync();
}
point(-700,-180);
fsIndex=0;
finishDwell();
assert.equal(edges.length,3,'fullscreen wins even between samples');
secondary._sync();
assert.equal(watches.size,0);
fsIndex=-1;
point(960,0);
layout.monitors=[right];
useEdge({},true);
assert.equal(secondary._monitor(),right,'an unplugged connector falls back to the primary');
assert.equal(watches.size,0,'the primary clock handles its own hover');
layout.monitors=[left,right];
useEdge({followMode:'pointer'});
point(-700,-179);
settle(secondary);
finishDwell();
assert.deepEqual(edges.at(-1),['enter','0'],'stationary pointer after display follow');
point(900,70);
settle(secondary);
assert.equal(edges.at(-1)[0],'cancel');
point(-700,-179);
settle(secondary);
assert.equal(edgeTimers.size,1);
secondary._detach();
assert.equal(watches.size+edgeTimers.size+hints.size+timers.size,0);
console.log('Secondary edge dwell, handoff, privacy, monitor changes and cleanup passed');

// Summon moves one existing surface only on deliberate input. The connector
// stays the startup location and no gesture rewrites persistent preferences.
const summons=[];
const onDemand=new mod.namespace.default();
Object.assign(onDemand,{
    _owner:':test',_window:surface,_settings:base,_usageJobs:new Map(),
    _banners:{sync(value){summons.push(['visible',value]);},restore(){}},_events:{cancel(){}},
    _desktop:{configure(){},destroy(){}},_clock:{...follower._clock},
    _bus:{emit_signal(){}},_interface:follower._interface,_privacy(){},
    _sendDesktop(...args){summons.push(args);},
});
const summonMode={...edgeSettings,connector:'HDMI-2',followMode:'summon'};
point(100,200);
onDemand._applyConfig(summonMode,true);
assert.equal(onDemand._monitor(),right);
assert.equal(watches.size,1);
point(-710,200);
assert.equal(timers.size+edgeTimers.size,0,'normal motion alone must never switch screens');
assert.equal(onDemand._monitor(),right);
point(-698,-179);
assert.equal(hints.size,1);
point(-700,230);
assert.equal(hints.size+edgeTimers.size,0);
point(-698,-179);
finishDwell();
assert.equal(onDemand._monitor(),left);
assert.equal(onDemand._settings.connector,'HDMI-2');
assert.deepEqual(summons.at(-1),['edge','summon','2']);
assert.deepEqual([trackedRect.x+307,trackedRect.y],[-700,-180]);
point(-680,-160);
assert.equal(summons.at(-1)[1],'leave');
point(950,12);
assert.equal(onDemand._monitor(),left);
assert.equal(onDemand._summonPrimary('hover'),true);
assert.equal(onDemand._monitor(),right);
assert.deepEqual([trackedRect.x+307,trackedRect.y],[950,32]);
point(-300,290);
onDemand._activateShortcut();
assert.deepEqual(summons.at(-1),['summon','keys']);
assert.equal(onDemand._monitor(),left);
onDemand._desktop.panel='files';
onDemand._activateShortcut();
assert.deepEqual(summons.at(-1),['keys'],'a second press on the same monitor toggles normally');
point(950,12);
assert.equal(onDemand._summonPrimary('hover'),false,'passive visits never move an explicit tool');
assert.equal(onDemand._summonPrimary('toggle'),true);
assert.deepEqual(summons.at(-1),['summon','clock']);
assert.equal(onDemand._monitor(),right);
onDemand._desktop.panel='';
point(-700,40);
for (const [obj,key] of [[onDemand,'_dragging'],[onDemand,'_grabbing'],[onDemand,'_overview'],
    [onDemand._banners,'sharing'],[main.messageTray,'visible'],[main.sessionMode,'isLocked']]) {
    const before=summons.length;
    obj[key]=true;
    onDemand._activateShortcut();
    assert.equal(summons.length,before);
    assert.equal(onDemand._monitor(),right);
    obj[key]=false;
}
point(-700,-180);
fsIndex=0;
finishDwell();
onDemand._activateShortcut();
assert.equal(onDemand._monitor(),right,'a fullscreen destination rejects both edge and shortcut');
fsIndex=1;
onDemand._sync();
point(-700,-60);
point(-700,-180);
finishDwell();
assert.equal(onDemand._monitor(),left,'leave fullscreen for a usable destination');
assert.deepEqual(summons.slice(-2),[['visible',true],['edge','summon','0']]);
assert.equal(onDemand._summonPrimary('toggle'),false);
fsIndex=-1;
const above={index:3,x:0,y:-900,width:1600,height:900};
layout.monitors=[right,above,left];
point(800,-899);
finishDwell();
assert.equal(onDemand._monitor(),above);
assert.deepEqual([trackedRect.x+307,trackedRect.y],[800,-900]);
point(-700,-180);
layout.monitors=[right];
onDemand._applyConfig(summonMode,true);
assert.equal(onDemand._monitor(),right);
assert.equal(watches.size+timers.size+edgeTimers.size+hints.size,0,'unplug disarms other edges');
point(1100,220);
layout.monitors=[left,right];
onDemand._grabbing=true;
onDemand._applyConfig(summonMode,true);
assert.equal(watches.size,0);
onDemand._grabbing=false;
onDemand._resumeFollow();
assert.equal(watches.size,1,'restore edge monitoring after a display was connected mid-grab');
point(-700,50);
onDemand._applyConfig({...summonMode,edgeHover:false},true);
assert.equal(watches.size,0,'shortcut works without edge monitoring');
onDemand._activateShortcut();
assert.equal(onDemand._monitor(),left);
onDemand._applyConfig({...summonMode,edgeHover:false,theme:'mist'});
assert.equal(onDemand._monitor(),left,'unrelated settings keep the chosen destination');
onDemand._detach();
assert.equal(watches.size+timers.size+edgeTimers.size+hints.size,0);
console.log('On-demand shortcuts, clock, remote edges, fullscreen, grabs and hotplug passed');

const registry=new mod.namespace.default();
let help,changed=0;
const registrations=[],released=[],bindings=[];
main.wm.allowKeybinding=(name,flags)=>bindings.push([name,flags]);
display.grab_accelerator=key=>{
    registrations.push(key);
    if (key==='invalid') throw Error('invalid shortcut');
    return key==='busy' ? 0 : 24;
};
display.ungrab_accelerator=id=>released.push(id);
context.global.backend={get_monitor_manager:()=>({get_monitor_for_connector(name){
    return layout.monitors.find(m=>m.connector===name)?.index ?? -1;
}})};
Object.assign(registry,{
    _settings:base,_owner:':registry',_window:surface,_sharing:new Map(),_banners:{sync(){}},_events:{},
    _interface:config._interface,_bus:{emit_signal(){}},_clock:follower._clock,
    _desktop:{configure(){}},_privacy(){},_session:{changed(){changed++;}},
    _guidance:{sync(...args){help=args;}},
});
const choose=(key,connector='DP-2')=>registry._applyConfig({...base,connector,followMode:'fixed',
    shortcut:!!key,shortcutKey:key});
choose('busy');
assert.equal(help[0].shortcut,'conflict');
assert.equal(help[0].monitor.index,0);
assert.equal(help[0].primary.index,1);
assert.equal(help[0].fallback,false);
assert.equal(help[2],-700);
assert.equal(help[3],-180);
choose('busy');
assert.equal(registrations.length,1,'avoid repeated shortcut grabs when unrelated settings change');
choose('free');
assert.equal(help[0].shortcut,'active');
assert.equal(help[0].shortcutKey,'free');
choose('invalid','disconnected');
assert.equal(help[0].fallback,true);
assert.equal(help[0].monitor.index,1);
assert.equal(help[0].shortcut,'conflict');
assert.deepEqual(released,[24]);
assert.deepEqual(bindings,[['key-24',1],['key-24',0]]);
choose(null);
assert.equal(help[0].shortcut,'disabled');
assert.ok(changed>0);
for (const [obj,key,reason] of [[main.sessionMode,'isLocked','locked'],[registry,'_overview','overview'],
    [registry._clock,'calendarOpen','calendar'],[main.messageTray,'visible','banner']]) {
    obj[key]=true;
    registry._syncSession();
    assert.equal(help[0].allowed,false);
    assert.equal(help[0].reason,reason);
    obj[key]=false;
}
fsIndex=0;
assert.equal(registry._sessionState().reason,'fullscreen');
fsIndex=-1;
registry._sharing.set('sample',true);
assert.equal(registry._sessionState().reason,'sharing');
registry._sharing.clear();
assert.equal(registry._sessionState().allowed,true);
registry._owner=null;
assert.equal(registry._sessionState().ready,false);
console.log('Active monitor, fallback, shortcut registration and guidance visibility passed');

// History and client identity are private Desktop messages. State keeps its
// original signature and precedes the per-render chat association.
const receiver = new mod.namespace.default();
const sent = [];
GLib.Variant = class {
    constructor(type, fields) {
        assert.equal(type, '(sss)');
        this.fields = Array.from(fields);
    }
};
Object.assign(receiver, {
    _owner: ':1.123', _settings: {banners:true,history:true}, _banners: {sharing:false},
    _bus: {emit_signal(owner, _path, _iface, name, payload) {
        assert.equal(owner, ':1.123');
        sent.push([name, ...payload.fields]);
    }},
});
const sendBanner = (serial, history = null, client = 'wechat') => {
    sent.length = 0;
    receiver._sendBanner({fields:[serial,true,'title','body','icon']}, {serial,client,history});
    return sent;
};
const history = {app:'wechat\tWeChat',text:'title\tbody'};
assert.deepEqual(sendBanner(12, history), [
    ['Desktop','notice-app','wechat\tWeChat','title\tbody'],
    ['State',12,true,'title','body','icon'],
    ['Desktop','chat-source','wechat','12'],
]);
assert.deepEqual(sendBanner(13), [
    ['State',13,true,'title','body','icon'], ['Desktop','chat-source','wechat','13'],
], 'new serial for a repeated render is still associated with the chat application');
receiver._settings.history = false;
assert.deepEqual(sendBanner(14, history, 'dingtalk'), [
    ['State',14,true,'title','body','icon'], ['Desktop','chat-source','dingtalk','14'],
], 'history opt-out leaves display and chat association intact');
receiver._settings.history = true;
receiver._banners.sharing = true;
assert.deepEqual(sendBanner(15, history).map(([name]) => name), ['State'], 'no source events while sharing');
receiver._banners.sharing = false;
receiver._settings.banners = false;
assert.deepEqual(sendBanner(16, history).map(([name]) => name), ['State'], 'no source events for native-only mode');
receiver._owner = null;
assert.deepEqual(sendBanner(17, history), [], 'never broadcast without a verified owner');
console.log('Private notification history and per-render chat-source routing passed');

// Exercise the owned DesktopAction → config store → Configure → receipt path.
const dashboard = new mod.namespace.default();
const initialBoard = {
    dashboardRank:1, dashboardSmart:true, dashboardLayout:'grid', dashboardFeatured:'focus',
    weatherRank:13, focusRank:4, agendaRank:6, transfersRank:11, aiRank:9, filesRank:3, monitorRank:7,
    dashboardWeather:1, dashboardFocus:2, dashboardAgenda:3, dashboardTransfers:4, dashboardAi:5,
    dashboardFiles:6, dashboardMonitor:7, sharePrivacy:true, weatherEnabled:true,
};
const boardEvents=[], boardWrites=[];
let boardConfig, broken;
configStore={
    load() {
        if (broken==='load') throw Error('read failed');
        return {...boardConfig};
    },
    save(changes) {
        if (broken==='save') throw Error('write failed');
        boardWrites.push({...changes});
        if (broken!=='ignored') Object.assign(boardConfig,changes);
    },
};
Object.assign(dashboard,{
    _owner:':1.41', _banners:{sharing:false}, _sharing:new Map(), _clock:{calendarOpen:false,configure(){}},
    _monitor:()=>right, _desktop:{paused:false,command(){assert.fail('invalid dashboard actions must not fall through');}},
    _events:{}, _interface:config._interface, _privacy(){},
    _bus:{emit_signal(owner, _path, _iface, name, payload) {
        assert.equal(owner, ':1.41');
        if (name==='Configure') {
            assert.deepEqual(JSON.parse(payload.key),boardConfig,'send the newly loaded configuration');
            boardEvents.push('configure');
        } else {
            assert.equal(name, 'Desktop');
            boardEvents.push(payload.fields);
        }
    }},
});
function dashboardRequest(action, arg, overrides={}, edit=()=>{}) {
    boardConfig={...initialBoard,...overrides};
    dashboard._settings={...boardConfig};
    dashboard._lastConfig=null;
    boardEvents.length=boardWrites.length=0;
    edit(boardConfig);
    dashboard._action('dashboard-'+action,arg);
}
const auditBoard = action => assert.deepEqual(boardEvents,['configure',['dashboard-saved',action,'']]);
const ranks = () => widgetFields.map(k=>boardConfig[k]);
dashboardRequest('order','ai,weather,focus');
auditBoard('order');
assert.deepEqual(ranks(), [2,5,3,4,1,6,7], 'only supplied cards exchange slots');
assert.deepEqual(boardWrites,[{
    dashboardSmart:false,dashboardFeatured:'auto',dashboardWeather:2,dashboardFocus:5,dashboardAgenda:3,
    dashboardTransfers:4,dashboardAi:1,dashboardFiles:6,dashboardMonitor:7,
}]);
assert.equal(boardConfig.dashboardLayout,'grid');
dashboardRequest('order','monitor,files,ai,transfers,agenda,focus,weather');
assert.deepEqual(ranks(), [7,6,5,4,3,2,1]);
auditBoard('order');
dashboardRequest('order','ai,weather',{dashboardFocus:0,agendaRank:0,dashboardAgenda:1,dashboardAi:7});
assert.deepEqual(ranks(),[5,0,2,3,1,4,6],
    'ties are stable, hidden cards stay at zero and navigation-hidden items keep their slots');
auditBoard('order');
dashboardRequest('order','weather,focus',{},s=>Object.assign(s,{dashboardFocus:7,dashboardMonitor:2}));
assert.deepEqual(ranks(),[1,7,3,4,5,6,2],'a concurrently changed inactive slot is preserved');
auditBoard('order');
dashboardRequest('feature','ai');
assert.deepEqual(boardWrites,[{dashboardLayout:'auto',dashboardFeatured:'ai'}]);
assert.equal(boardConfig.dashboardSmart,true);
auditBoard('feature');
dashboardRequest('feature','auto');
assert.deepEqual(boardWrites,[{dashboardLayout:'auto',dashboardFeatured:'auto'}]);
auditBoard('feature');
for (const [action,arg] of [['feature','focus'],['order','weather,focus']]) {
    dashboardRequest(action,arg,{dashboardLayout:'auto',dashboardSmart:false,
        dashboardFeatured:action==='feature' ? 'focus' : 'auto'});
    assert.equal(boardWrites.length,0,'matching edits do not rewrite the file');
    auditBoard(action);
    boardEvents.length=0;
    dashboard._action('dashboard-'+action,arg);
    assert.deepEqual(boardEvents,[['dashboard-saved',action,'']],
        'identical Configure packets can be skipped without losing the receipt');
}
function rejected(action, arg, overrides, edit) {
    dashboardRequest(action,arg,overrides,edit);
    assert.deepEqual(boardWrites,[], 'refuse invalid or stale dashboard edits');
    assert.deepEqual(boardEvents,[], 'invalid edits do not acknowledge success');
}
for (const value of [null,1,'','weather','focus,focus','ai,usage','focus,auto','focus,constructor',
    'weather,focus,',',focus','ai,files\n','weather, ai','WEATHER,ai','ai,files,ai',
    'weather,focus,agenda,transfers,ai,files,monitor,files','x'.repeat(1000)]) {
    rejected('order',value);
}
for (const value of [undefined,'','usage','__proto__','files,monitor','focus\t','dashboard','music'])
    rejected('feature',value);
for (const [action,arg] of [['feature','ai'],['order','files,ai']]) {
    for (const state of [{dashboardRank:0},{aiRank:0},{dashboardAi:0},{dashboardAi:8},{dashboardAi:1.5},
        {dashboardLayout:undefined},{dashboardFeatured:undefined},{dashboardMonitor:undefined}]) {
        rejected(action,arg,state);
        rejected(action,arg,{},s=>Object.assign(s,state));
    }
    for (const [obj,key,value] of [[dashboard,'_owner',null],[main.sessionMode,'isLocked',true],
        [main.sessionMode,'isGreeter',true],[dashboard._desktop,'paused',true],[dashboard._desktop,'panel','files'],
        [dashboard._banners,'sharing',true],[main.messageTray,'visible',true]]) {
        const old=obj[key];
        obj[key]=value;
        rejected(action,arg);
        obj[key]=old;
    }
    dashboard._sharing.set('sample',true);
    rejected(action,arg);
    dashboard._sharing.clear();
    for (broken of ['load','save','ignored']) {
        dashboardRequest(action,arg);
        assert.deepEqual(boardEvents.at(-1),['dashboard-saved','error','']);
        assert.ok(!boardEvents.some(event=>event[1]===action),'never acknowledge a failed write');
    }
    broken=null;
}
console.log('Dashboard slot ordering, featured cards, stale edits, privacy and save receipts passed');
