// node --experimental-vm-modules tests/clock.mjs
// Exercise the production module with stand-ins for the compositor actors.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';

let id = 0;
const timers = new Map();
const events = [];
class Actor {
    listeners = new Map();
    children = [];
    constructor(props) { Object.assign(this, props); }
    connect(name, fn) { this.listeners.set(++id, {name, fn}); return id; }
    disconnect(n) { assert.ok(this.listeners.delete(n)); }
    notify(name, ...args) {
        for (const signal of this.listeners.values()) {
            if (signal.name === name)
                return signal.fn(this, ...args);
        }
    }
    add_child(child) { this.children.push(child); }
    insert_child_at_index(child, i) { this.children.splice(i, 0, child); }
    set_child(child) { this.child = child; }
    get_child() { return this.child; }
    set_pivot_point() {}
    set_position(x,y) {this.x=x;this.y=y;}
    set_size(width,height) {this.width=width;this.height=height;}
    ease(props) {this.animation=props;}
    remove_all_transitions() {this.animation=null;}
    get_transformed_position() { return [this.x ?? 0, this.y ?? 0]; }
    get_transformed_size() { return [this.width, 28]; }
    destroy() { this.destroyed = true; }
}
const box = new Actor();
const label = new Actor({mapped:true, x:3788, width:152, get_parent:() => box});
const menu = new Actor({x:3762,width:204,menu:new Actor(), container:new Actor(), _clockDisplay:label});
const glib = {
    timeout_add(_, delay, fn) { timers.set(++id, {fn, delay}); return id; },
    idle_add(_, fn) { timers.set(++id, {fn}); return id; },
    source_remove(n) { timers.delete(n); },
    Variant: class { constructor(type, args) { this.args=args; } },
    get_monotonic_time: () => 100000,
};
const motion = {enable_animations:true};
const st = {Bin:Actor, Button:Actor, BoxLayout:Actor, Widget:Actor, Icon:Actor, Label:Actor,
    Settings:{get:()=>motion}};
const clutter = {FixedLayout:class {},ActorAlign:{CENTER:0}, EventType:{BUTTON_PRESS:1}, EVENT_STOP:true, EVENT_PROPAGATE:false,
    ModifierType:{BUTTON1_MASK:256,BUTTON2_MASK:512,BUTTON3_MASK:1024,BUTTON4_MASK:2048,BUTTON5_MASK:4096},
    AnimationMode:{EASE_OUT_QUAD:1,EASE_IN_OUT_SINE:2,EASE_OUT_BACK:3}};
const main = {uiGroup:new Actor(),panel:{statusArea:{dateMenu:menu},_centerBox:new Actor()},overview:{visible:false}};
main.layoutManager={primaryMonitor:{x:2560,y:0,width:2608,height:1440}};
const gi = {Clutter:clutter, GLib:glib, Gio:{}, St:st};
let pointer=[3883,14];
const context = vm.createContext({global:{get_pointer:() => pointer}});
const mod = new vm.SourceTextModule(readFileSync(new URL('../extension/clock.js', import.meta.url),'utf8'),{context});
await mod.link(async spec => {
    const values = spec.startsWith('gi://') ? {default:gi[spec.slice(5)]} : main;
    return new vm.SyntheticModule(Object.keys(values),function(){
        for (const [key,val] of Object.entries(values)) this.setExport(key,val);
    },{context});
});
await mod.evaluate();
const clock = new mod.namespace.Clock((k,p) => events.push([k,...p.args]),()=>{},()=>{});
const settings={layout:'inline',theme:'adaptive',hover:150,clockHover:true,animate:false,middle:true};
clock.configure(true, settings);
assert.equal(clock.center(),3864);
clock.update('music','');
const [left,right]=box.children;
left.x=3762;
right.x=3940;
assert.ok(left.visible && right.visible && left.width===right.width);
clock.progress('0.25');
const progress=main.uiGroup.children[0];
assert.equal(progress.reactive,false);
assert.equal(progress.x,3788);
assert.equal(progress.y,26);
assert.equal(progress.children[0].width,38);
clock.progress('3');
assert.equal(progress.children[0].width,152);
assert.equal(main.uiGroup.children.length,1);
assert.ok(right.child.children[0].style.includes('#70efcf'));
function press(x,button){
    return menu.notify('captured-event',{get_coords:()=>[x,15],get_button:()=>button,type:()=>1});
}
assert.equal(press(3850,1),false);
assert.equal(press(3763,1),true);
assert.equal(events.pop()[1],'raise');
assert.equal(press(3942,1),true);
assert.equal(events.pop()[1],'toggle');
assert.equal(press(3850,3),true);
assert.equal(events.pop()[1],'tools');
clock.update('focus','19:20');
assert.equal(progress.destroyed,true);
clock.progress('0.75');
assert.equal(main.uiGroup.children.length,1);
assert.equal(right.child.text,'19:20');
assert.equal(left.width,right.width);
assert.equal(press(3942,1),true);
assert.equal(events.pop()[1],'focus');
clock.update('weather','clear-night|12°');
assert.equal(left.child.icon_name,'weather-clear-night-symbolic');
assert.equal(right.child.text,'12°');
assert.equal(left.width,right.width);
assert.equal(press(3763,1),true);
assert.equal(events.pop()[1],'weather');
assert.equal(press(3850,1),false,'clock still opens the calendar');
clock.update('weather','showers|~8°');
assert.ok(right.child.style.includes('#ffac71'));
clock.update('dashboard','◷ 18:14|CPU 37%');
assert.equal(left.child.text,'◷ 18:14');
assert.equal(right.child.text,'CPU 37%');
assert.equal(left.width,right.width);
for (const side of [3763,3942]) {
    assert.equal(press(side,1),true);
    assert.equal(events.pop()[1],'dashboard');
}
assert.equal(press(3850,1),false,'calendar remains accessible between the summaries');
clock.update('dashboard','~12°C');
assert.equal(right.child.icon_name,'view-grid-symbolic');
clock.update('music','');
menu.hover=true;
menu.notify('notify::hover');
menu.hover=false;
menu.notify('notify::hover');
assert.equal(timers.size,0);
assert.equal(events.length,0);
menu.hover=true;
menu.notify('notify::hover');
const timer=timers.get(clock._delay);
assert.equal(timer.delay,150);
timers.clear();
timer.fn();
assert.deepEqual(events.pop(),['ClockHover',true,19]);
clock.configure(true,{...settings,scale:1.4,glow:0.35});
assert.equal(clock._over,true);
assert.equal(events.length,0,'appearance update must not release clock hover');
clock.configure(true,{...settings,colorMode:'art'});
clock.setArtAccent('#aa78ff');
clock.update('music','');
assert.ok(right.child.children[0].style.includes('#aa78ff'));
clock.configure(true,{...settings,colorMode:'custom',accentColor:'#56abcd'});
assert.ok(right.child.children[0].style.includes('#56abcd'));
menu.menu.isOpen=true;
menu.menu.notify('open-state-changed');
assert.deepEqual(events.pop(),['ClockHover',false,0]);
assert.ok(clock.calendarOpen);
clock.configure(true,{...settings,layout:'stacked'});
assert.ok(!left.visible && !right.visible);
assert.equal(clock.center(),3864);
clock.configure(false,settings);
assert.equal(clock.center(),null);
menu.menu.isOpen=false;
menu.hover=false;
const magnet={...settings,animate:true,magnet:'normal',effect:'ripple'};
clock.configure(true,magnet);
clock.approach(3883,65);
const halo=clock._halo;
assert.equal(halo.reactive,false);
assert.ok(halo.animation.scale_x>1 && halo.animation.translation_x>0);
assert.equal(clock.center(),3864);
assert.equal(timers.size,0,'pointer in app title bar must not expand clock');
clock.approach(3883,14);
pointer=[3890,130];
const crossed=clock._delay;
timers.get(crossed).fn();
timers.delete(crossed);
assert.equal(events.length,0,'leave before dwell completes');
pointer=[3883,14];
clock.approach(3883,14);
const dwell=clock._delay;
assert.equal(timers.get(dwell).delay,150);
clock.approach(3884,14);
assert.equal(clock._delay,dwell,'small movements keep the original dwell');
timers.get(dwell).fn();
timers.delete(dwell);
assert.deepEqual(events.pop(),['ClockHover',true,19]);
assert.equal(clock._overlay.children.length,3);
assert.equal(press(3850,1),false,'clock still opens native calendar');
clock.approach(3883,240);
assert.deepEqual(events.pop(),['ClockHover',false,0]);
assert.equal(halo.animation.opacity,0);
halo.animation.onComplete();
assert.equal(clock._halo,null);
clock.approach(3883,14);
clock.configure(true,{...magnet,lightMotion:true});
assert.equal(clock._halo,null);
assert.equal(timers.size,0);
clock.approach(3883,14);
assert.equal(clock._halo,null);
clock.unread('wechat');
assert.equal(clock._light.opacity,220,'reduced motion keeps a static lamp');
assert.ok(clock._light.child.style.includes('#42e589'));
assert.ok(clock._light.x>=menu.x+menu.width);
assert.equal(timers.size,0);
clock._light.notify('clicked');
assert.deepEqual(events.pop(),['ClockAction','inbox']);
clock.configure(true,magnet);
clock.unread('dingtalk');
assert.ok(clock._light.child.style.includes('#53b8ff'));
clock.approach(clock._light.x+2,14);
assert.equal(clock._delay,0,'unread button does not also expand clock');
assert.equal(timers.size,1);
assert.equal(timers.get(clock._breath).delay,1500);
clock.unread('dingtalk');
assert.equal(timers.size,1,'one timer only');
clock.visible(false);
assert.equal(clock._light,null);
assert.equal(timers.size,0);
clock.visible(true);
assert.ok(clock._light);
motion.enable_animations=false;
clock.visible(true);
assert.equal(timers.size,0);
clock.approach(3883,14);
assert.equal(clock._halo,null);
motion.enable_animations=true;
clock.unread('');
assert.equal(clock._light,null);
clock.unread('other');
assert.equal(clock._light,null);
clock.unread('wechat');
clock.configure(true,{...magnet,unreadLight:false});
assert.equal(clock._light,null);
clock.configure(false,magnet);
assert.equal(clock._light,null,'no primary lamp while the island is on a secondary display');
clock.configure(true,magnet);
assert.ok(clock._light);
clock.approach(3883,14);
clock.destroy();
assert.ok(left.destroyed && right.destroyed && menu.listeners.size===0 && timers.size===0);
assert.equal(clock.center(),null,'destroying a clock clears its primary anchor');

const summon = {...magnet,followMode:'summon'};
const requests = [];
let allowed = true;
let repositioned = 0;
const remote = new mod.namespace.Clock((k,p) => events.push([k,...p.args]),()=>repositioned++,()=>{},intent=>{
    requests.push(intent);
    if (!allowed)
        return false;
    remote.configure(true,summon);
    // Moving the island synchronously refreshes the pointer watcher.
    remote.approach(...pointer);
    return true;
});
function hover(value) {
    menu.hover = value;
    menu.notify('notify::hover');
}
function fireDelay() {
    const source = remote._delay;
    const pending = timers.get(source);
    assert.ok(pending,'expected a single pending clock dwell');
    assert.equal(pending.delay,150);
    timers.delete(source);
    pending.fn();
}
pointer = [3883,14,0];
for (const followMode of ['fixed','pointer','window']) {
    remote.configure(false,{...summon,followMode});
    hover(true);
    assert.equal(press(3883,3),false);
    assert.equal(timers.size,0);
    hover(false);
}
remote.configure(false,summon);
assert.equal(remote.center(),null);
assert.equal(remote.magnetic,false);
hover(true);
fireDelay();
assert.deepEqual(requests.splice(0),['hover']);
assert.deepEqual(events.splice(0),[['ClockHover',true,19]]);
assert.equal(timers.size,0,'reconfiguring and resampling must not add a second dwell');
assert.equal(remote.center(),3864);
hover(false);
remote.approach(3883,100);
assert.deepEqual(events.splice(0),[['ClockHover',false,0]]);

remote.configure(false,summon);
hover(true);
assert.equal(press(3883,1),false,'the calendar keeps the native press');
assert.equal(press(3883,2),false,'no media action on a disabled clock');
assert.equal(timers.size,0);
assert.equal(press(menu.x+3,3),false,'no summon through a hidden inline slot');
assert.equal(requests.length,0);
hover(false);
hover(true);
pointer[2]=clutter.ModifierType.BUTTON3_MASK;
assert.equal(press(3883,3),true);
pointer[2]=0;
assert.deepEqual(requests.splice(0),['toggle']);
assert.equal(events.length,0,'a cross-display right click is handled exactly once by Shell');
assert.equal(timers.size,0,'right click cancels the queued hover');
assert.equal(press(3883,3),true);
assert.deepEqual(events.splice(0),[['ClockAction','tools']],'same-display right click keeps its action');
hover(false);

remote.configure(false,summon);
allowed=false;
hover(true);
fireDelay();
assert.equal(press(3883,3),false);
assert.deepEqual(requests.splice(0),['hover','toggle']);
assert.equal(events.length,0,'a blocked summon must not issue a command');
allowed=true;
hover(false);
for (const cancel of [
    ()=>hover(false),
    ()=>{menu.menu.isOpen=true; menu.menu.notify('open-state-changed');},
    ()=>remote.configure(false,{...summon,clockHover:false}),
    ()=>remote.configure(false,{...summon,followMode:'fixed'}),
    ()=>remote.configure(false,{...summon,hover:400}),
    ()=>remote.configure(false,summon),
    ()=>remote.visible(false),
]) {
    remote.configure(false,summon);
    hover(true);
    const late = timers.get(remote._delay).fn;
    cancel();
    assert.equal(timers.size,0);
    late();
    assert.equal(requests.length,0,'obsolete callbacks must not recall the island');
    remote.visible(true);
    menu.menu.isOpen=false;
    hover(false);
}
for (const reject of [
    ()=>{pointer=[3883,70,0];},
    ()=>{pointer[2]=clutter.ModifierType.BUTTON1_MASK;},
    ()=>{menu.menu.isOpen=true;},
    ()=>{main.overview.visible=true;},
    ()=>{label.mapped=false;},
    ()=>{main.layoutManager.primaryMonitor.x=0;},
]) {
    hover(true);
    reject();
    fireDelay();
    assert.equal(requests.length,0,'revalidate bounds and state at the end of dwell');
    hover(false);
    main.layoutManager.primaryMonitor.x=2560;
    main.overview.visible=false;
    label.mapped=true;
    menu.menu.isOpen=false;
    pointer=[3883,14,0];
}
pointer[2]=clutter.ModifierType.BUTTON1_MASK;
hover(true);
assert.equal(timers.size,0);
assert.equal(press(3883,3),false);
pointer[2]=0;
menu.menu.isOpen=true;
assert.equal(press(3883,3),false);
assert.equal(requests.length,0);
menu.menu.isOpen=false;
hover(false);
remote.configure(false,{...summon,clockHover:false});
hover(true);
assert.equal(timers.size,0);
assert.equal(press(3883,3),true,'right-click recall does not require hover');
assert.deepEqual(requests.splice(0),['toggle']);
hover(false);

label.notify('notify::allocation');
const idle = timers.get(remote._move).fn;
main.layoutManager.primaryMonitor.x=0;
assert.equal(remote.center(),null,'stale coordinates after a monitor change are not an anchor');
remote.configure(false,summon);
idle();
assert.equal(repositioned,0);
assert.equal(timers.size,0);
main.layoutManager.primaryMonitor.x=2560;
hover(true);
const late = timers.get(remote._delay).fn;
remote.destroy();
late();
assert.equal(requests.length,0);
assert.equal(events.length,0);
assert.equal(remote.center(),null);
assert.equal(timers.size,0);
assert.equal(menu.listeners.size,0);
console.log('Clock hover, magnetic feedback, calendar, unread lamp, primary recall, hotplug and cleanup passed');
