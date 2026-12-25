import Adw from 'gi://Adw';
import Gdk from 'gi://Gdk';
import Gtk from 'gi://Gtk';
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';
import {choices, defaults, loadConfig, saveConfig} from './config.js';

export default class IslandPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        window.set_default_size(660, 740);
        let initial;
        try {
            initial = loadConfig();
        } catch (e) {
            const error = new Adw.PreferencesPage({title: '配置错误'});
            error.add(new Adw.PreferencesGroup({title: '无法读取 config.ini', description: e.message}));
            window.add(error);
            return;
        }
        const bindings = [];
        const page = (title, icon) => {
            const p = new Adw.PreferencesPage({title, icon_name: icon});
            window.add(p);
            return p;
        };
        const group = (p, title, description = '') => {
            const g = new Adw.PreferencesGroup({title, description});
            p.add(g);
            return g;
        };
        let resetting = false;
        const commit = (key, value) => {
            if (resetting)
                return;
            try {
                saveConfig({[key]: value});
            } catch (e) {
                window.add_toast(new Adw.Toast({title: '保存失败，请检查配置文件权限'}));
            }
        };
        const toggle = (g, key, title, subtitle = '') => {
            const row = new Adw.SwitchRow({title, subtitle, active: initial[key]});
            row.connect('notify::active', () => commit(key, row.active));
            bindings.push(() => { row.active = defaults[key]; });
            g.add(row);
        };
        const spin = (g, key, title, min, max, step, factor = 1) => {
            const row = Adw.SpinRow.new_with_range(min, max, step);
            row.title = title;
            row.value = Math.round(initial[key] * factor);
            row.connect('notify::value', () => commit(key, row.value / factor));
            bindings.push(() => { row.value = defaults[key] * factor; });
            g.add(row);
        };

        const style = page('外观', 'preferences-desktop-appearance-symbolic');
        const fusion = group(style, '时钟与灵动岛',
            'A 将封面和音波放在时间两侧，B 在时间下方显示歌名。没有系统时钟的副屏沿用 B。');
        const choose = (key, title) => {
            const keys = Object.keys(choices[key]);
            const row = new Adw.ComboRow({title, model: Gtk.StringList.new(Object.values(choices[key])),
                selected: keys.indexOf(initial[key])});
            row.connect('notify::selected', () => commit(key, keys[row.selected]));
            bindings.push(() => { row.selected = keys.indexOf(defaults[key]); });
            fusion.add(row);
        };
        choose('layout', '收起布局');
        toggle(fusion, 'clockHover', '悬停时间唤出', '有音乐时展开播放器，空闲时打开系统监控。左键仍打开日历。');
        choose('effect', '唤出动效');
        const placement = group(style, '显示位置', '连接的屏幕发生变化时自动重新定位。选定的显示器断开后回到主屏。');
        const monitors = Gdk.Display.get_default().get_monitors();
        const ids = [''];
        const labels = ['跟随系统主屏'];
        for (let i = 0; i < monitors.get_n_items(); i++) {
            const mon = monitors.get_item(i);
            const connector = mon.get_connector();
            if (!connector)
                continue;
            ids.push(connector);
            const r = mon.get_geometry();
            labels.push(connector + '   ' + r.width + ' × ' + r.height);
        }
        if (!ids.includes(initial.connector)) {
            ids.push(initial.connector);
            labels.push(initial.connector + '（未连接）');
        }
        const display = new Adw.ComboRow({title: '显示器', model: Gtk.StringList.new(labels),
            selected: ids.indexOf(initial.connector)});
        display.connect('notify::selected', () => commit('connector', ids[display.selected]));
        bindings.push(() => { display.selected = 0; });
        placement.add(display);
        toggle(placement, 'summary', '空闲时显示系统摘要', '关闭后，空闲时完全隐藏。点击摘要打开系统监控。');

        const visual = group(style, '灵动岛外观', '调整后自动保存，可打开灵动岛面板查看效果。');
        spin(visual, 'scale', '整体尺寸（%）', 85, 120, 5, 100);
        spin(visual, 'radius', '底部圆角（像素）', 8, 40, 1);
        spin(visual, 'opacity', '背景不透明度（%）', 65, 100, 5, 100);
        spin(visual, 'glow', '氛围光强度（%）', 0, 100, 5, 100);
        toggle(visual, 'animate', '弹簧动画与动态音波', '同时遵循系统的动画设置。');

        const controls = page('交互', 'input-mouse-symbolic');
        const tools = group(controls, '文件暂存与系统监控',
            '右键点击灵动岛，或按 Super + Shift + I 打开面板。暂存只记录文件位置，结束程序时清空。');
        toggle(tools, 'shortcut', '启用 Super + Shift + I', '快捷键发生冲突时可用 island --files 打开。');
        const music = group(controls, '音乐播放');
        spin(music, 'hover', '时钟和音乐悬停延迟（毫秒）', 0, 1000, 50);
        spin(music, 'leave', '移出收起延迟（毫秒）', 0, 1500, 50);
        toggle(music, 'middle', '鼠标中键播放或暂停');
        toggle(music, 'online', '加载在线专辑封面', '关闭后仅使用本地封面。');
        const modules = page('提醒', 'preferences-system-notifications-symbolic');
        const notify = group(modules, '消息通知');
        toggle(notify, 'banners', '在灵动岛中显示通知', '关闭后由 GNOME 显示系统横幅。');
        toggle(notify, 'privacy', '隐藏通知详情', '仅在灵动岛中显示应用名称与通用提醒。');
        toggle(notify, 'tray', '微信和钉钉托盘提醒', '在没有系统横幅时提示图标闪烁和未读角标。');
        const devices = group(modules, '设备提示');
        toggle(devices, 'levels', '音量和屏幕亮度');
        toggle(devices, 'devices', '耳机切换与电池状态');

        const reset = new Gtk.Button({label: '恢复默认设置', halign: Gtk.Align.CENTER});
        reset.connect('clicked', () => {
            try {
                saveConfig(defaults);
                resetting = true;
                for (const refresh of bindings)
                    refresh();
                window.add_toast(new Adw.Toast({title: '已恢复默认设置'}));
            } catch (e) {
                window.add_toast(new Adw.Toast({title: '无法保存配置'}));
            } finally {
                resetting = false;
            }
        });
        group(controls, '全部选项').add(reset);
    }
}
