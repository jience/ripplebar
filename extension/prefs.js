import Adw from 'gi://Adw';
import Gdk from 'gi://Gdk';
import Gtk from 'gi://Gtk';
import GObject from 'gi://GObject';
import Gio from 'gi://Gio';
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';
import {choices, defaults, loadConfig, saveConfig, providers, modules} from './config.js';
import {translator} from './i18n.js';

export default class IslandPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        window.set_default_size(660, 740);
        let t = translator('system');
        let initial;
        try {
            initial = loadConfig();
        } catch (e) {
            const error = new Adw.PreferencesPage({title: t('配置错误')});
            error.add(new Adw.PreferencesGroup({title: t('无法读取 config.ini'), description: e.message}));
            window.add(error);
            return;
        }
        const bindings = [];
        const labelsToRefresh = [];
        t = translator(initial.language);
        const localize = fn => {
            labelsToRefresh.push(fn);
            fn();
        };
        const translateWindow = language => {
            t = translator(language);
            for (const refresh of labelsToRefresh)
                refresh();
        };
        const page = (title, icon) => {
            const p = new Adw.PreferencesPage({icon_name: icon});
            localize(() => { p.title = t(title); });
            window.add(p);
            return p;
        };
        const group = (p, title, description = '') => {
            const g = new Adw.PreferencesGroup();
            localize(() => {
                g.title = t(title);
                g.description = t(description);
            });
            p.add(g);
            return g;
        };
        let resetting = false;
        const commit = (key, value) => {
            if (resetting || value === undefined || value === initial[key])
                return;
            try {
                saveConfig({[key]: value});
                initial[key] = value;
                if (key === 'language') {
                    resetting = true;
                    translateWindow(value);
                    resetting = false;
                }
            } catch (e) {
                resetting = false;
                window.add_toast(new Adw.Toast({title: t('保存失败，请检查配置文件权限')}));
            }
        };
        const toggle = (g, key, title, subtitle = '') => {
            const row = new Adw.SwitchRow({active: initial[key]});
            localize(() => {
                row.title = t(title);
                row.subtitle = t(subtitle);
            });
            row.connect('notify::active', () => commit(key, row.active));
            bindings.push(() => { row.active = defaults[key]; });
            g.add(row);
            return row;
        };
        const spin = (g, key, title, min, max, step, factor = 1) => {
            const row = Adw.SpinRow.new_with_range(min, max, step);
            localize(() => { row.title = t(title); });
            row.value = Math.round(initial[key] * factor);
            row.connect('notify::value', () => commit(key, row.value / factor));
            bindings.push(() => { row.value = defaults[key] * factor; });
            g.add(row);
            return row;
        };

        const style = page('外观', 'preferences-desktop-appearance-symbolic');
        const entry = (g, key, title) => {
            const row = new Adw.EntryRow({text: initial[key], show_apply_button: true});
            localize(() => { row.title = t(title); });
            row.connect('apply', () => commit(key, row.text.trim()));
            bindings.push(() => { row.text = defaults[key]; });
            g.add(row);
        };
        const choose = (g, key, title) => {
            const keys = Object.keys(choices[key]);
            const row = new Adw.ComboRow();
            localize(() => {
                const selected = row.model ? row.selected : keys.indexOf(initial[key]);
                row.title = t(title);
                row.model = Gtk.StringList.new(Object.values(choices[key]).map(t));
                row.selected = selected;
            });
            row.connect('notify::selected', () => commit(key, keys[row.selected]));
            bindings.push(() => { row.selected = keys.indexOf(defaults[key]); });
            g.add(row);
        };
        choose(group(style, '界面语言'), 'language', '语言 / Language');
        const fusion = group(style, '时钟与灵动岛',
            'A 将封面和音波放在时间两侧，B 在时间下方显示歌名。没有系统时钟的副屏沿用 B。');
        choose(fusion, 'layout', '收起布局');
        toggle(fusion, 'clockHover', '悬停时间唤出', '有音乐时展开播放器，空闲时打开系统监控。左键仍打开日历。');
        choose(fusion, 'effect', '唤出动效');
        choose(fusion, 'theme', '主题');
        toggle(fusion, 'duet', '双岛并行', '自适应主题下并排显示音乐与专注，通知单独显示。');
        choose(fusion, 'idle', '空闲显示');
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
        const display = new Adw.ComboRow();
        localize(() => {
            const selected = display.model ? display.selected : ids.indexOf(initial.connector);
            display.title = t('显示器');
            display.model = Gtk.StringList.new(labels.map(label =>
                t(label).replace('（未连接）', t('（未连接）'))));
            display.selected = selected;
        });
        display.connect('notify::selected', () => commit('connector', ids[display.selected]));
        bindings.push(() => { display.selected = 0; });
        placement.add(display);

        const visual = group(style, '灵动岛外观', '调整后自动保存，可打开灵动岛面板查看效果。');
        spin(visual, 'scale', '整体尺寸（%）', 85, 120, 5, 100);
        spin(visual, 'radius', '底部圆角（像素）', 8, 40, 1);
        spin(visual, 'opacity', '背景不透明度（%）', 65, 100, 5, 100);
        spin(visual, 'glow', '氛围光强度（%）', 0, 100, 5, 100);
        toggle(visual, 'animate', '弹簧动画与动态音波', '同时遵循系统的动画设置。');
        spin(visual, 'motionSpeed', '动画速度（%）', 50, 200, 10, 100);
        toggle(visual, 'lightMotion', '轻量动画');

        const controls = page('交互', 'input-mouse-symbolic');
        const tools = group(controls, '文件暂存与系统监控',
            '右键点击灵动岛，或按 Super + Shift + I 打开面板。暂存只记录文件位置，结束程序时清空。');
        toggle(tools, 'shortcut', '启用面板快捷键', '快捷键发生冲突时可用 island --files 打开。');
        const music = group(controls, '音乐播放');
        choose(tools, 'shortcutKey', '面板快捷键');
        choose(tools, 'home', '默认面板');
        toggle(music, 'spinCover', '旋转封面');
        toggle(music, 'lyrics', '显示本地 LRC 歌词');
        spin(music, 'hover', '时钟和音乐悬停延迟（毫秒）', 0, 1000, 50);
        spin(music, 'leave', '移出收起延迟（毫秒）', 0, 1500, 50);
        toggle(music, 'middle', '鼠标中键播放或暂停');
        toggle(music, 'online', '加载在线专辑封面', '关闭后仅使用本地封面。');
        const modules = page('提醒', 'preferences-system-notifications-symbolic');
        const notify = group(modules, '消息通知');
        toggle(notify, 'banners', '在灵动岛中显示通知', '关闭后由 GNOME 显示系统横幅。');
        toggle(notify, 'privacy', '隐藏通知详情', '仅在灵动岛中显示应用名称与通用提醒。');
        toggle(notify, 'tray', '微信和钉钉托盘提醒', '在没有系统横幅时提示图标闪烁和未读角标。');
        toggle(notify, 'history', '通知回看', '仅在内存保留，锁屏时清空');
        spin(notify, 'historyMinutes', '保留分钟数', 1, 120, 1);
        spin(notify, 'noticeSeconds', '托盘提示时长（秒）', 2, 30, 1);
        toggle(notify, 'sharePrivacy', '共享屏幕时隐藏详情');
        entry(notify, 'blockApps', '交给系统显示的应用 ID（逗号分隔）');
        const devices = group(modules, '设备提示');
        toggle(devices, 'levels', '音量和屏幕亮度');
        toggle(devices, 'devices', '耳机切换与电池状态');

        const ai = page('AI', 'view-grid-symbolic');
        const overview = group(ai, 'AI 用量', '从本地用量记录读取。没有记录时可手动填写，不需要在此保存密钥。');
        choose(overview, 'aiLayout', '概览布局');
        toggle(overview, 'aiAlerts', '用量提醒', '跨过阈值时提醒，低于阈值后重新启用。');
        spin(overview, 'aiThreshold', '提醒阈值（%）', 1, 100, 1);
        toggle(overview, 'aiHideEmpty', '隐藏未配置的服务');
        toggle(overview, 'aiRemaining', '概览显示剩余比例');
        const hints = {
            ChatGPT: '从已登录的 Codex CLI 联网查询额度，仅统计 Codex 用量。',
            Claude: 'Claude Code · statusLine → island-usage claude',
            Gemini: 'Gemini CLI · AfterAgent → island-usage gemini --limit 50',
            DeepSeek: 'API JSON → island-usage tokens deepseek --limit 100000',
        };
        for (const name of providers) {
            const provider = group(ai, name, hints[name]);
            toggle(provider, name + 'Enabled', '在概览中显示');
            const manual = toggle(provider, name + 'Manual', '手动填写', '关闭后读取本地记录，手动值不会自动重置。');
            const percent = spin(provider, name + 'Percent', '已用比例（%）', 0, 100, 1);
            manual.bind_property('active', percent, 'sensitive', GObject.BindingFlags.SYNC_CREATE);
            if (name === 'ChatGPT') {
                const refresh = new Gtk.Button({halign: Gtk.Align.CENTER});
                let busy = false;
                const update = () => {
                    refresh.label = t(busy ? '正在查询…' : '刷新 Codex 额度');
                    refresh.sensitive = !busy && !manual.active;
                };
                localize(update);
                manual.connect('notify::active', update);
                refresh.connect('clicked', async () => {
                    if (busy || manual.active)
                        return;
                    busy = true;
                    update();
                    let success = false;
                    try {
                        const local = Gio.File.new_for_uri(import.meta.url).get_parent().get_child('island-usage');
                        const path = local.query_exists(null) ? local.get_path() : '/usr/bin/island-usage';
                        const child = Gio.Subprocess.new([path, 'codex'],
                            Gio.SubprocessFlags.STDOUT_SILENCE | Gio.SubprocessFlags.STDERR_SILENCE);
                        success = await new Promise((resolve, reject) => {
                            child.wait_check_async(null, (proc, result) => {
                                try {
                                    resolve(proc.wait_check_finish(result));
                                } catch (error) {
                                    reject(error);
                                }
                            });
                        });
                    } catch (e) {
                        // CLI output may contain account data. Only show a generic status.
                    } finally {
                        busy = false;
                        update();
                    }
                    if (window.visible)
                        window.add_toast(new Adw.Toast({title: t(success ? '已更新 Codex 额度' : '查询失败，请检查 Codex CLI、登录状态和网络')}));
                });
                provider.add(refresh);
            }
            spin(provider, name + 'Threshold', '独立阈值（0 跟随全局）', 0, 100, 1);
            spin(provider, name + 'Order', '显示顺序', 1, 4, 1);
        }
        const features = page('功能', 'applications-utilities-symbolic');
        const timer = group(features, '专注计时');
        spin(timer, 'workMinutes', '专注分钟数', 1, 180, 1);
        spin(timer, 'breakMinutes', '休息分钟数', 1, 60, 1);
        toggle(timer, 'focusQuiet', '专注期间启用系统免打扰');
        toggle(timer, 'focusSound', '结束提示音');
        const clipboard = group(features, '剪贴板', '仅在内存保留，锁屏时清空');
        toggle(clipboard, 'clipboard', '记录复制的文本和 PNG 图片');
        spin(clipboard, 'clipMinutes', '保留分钟数', 1, 240, 1);
        entry(clipboard, 'clipExclude', '排除的应用 ID（逗号分隔）');
        const desktop = group(features, '桌面集成');
        toggle(desktop, 'dragWake', '拖动文件靠近时钟时展开');
        toggle(desktop, 'screenshots', '自动暂存新截图');
        entry(desktop, 'screenshotDir', '截图目录（绝对路径）');
        toggle(desktop, 'progress', '显示下载和传输进度');
        toggle(desktop, 'bluetooth', '蓝牙设备和电量提醒');
        toggle(desktop, 'calendar', '读取本地日历');
        entry(desktop, 'calendarFile', '日历文件（.ics 绝对路径）');
        spin(desktop, 'eventMinutes', '提前提醒（分钟）', 1, 60, 1);
        const order = group(features, '导航顺序', '按数字升序排列，0 表示隐藏。超过四项时，前三项常驻，其余收进“更多”。');
        for (const [key, title] of Object.entries(modules))
            spin(order, key + 'Rank', title, 0, 10, 1);
        const about = page('关于', 'help-about-symbolic');
        group(about, 'RippleBar', 'Ubuntu 24.04 · GNOME 46 · Wayland · Rust + GTK 4');
        const reset = new Gtk.Button({halign: Gtk.Align.CENTER});
        localize(() => { reset.label = t('恢复默认设置'); });
        reset.connect('clicked', () => {
            try {
                saveConfig(defaults);
                initial = {...defaults};
                resetting = true;
                for (const refresh of bindings)
                    refresh();
                translateWindow(defaults.language);
                window.add_toast(new Adw.Toast({title: t('已恢复默认设置')}));
            } catch (e) {
                window.add_toast(new Adw.Toast({title: t('无法保存配置')}));
            } finally {
                resetting = false;
            }
        });
        group(controls, '全部选项').add(reset);
    }
}
