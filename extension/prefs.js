import Adw from 'gi://Adw';
import Gdk from 'gi://Gdk';
import Gtk from 'gi://Gtk';
import GObject from 'gi://GObject';
import Gio from 'gi://Gio';
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';
import {choices, defaults, loadConfig, saveConfig, providers, modules, sizeKeys} from './config.js';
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
        const display = new Adw.ComboRow();
        placement.add(display);

        const sizes = group(style, '界面尺寸', '选择全局默认或单独调整一块屏幕。顶栏时钟保持系统尺寸。');
        const scope = new Adw.ComboRow();
        const preset = new Adw.ComboRow();
        const presets = [100, 125, 140];
        sizes.add(scope);
        sizes.add(preset);
        let ids = [];
        let target = initial.connector;
        let syncing = false;
        const values = {};
        const useDefaults = new Gtk.Button({halign: Gtk.Align.CENTER});
        const profile = () => target && Object.hasOwn(initial.displayScales, target)
            ? initial.displayScales[target] : {};
        const showSizes = () => {
            syncing = true;
            const current = profile();
            for (const key of sizeKeys)
                values[key].value = Math.round(100 * (current[key] ?? initial[key]));
            const index = presets.indexOf(values.scale.value);
            preset.selected = index < 0 ? presets.length : index;
            useDefaults.visible = Object.keys(current).length > 0;
            syncing = false;
        };
        const setSize = (key, percent) => {
            if (syncing || resetting)
                return;
            const value = percent / 100;
            if (target) {
                const updated = {...profile(), [key]: value};
                commit('displayScales', {...initial.displayScales, [target]: updated});
            } else {
                commit(key, value);
            }
            showSizes();
        };
        for (const [key, title] of [['scale', '展开尺寸（%）'], ['compactScale', '收起尺寸（%）'],
            ['noticeScale', '通知与提示尺寸（%）']]) {
            const row = Adw.SpinRow.new_with_range(85, 160, 5);
            values[key] = row;
            localize(() => { row.title = t(title); });
            row.connect('notify::value', () => setSize(key, row.value));
            sizes.add(row);
        }
        useDefaults.connect('clicked', () => {
            const remaining = {...initial.displayScales};
            delete remaining[target];
            commit('displayScales', remaining);
            showSizes();
        });
        sizes.add(useDefaults);
        toggle(sizes, 'autoFit', '自动适配屏幕', '空间不足时临时缩小，保留桌面边距和已保存的比例。');
        const refreshDisplays = () => {
            syncing = true;
            const labels = new Map();
            for (let i = 0; i < monitors.get_n_items(); i++) {
                const mon = monitors.get_item(i);
                const id = mon.get_connector();
                if (id) {
                    const r = mon.get_geometry();
                    labels.set(id, id + '   ' + r.width + ' × ' + r.height);
                }
            }
            for (const id of [initial.connector, target, ...Object.keys(initial.displayScales)]) {
                if (id && !labels.has(id))
                    labels.set(id, id + t('（未连接）'));
            }
            ids = ['', ...labels.keys()];
            display.title = t('显示器');
            display.model = Gtk.StringList.new([t('跟随系统主屏'), ...labels.values()]);
            display.selected = ids.indexOf(initial.connector);
            scope.title = t('尺寸应用于');
            scope.model = Gtk.StringList.new([t('全局默认'), ...labels.values()]);
            scope.selected = ids.indexOf(target);
            preset.title = t('展开预设');
            preset.model = Gtk.StringList.new(['紧凑 · 100%', '舒适 · 125%', '宽大 · 140%', '自定义'].map(t));
            useDefaults.label = t('此屏幕恢复全局尺寸');
            showSizes();
        };
        localize(refreshDisplays);
        display.connect('notify::selected', () => {
            if (syncing || resetting || ids[display.selected] === undefined)
                return;
            commit('connector', ids[display.selected]);
            scope.selected = ids.indexOf(initial.connector);
        });
        scope.connect('notify::selected', () => {
            if (!syncing && !resetting && ids[scope.selected] !== undefined) {
                target = ids[scope.selected];
                showSizes();
            }
        });
        preset.connect('notify::selected', () => {
            if (syncing || resetting)
                return;
            if (preset.selected < presets.length)
                setSize('scale', presets[preset.selected]);
            else
                values.scale.grab_focus();
        });
        const monitorWatch = monitors.connect('items-changed', refreshDisplays);
        window.connect('close-request', () => {
            monitors.disconnect(monitorWatch);
            return false;
        });
        bindings.push(() => {
            target = '';
            refreshDisplays();
        });

        const visual = group(style, '灵动岛外观', '调整后自动保存，可打开灵动岛面板查看效果。');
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
        const overview = group(ai, 'AI 用量', '按服务开启自动获取，原来的手动值会保留。');
        choose(overview, 'aiLayout', '概览布局');
        toggle(overview, 'aiAlerts', '用量提醒', '跨过阈值时提醒，低于阈值后重新启用。');
        spin(overview, 'aiThreshold', '提醒阈值（%）', 1, 100, 1);
        toggle(overview, 'aiHideEmpty', '隐藏未配置的服务');
        toggle(overview, 'aiRemaining', '概览显示剩余比例');
        const hints = {
            ChatGPT: '每 5 分钟查询已登录的 Codex CLI，仅显示 Codex 额度。',
            Claude: '接入 Claude Code 状态行，保留原输出。无额度时显示上下文占用。',
            Gemini: '添加 Gemini CLI AfterAgent 钩子，统计本机每日对话轮次。',
            DeepSeek: '每 5 分钟查询 API 余额。密钥保存在系统密钥环，或使用 DEEPSEEK_API_KEY。',
        };
        const local = Gio.File.new_for_uri(import.meta.url).get_parent().get_child('island-usage');
        const runUsage = async (args, secret = null) => {
            try {
                const flags = Gio.SubprocessFlags.STDOUT_SILENCE | Gio.SubprocessFlags.STDERR_SILENCE;
                if (secret !== null) {
                    const child = Gio.Subprocess.new(['/usr/bin/secret-tool', 'store',
                        '--label=RippleBar DeepSeek', 'application', 'ripplebar', 'provider', 'deepseek'],
                    flags | Gio.SubprocessFlags.STDIN_PIPE);
                    await new Promise((resolve, reject) => {
                        child.communicate_utf8_async(secret, null, (proc, res) => {
                            try { resolve(proc.communicate_utf8_finish(res)); } catch (e) { reject(e); }
                        });
                    });
                    return child.get_successful();
                }
                const path = local.query_exists(null) ? local.get_path() : '/usr/bin/island-usage';
                const child = Gio.Subprocess.new([path, ...args], flags);
                return await new Promise((resolve, reject) => {
                    child.wait_check_async(null, (proc, res) => {
                        try { resolve(proc.wait_check_finish(res)); } catch (e) { reject(e); }
                    });
                });
            } catch (e) {
                return false;
            }
        };
        const toast = title => {
            if (window.visible)
                window.add_toast(new Adw.Toast({title: t(title)}));
        };
        let pendingHooks = 0;
        for (const name of providers) {
            const provider = group(ai, name, hints[name]);
            toggle(provider, name + 'Enabled', '在概览中显示');
            const key = name + 'Auto';
            const automatic = new Adw.SwitchRow({active: initial[key]});
            const hook = name === 'Claude' || name === 'Gemini';
            localize(() => {
                automatic.title = t('自动获取');
                if (hook)
                    automatic.subtitle = t('开启时更新 CLI 的 settings.json，关闭时移除接入。');
            });
            provider.add(automatic);
            const manual = toggle(provider, name + 'Manual', '手动填写', '关闭后读取本地记录，手动值不会自动重置。');
            const percent = spin(provider, name + 'Percent', '已用比例（%）', 0, 100, 1);
            manual.bind_property('active', percent, 'sensitive', GObject.BindingFlags.SYNC_CREATE);
            manual.sensitive = !automatic.active;
            bindings.push(() => {
                automatic.active = false;
                manual.sensitive = true;
            });
            automatic.connect('notify::active', async () => {
                const enabled = automatic.active;
                if (resetting || enabled === initial[key])
                    return;
                automatic.sensitive = false;
                manual.sensitive = false;
                pendingHooks++;
                const action = enabled ? 'connect' : 'disconnect';
                const ready = !hook || await runUsage([action, name.toLowerCase()]);
                try {
                    if (!ready) {
                        toast('无法更新 CLI 配置，请检查 settings.json');
                        if (enabled)
                            return;
                    }
                    const changes = {[key]: enabled, [name + 'Manual']: false};
                    saveConfig(changes);
                    Object.assign(initial, changes);
                    manual.active = false;
                    if (hook && enabled)
                        toast('已接入，重启 CLI 后在下次对话时更新');
                } catch (e) {
                    if (hook && ready)
                        await runUsage([enabled ? 'disconnect' : 'connect', name.toLowerCase()]);
                    toast('保存失败，请检查配置文件权限');
                } finally {
                    pendingHooks--;
                    automatic.active = initial[key];
                    automatic.sensitive = true;
                    manual.sensitive = !automatic.active;
                }
            });
            if (name === 'Gemini')
                spin(provider, 'GeminiTarget', '每日目标（轮）', 1, 10000, 1);
            if (name === 'DeepSeek') {
                const password = new Adw.PasswordEntryRow({show_apply_button: true});
                localize(() => { password.title = t('保存或更新 API 密钥'); });
                password.connect('apply', async () => {
                    const value = password.text.trim();
                    password.text = '';
                    if (value) {
                        const ok = await runUsage([], value);
                        toast(ok ? '已存入系统密钥环' : '保存失败，请检查密钥环和 libsecret-tools');
                    }
                });
                provider.add(password);
            }
            if (!hook) {
                const codex = name === 'ChatGPT';
                const refresh = new Gtk.Button({halign: Gtk.Align.CENTER});
                let busy = false;
                const update = () => {
                    refresh.label = t(busy ? '正在查询…' : codex ? '刷新 Codex 额度' : '刷新 API 余额');
                    refresh.sensitive = !busy && !manual.active && (codex || automatic.active);
                };
                localize(update);
                manual.connect('notify::active', update);
                automatic.connect('notify::active', update);
                refresh.connect('clicked', async () => {
                    if (!refresh.sensitive)
                        return;
                    busy = true;
                    update();
                    const args = [codex ? 'codex' : 'deepseek'];
                    if (automatic.active)
                        args.push('--auto');
                    const success = await runUsage(args);
                    busy = false;
                    update();
                    if (codex)
                        toast(success ? '已更新 Codex 额度' : '查询失败，请检查 Codex CLI、登录状态和网络');
                    else
                        toast(success ? '已更新 API 余额' : '查询失败，请检查 API 密钥和网络');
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
            if (pendingHooks)
                return;
            try {
                saveConfig(defaults);
                for (const name of ['Claude', 'Gemini']) {
                    if (initial[name + 'Auto'])
                        runUsage(['disconnect', name.toLowerCase()]).then(ok => {
                            if (!ok)
                                toast('无法更新 CLI 配置，请检查 settings.json');
                        });
                }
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
