// Test actual placement and routing logic with synthetic GNOME monitor, focus and blur actors.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';

const display = {get_monitor_in_fullscreen: () => false};
const layout = {primaryIndex: 1, panelBox: {height: 32}};
const main = {layoutManager: layout, sessionMode: {}};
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
    './config.js': {defaults:{},loadConfig(){},packet(){},selectMonitor(){},watchConfig(){}},
    './system.js': {SystemEvents:class{}},'./i18n.js':{translator(){}},
    'gi://Shell':{default:shell},'gi://St':{default:{Widget}}};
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
island._glass('470,271');
assert.equal(backdrop.reactive,false);
assert.deepEqual(backdrop.position,[2783,152]);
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
