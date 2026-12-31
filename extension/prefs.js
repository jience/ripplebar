import Adw from 'gi://Adw';
import Gdk from 'gi://Gdk';
import Gtk from 'gi://Gtk';
import GObject from 'gi://GObject';
import Gio from 'gi://Gio';
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';
import {choices, defaults, loadConfig, saveConfig, watchConfig, providers, modules, dashboardWidgets, sizeKeys} from './config.js';
import {dashboardKeys, dashboardLimit, saveDashboard, savedDashboards} from './config.js';
import {translator} from './i18n.js';
import {mountPreview, mountLooks} from './appearance.js';
import {mountDisplays} from './displays.js';
import {mountSearch} from './search.js';
import {mountCityChoices} from './cities.js';
import {requestSession, watchSession} from './session.js';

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
        const search = mountSearch({window, Gtk, Gdk, Adw, t: key => t(key), localize});
        const page = (title, icon) => {
            const p = new Adw.PreferencesPage({icon_name: icon});
            localize(() => { p.title = t(title); });
            search.addPage(p);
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
            return search.section(p, g);
        };
        const fold = (p, title, subtitle = '', expanded = false) => {
            const g = new Adw.PreferencesGroup();
            const row = new Adw.ExpanderRow({expanded});
            localize(() => {
                row.title = t(title);
                row.subtitle = t(subtitle);
            });
            g.add(row);
            p.add(g);
            return {...search.section(p, g, row), expander: row};
        };
        const toast = title => {
            if (window.visible)
                window.add_toast(new Adw.Toast({title: t(title)}));
        };
        let closed = false;
        const request = async action => {
            if (!await requestSession(action) && !closed)
                toast('当前无法显示，请检查扩展和桌面状态');
        };
        let preview;
        const applyRows = new Map();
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
                preview?.refresh();
            } catch (e) {
                resetting = false;
                window.add_toast(new Adw.Toast({title: t('保存失败，请检查配置文件权限')}));
            }
        };
        const toggle = (g, key, title, subtitle = '', aliases = []) => {
            const row = new Adw.SwitchRow({active: initial[key]});
            applyRows.set(key, v => { row.active = v; });
            localize(() => {
                row.title = t(title);
                row.subtitle = t(subtitle);
            });
            row.connect('notify::active', () => commit(key, row.active));
            bindings.push(() => { row.active = defaults[key]; });
            g.add(row, aliases);
            return row;
        };
        const spin = (g, key, title, min, max, step, factor = 1) => {
            const row = Adw.SpinRow.new_with_range(min, max, step);
            applyRows.set(key, v => { row.value = Math.round(v * factor); });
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
            applyRows.set(key, v => { row.text = v; });
            localize(() => { row.title = t(title); });
            if (key !== 'weatherCity') {
                row.connect('apply', () => {
                    const value = row.text.trim();
                    if (key === 'accentColor' && !/^#[a-f0-9]{6}$/i.test(value)) {
                        row.text = initial[key];
                        toast('请输入 #RRGGBB 格式的颜色');
                        return;
                    }
                    commit(key, value);
                });
            }
            bindings.push(() => { row.text = defaults[key]; });
            g.add(row);
            return row;
        };
        const choose = (g, key, title, aliases = []) => {
            const keys = Object.keys(choices[key]);
            const row = new Adw.ComboRow();
            applyRows.set(key, v => { row.selected = keys.indexOf(v); });
            localize(() => {
                const selected = row.model ? row.selected : keys.indexOf(initial[key]);
                row.title = t(title);
                row.model = Gtk.StringList.new(Object.values(choices[key]).map(t));
                row.selected = selected;
            });
            row.connect('notify::selected', () => commit(key, keys[row.selected]));
            bindings.push(() => { row.selected = keys.indexOf(defaults[key]); });
            g.add(row, [...Object.values(choices[key]), ...aliases]);
            return row;
        };
        const live = group(style, '实时预览', '示例内容，按所选屏幕的配置等比显示。');
        const fusion = fold(style, '时钟与灵动岛',
            'A 将封面和音波放在时间两侧，B 在时间下方显示歌名。没有系统时钟的副屏沿用 B。');
        choose(live, 'language', '语言 / Language');
        choose(fusion, 'layout', '收起布局');
        toggle(fusion, 'clockHover', '悬停时间唤出', '有音乐时展开播放器，空闲时打开系统监控。左键仍打开日历。');
        choose(fusion, 'effect', '唤出动效');
        const duet = toggle(fusion, 'duet', '双岛并行', '自适应主题下，单任务使用墨影，双任务用双栖并排显示。', ['双栖']);
        choose(fusion, 'idle', '空闲显示');
        const placement = fold(style, '显示位置');
        const monitors = Gdk.Display.get_default().get_monitors();
        const display = new Adw.ComboRow();
        placement.add(display, ['显示器', '启动屏幕']);
        const followMode = choose(placement, 'followMode', '跨屏跟随');
        const followDelay = spin(placement, 'followDelay', '鼠标跨屏停留时间（毫秒）', 80, 1000, 5);

        const sizes = fold(style, '界面尺寸', '选择全局默认或单独调整一块屏幕。顶栏时钟保持系统尺寸。');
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
            preview?.refresh();
        };
        const setSize = (key, percent) => {
            if (syncing || resetting)
                return;
            const value = percent / 100;
            if (target) {
                updateDisplay({[key]: value});
            } else {
                commit(key, value);
                showSizes();
            }
            preview?.show(key);
        };
        const updateDisplay = fields => {
            try {
                saveConfig({displayScales: {[target]: fields}});
                initial.displayScales = loadConfig().displayScales;
            } catch {
                window.add_toast(new Adw.Toast({title: t('保存失败，请检查配置文件权限')}));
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
        useDefaults.connect('clicked', () => updateDisplay(null));
        sizes.add(useDefaults);
        toggle(sizes, 'autoFit', '自动适配屏幕', '空间不足时临时缩小，保留桌面边距和已保存的比例。');
        const displays = mountDisplays({group: placement, monitors, settings: () => initial, t: key => t(key),
            request, Adw, Gtk, select: id => {
                if (!ids.includes(id))
                    return;
                try {
                    const changes = {connector: id, followMode: initial.followMode === 'summon' ? 'summon' : 'fixed'};
                    saveConfig(changes);
                    Object.assign(initial, changes);
                    display.selected = ids.indexOf(id);
                    followMode.selected = Object.keys(choices.followMode).indexOf(initial.followMode);
                    scope.selected = display.selected;
                    displays.refresh();
                } catch {
                    toast('保存失败，请检查配置文件权限');
                }
            }});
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
            const summon = initial.followMode === 'summon';
            placement.expander.subtitle = t(summon
                ? '边框表示启动屏幕，顶部短线表示当前位置。点击屏幕可更改启动屏幕。'
                : '边框表示所选屏幕，顶部短线表示灵动岛位置。点击屏幕可固定位置。');
            followMode.subtitle = summon
                ? t('在主屏时钟或副屏顶部中央停留，或在目标屏按快捷键唤出。鼠标经过其他屏幕时，灵动岛留在原处。')
                : '';
            followDelay.sensitive = initial.followMode === 'pointer';
            display.title = t(summon ? '启动屏幕' : '显示器');
            display.model = Gtk.StringList.new([t(summon ? '主显示器' : '跟随系统主屏'), ...labels.values()]);
            display.selected = ids.indexOf(initial.connector);
            scope.title = t('尺寸应用于');
            scope.model = Gtk.StringList.new([t('全局默认'), ...labels.values()]);
            scope.selected = ids.indexOf(target);
            preset.title = t('展开预设');
            preset.model = Gtk.StringList.new(['紧凑 · 100%', '舒适 · 125%', '宽大 · 140%', '自定义'].map(t));
            useDefaults.label = t('此屏幕恢复全局尺寸');
            showSizes();
            displays.read();
        };
        localize(refreshDisplays);
        followMode.connect('notify::selected', () => {
            if (!resetting && !syncing)
                refreshDisplays();
        });
        display.connect('notify::selected', () => {
            if (syncing || resetting || ids[display.selected] === undefined)
                return;
            commit('connector', ids[display.selected]);
            scope.selected = ids.indexOf(initial.connector);
            displays.refresh();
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
        bindings.push(() => {
            target = '';
            refreshDisplays();
        });

        preview = mountPreview(live, window, () => ({...initial, ...profile()}), key => t(key));
        localize(preview.localize);
        const visual = fold(style, '主题与外观', '自适应随任务切换布局。晨雾使用浅色半透明卡片。', true);
        const base = choose(visual, 'theme', '主题', ['墨影', '双栖']);
        const follow = toggle(visual, 'followSystem', '跟随系统明暗模式');
        const light = choose(visual, 'lightTheme', '浅色模式主题', ['墨影', '双栖']);
        const tone = choose(visual, 'liquidTone', '玻璃质感');
        const blur = spin(visual, 'liquidBlur', '玻璃模糊半径（像素）', 0, 48, 1);
        const mode = choose(visual, 'colorMode', '强调色来源');
        const color = entry(visual, 'accentColor', '自定义强调色（#RRGGBB）');
        const visibility = () => {
            base.title = t(follow.active ? '深色模式主题' : '主题');
            light.visible = follow.active;
            tone.visible = blur.visible = initial.theme === 'liquid' ||
                (follow.active && initial.lightTheme === 'liquid');
            color.visible = Object.keys(choices.colorMode)[mode.selected] === 'custom';
        };
        localize(visibility);
        follow.connect('notify::active', visibility);
        base.connect('notify::selected', visibility);
        light.connect('notify::selected', visibility);
        mode.connect('notify::selected', visibility);
        spin(visual, 'radius', '底部圆角（像素）', 8, 40, 1);
        spin(visual, 'opacity', '背景不透明度（%）', 65, 100, 5, 100);
        spin(visual, 'glow', '氛围光强度（%）', 0, 100, 5, 100);
        const movement = fold(style, '动画与特效');
        choose(movement, 'magnet', '时钟磁吸强度');
        const animate = toggle(movement, 'animate', '弹簧动画与动态音波', '同时遵循系统的动画设置。');
        const motionProfile = choose(movement, 'motionProfile', '动效手感');
        spin(movement, 'motionSpeed', '动画速度（%）', 50, 200, 10, 100);
        const fluidSplit = toggle(movement, 'fluidSplit', '双岛流体过渡',
            '控制双岛分开与合拢时的动效。关闭后仍可并排显示。');
        const lightMotion = toggle(movement, 'lightMotion', '轻量动画');
        const motionControls = () => {
            const enabled = animate.active && !lightMotion.active;
            motionProfile.sensitive = enabled;
            fluidSplit.sensitive = enabled && duet.active;
        };
        for (const control of [animate, lightMotion, duet])
            control.connect('notify::active', motionControls);
        motionControls();
        const syncRows = values => {
            resetting = true;
            try {
                // Keep an independently chosen size editor on its current screen.
                if (Object.hasOwn(values, 'connector') && target === initial.connector)
                    target = values.connector;
                Object.assign(initial, values);
                for (const [key, value] of Object.entries(values))
                    applyRows.get(key)?.(value);
                visibility();
                if (['connector', 'followMode', 'displayScales'].some(key => Object.hasOwn(values, key)))
                    refreshDisplays();
                else if (sizeKeys.some(key => Object.hasOwn(values, key)))
                    showSizes();
                else
                    preview.refresh();
            } finally {
                resetting = false;
            }
        };
        const applyPreset = values => {
            try {
                saveConfig(values);
                syncRows(values);
                toast('方案已应用');
            } catch {
                toast('无法保存配置');
            }
        };
        mountLooks(fold(style, '我的外观方案', '保存主题、布局、颜色与动效。显示器尺寸单独记忆。'),
            () => initial, applyPreset, localize, key => t(key), toast);

        const controls = page('交互', 'input-mouse-symbolic');
        const tools = fold(controls, '面板与快捷键', '右键点击时钟或灵动岛打开面板，右键点击面板顶部收起。', true);
        const shortcut = toggle(tools, 'shortcut', '启用面板快捷键');
        const music = fold(controls, '音乐播放');
        toggle(music, 'spectrum', '实时音乐频谱', '仅在播放器展开时分析系统输出。无需麦克风，不保存音频。');
        choose(music, 'spectrumStyle', '频谱样式');
        const keyCombo = choose(tools, 'shortcutKey', '面板快捷键');
        choose(tools, 'home', '默认面板');
        const guide = new Gtk.Button({halign: Gtk.Align.CENTER});
        tools.add(guide);
        let session;
        const refreshShortcut = () => {
            const key = initial.shortcutKey;
            const label = choices.shortcutKey[key];
            const confirmed = session?.shortcutKey === key && session?.shortcut !== 'disabled';
            const conflict = initial.shortcut && confirmed && session.shortcut === 'conflict';
            keyCombo.sensitive = initial.shortcut;
            shortcut.subtitle = !initial.shortcut ? t('快捷键已关闭') :
                !session ? t('请先启用 RippleBar 扩展') :
                !session.ready ? t('灵动岛正在启动') :
                !confirmed ? t('正在检查快捷键') + ' · ' + label :
                conflict ? label + ' · ' + t('无法注册，可能已被占用。请在下方改用其他组合。') :
                t('快捷键已生效') + ' · ' + label;
            if (conflict)
                shortcut.add_css_class('warning');
            else
                shortcut.remove_css_class('warning');
            guide.label = t('重播新手引导');
            guide.sensitive = !!session?.ready && !!session.allowed;
        };
        localize(refreshShortcut);
        shortcut.connect('notify::active', refreshShortcut);
        keyCombo.connect('notify::selected', refreshShortcut);
        guide.connect('clicked', () => request('guide'));
        toggle(music, 'spinCover', '旋转封面');
        toggle(music, 'lyrics', '显示本地 LRC 歌词');
        spin(music, 'hover', '时钟和音乐悬停延迟（毫秒）', 0, 1000, 50);
        spin(music, 'leave', '移出收起延迟（毫秒）', 0, 1500, 50);
        toggle(music, 'middle', '鼠标中键播放或暂停');
        toggle(music, 'online', '加载在线专辑封面', '关闭后仅使用本地封面。');
        const edge = group(controls, '副屏手势',
            '在无时钟的副屏顶部中央悬停。隐藏时打开默认面板，有摘要时展开对应面板。主屏沿用时钟设置。');
        const edgeHover = toggle(edge, 'edgeHover', '屏幕顶部唤出');
        const edgeDelay = spin(edge, 'edgeDelay', '悬停时间（毫秒）', 100, 1000, 10);
        const edgeWidth = spin(edge, 'edgeWidth', '触发宽度（逻辑像素）', 80, 400, 8);
        for (const row of [edgeDelay, edgeWidth])
            edgeHover.bind_property('active', row, 'sensitive', GObject.BindingFlags.SYNC_CREATE);
        const alerts = page('提醒', 'preferences-system-notifications-symbolic');
        const notify = fold(alerts, '消息通知', '', true);
        toggle(notify, 'banners', '在灵动岛中显示通知', '关闭后由 GNOME 显示系统横幅。');
        toggle(notify, 'privacy', '隐藏通知详情', '仅在灵动岛中显示应用名称与通用提醒。');
        toggle(notify, 'tray', '微信和钉钉托盘提醒', '在没有系统横幅时提示图标闪烁和未读角标。');
        toggle(notify, 'unreadLight', '未读呼吸灯', '微信为绿色，钉钉为蓝色。清除本地提示不会改变应用内的已读状态。');
        toggle(notify, 'history', '通知回看', '仅在内存保留，锁屏时清空');
        spin(notify, 'historyMinutes', '保留分钟数', 1, 120, 1);
        spin(notify, 'noticeSeconds', '托盘提示时长（秒）', 2, 30, 1);
        const sharePrivacy = toggle(notify, 'sharePrivacy', '共享屏幕时隐藏详情');
        entry(notify, 'blockApps', '交给系统显示的应用 ID（逗号分隔）');
        const devices = fold(alerts, '设备提示');
        toggle(devices, 'levels', '音量和屏幕亮度');
        toggle(devices, 'devices', '耳机切换与电池状态');

        const ai = page('AI', 'view-grid-symbolic');
        const overview = group(ai, 'AI 用量', '按服务开启自动获取，原来的手动值会保留。');
        choose(overview, 'aiLayout', '概览布局');
        toggle(overview, 'aiAlerts', '用量提醒', '跨过阈值时提醒，低于阈值后重新启用。');
        spin(overview, 'aiThreshold', '提醒阈值（%）', 1, 100, 1);
        toggle(overview, 'aiHideEmpty', '隐藏未配置的服务', '开启自动获取或手动填写后，服务会出现在概览中。');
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
        const refreshAll = new Gtk.Button({halign: Gtk.Align.CENTER, sensitive: true});
        const refreshHint = group(ai, '同步状态', '主动查询已接入的 Codex 和 DeepSeek。Claude 和 Gemini 在下次对话时更新。');
        localize(() => { refreshAll.label = t('刷新全部'); });
        refreshAll.connect('clicked', async () => {
            if (!refreshAll.sensitive)
                return;
            const enabled = ['ChatGPT','DeepSeek'].filter(name =>
                initial.aiRank > 0 && initial[name + 'Enabled'] && initial[name + 'Auto'] && !initial[name + 'Manual']);
            if (!enabled.length) {
                toast('暂无可主动查询的服务');
                return;
            }
            refreshAll.sensitive = false;
            refreshAll.label = t('正在查询…');
            const results = await Promise.all(enabled.map(name =>
                runUsage([name === 'ChatGPT' ? 'codex' : 'deepseek', '--auto'])));
            refreshAll.sensitive = true;
            refreshAll.label = t('刷新全部');
            toast(results.every(Boolean) ? '同步完成' : '部分来源查询失败，请检查连接');
        });
        refreshHint.add(refreshAll);
        let pendingHooks = 0;
        for (const name of providers) {
            const provider = fold(ai, name, hints[name]);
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
            if (name === 'DeepSeek') {
                spin(provider, 'DeepSeekLowCny', '低余额提醒（¥，0 关闭）', 0, 100000, 1);
                spin(provider, 'DeepSeekLowUsd', '低余额提醒（$，0 关闭）', 0, 100000, 1);
            }
            spin(provider, name + 'Threshold', '独立阈值（0 跟随全局）', 0, 100, 1);
            spin(provider, name + 'Order', '显示顺序', 1, 4, 1);
        }
        const features = page('功能', 'applications-utilities-symbolic');
        const dashboard = fold(features, '智能首页', '按数字升序排列，0 表示隐藏。没有数据的组件自动隐藏。');
        const layout = choose(dashboard, 'dashboardLayout', '首页布局');
        const featured = choose(dashboard, 'dashboardFeatured', '主卡');
        const updateFeatured = () => {
            layout.subtitle = t('拖动排序，右键放大');
            featured.sensitive = initial.dashboardLayout === 'auto';
            featured.subtitle = t('仅在重点布局中生效。主卡隐藏或没有数据时自动选择。');
        };
        localize(updateFeatured);
        layout.connect('notify::selected', updateFeatured);
        toggle(dashboard, 'dashboardSmart', '智能排序', '优先显示当前活动，关闭后按下方顺序显示。');
        for (const [key, title] of Object.entries(dashboardWidgets))
            spin(dashboard, key, title, 0, Object.keys(dashboardWidgets).length, 1);
        const reloadDashboards = mountLooks(dashboard, () => loadConfig(), applyPreset, localize, key => t(key), toast, {
            load: savedDashboards, save: saveDashboard, limit: dashboardLimit,
            title: '输入首页方案名称并按回车保存（最多 5 份）', savedTitle: '已保存的首页方案',
        });
        const timer = fold(features, '专注计时');
        spin(timer, 'workMinutes', '专注分钟数', 1, 180, 1);
        spin(timer, 'breakMinutes', '休息分钟数', 1, 60, 1);
        toggle(timer, 'focusQuiet', '专注期间启用系统免打扰');
        toggle(timer, 'focusSound', '结束提示音');
        const clipboard = fold(features, '剪贴板', '仅在内存保留，锁屏时清空');
        toggle(clipboard, 'clipboard', '记录复制的文本和 PNG 图片');
        spin(clipboard, 'clipMinutes', '保留分钟数', 1, 240, 1);
        entry(clipboard, 'clipExclude', '排除的应用 ID（逗号分隔）');
        const desktop = fold(features, '桌面集成');
        toggle(desktop, 'dragWake', '拖动文件靠近时钟时展开');
        toggle(desktop, 'screenshots', '自动暂存新截图');
        entry(desktop, 'screenshotDir', '截图目录（绝对路径）');
        toggle(desktop, 'progress', '显示下载和传输进度');
        toggle(desktop, 'bluetooth', '蓝牙设备和电量提醒');
        toggle(desktop, 'calendar', '读取本地日历');
        entry(desktop, 'calendarFile', '日历文件（.ics 绝对路径）');
        spin(desktop, 'eventMinutes', '提前提醒（分钟）', 1, 60, 1);
        const weather = fold(features, '天气', '保留最近确认的 5 个城市，仅查询当前城市。城市留空时使用 GNOME 天气。');
        const city = entry(weather, 'weatherCity', '城市（可加逗号和国家名）');
        choose(weather, 'weatherUnit', '温度单位');
        const online = toggle(weather, 'weatherEnabled', '开启在线天气',
            '向 Open-Meteo 发送城市名或城市坐标。免费接口仅供非商业使用。');
        const launcher = fold(features, '快捷启动器', '最多选择六个应用。留空使用 GNOME 收藏夹，打开启动器后可拖动排序。');
        const applications = Gio.AppInfo.get_all()
            .filter(app => app.should_show() && app.get_id()?.length <= 255 &&
                /^[a-zA-Z0-9_][a-zA-Z0-9_.+-]*\.desktop$/.test(app.get_id()))
            .sort((a,b) => a.get_display_name().localeCompare(b.get_display_name()));
        const appIds = ['', ...applications.map(app => app.get_id())];
        const appNames = applications.map(app => app.get_display_name());
        const slots = [];
        let updatingLauncher = false;
        const refreshLauncher = () => {
            updatingLauncher = true;
            const selected = initial.launcherApps.split(',').filter(Boolean);
            for (const id of selected) {
                if (!appIds.includes(id)) {
                    appIds.push(id);
                    appNames.push(id);
                }
            }
            const model = Gtk.StringList.new([t('未选择'), ...appNames]);
            slots.forEach((row,i) => {
                row.title = t('应用') + ' ' + (i+1);
                row.model = model;
                row.selected = appIds.indexOf(selected[i] ?? '');
            });
            updatingLauncher = false;
        };
        for (let i = 0; i < 6; i++) {
            const row = new Adw.ComboRow({enable_search: true});
            row.connect('notify::selected', () => {
                if (resetting || updatingLauncher || row.selected >= appIds.length)
                    return;
                initial.launcherApps = loadConfig().launcherApps;
                const ids = initial.launcherApps.split(',').filter(Boolean);
                const value = appIds[row.selected];
                const other = ids.indexOf(value);
                if (other >= 0)
                    ids[other] = ids[i];
                ids[i] = value;
                commit('launcherApps', [...new Set(ids.filter(Boolean))].slice(0,6).join(','));
                refreshLauncher();
            });
            launcher.add(row);
            slots.push(row);
        }
        const favorites = new Gtk.Button({halign: Gtk.Align.CENTER});
        favorites.connect('clicked', () => {
            initial.launcherApps = loadConfig().launcherApps;
            commit('launcherApps', '');
            refreshLauncher();
        });
        launcher.add(favorites);
        localize(() => {
            favorites.label = t('恢复 GNOME 收藏夹');
            refreshLauncher();
        });
        bindings.push(refreshLauncher);
        const order = fold(features, '导航顺序', '按数字升序排列，0 表示隐藏。超过四项时，前三项常驻，其余收进“更多”。', true);
        let weatherRank;
        for (const [key, title] of Object.entries(modules)) {
            const rank = spin(order, key + 'Rank', title, 0, Object.keys(modules).length, 1);
            if (key === 'weather')
                weatherRank = rank;
        }
        const cities = mountCityChoices({window, group: weather, city, online, rank: weatherRank, settings: () => initial,
            localize, t: key => t(key), toast, bindings, Adw, Gtk,
            save: changes => {
                saveConfig(changes);
                Object.assign(initial, changes);
            }});
        const weatherMotion = toggle(weather, 'weatherMotion', '天气背景动效');
        const weatherAir = toggle(weather, 'weatherAir', '显示空气质量（美国 AQI）',
            '另向 Open-Meteo 空气质量服务发送当前城市坐标。数据来自 CAMS ENSEMBLE 和 Open-Meteo。');
        const weatherRain = toggle(weather, 'weatherRain', '未来一小时降水提醒');
        const threshold = spin(weather, 'weatherRainThreshold', '降水概率阈值（%）', 10, 100, 5);
        const weatherControls = () => {
            const enabled = online.active && weatherRank.value > 0;
            weatherMotion.sensitive = weatherAir.sensitive = weatherRain.sensitive = enabled;
            threshold.sensitive = enabled && weatherRain.active;
        };
        online.connect('notify::active', weatherControls);
        weatherRain.connect('notify::active', weatherControls);
        weatherRank.connect('notify::value', weatherControls);
        weatherControls();
        // Update the controls without writing back a stale profile snapshot or
        // disturbing unrelated input such as an unfinished city or password.
        const liveKeys = [...dashboardKeys, 'animate', 'motionProfile', 'motionSpeed', 'fluidSplit', 'lightMotion',
            'duet', 'connector', 'followMode', 'followDelay', 'autoFit', ...sizeKeys];
        const stopUpdates = watchConfig(value => {
            if (closed)
                return;
            cities.external(value);
            const changed = liveKeys.filter(key => Object.hasOwn(value, key) && value[key] !== initial[key]);
            if (value.displayScales && JSON.stringify(value.displayScales) !== JSON.stringify(initial.displayScales))
                changed.push('displayScales');
            if (changed.length)
                syncRows(Object.fromEntries(changed.map(key => [key, value[key]])));
            reloadDashboards();
        });
        const about = page('关于', 'help-about-symbolic');
        group(about, 'RippleBar', 'GNOME 46 · Wayland · Rust + GTK 4');
        group(about, '兼容性', 'GNOME 47 和 48 为实验性支持。');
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
        search.finish();
        sharePrivacy.connect('notify::active', () => cities.session(session));
        const stopSession = watchSession(value => {
            session = value;
            displays.update(session);
            refreshShortcut();
            cities.session(value);
        });
        window.connect('close-request', () => {
            closed = true;
            stopSession();
            stopUpdates();
            monitors.disconnect(monitorWatch);
            displays.clear();
            return false;
        });
    }
}
