import Adw from 'gi://Adw';
import Gtk from 'gi://Gtk';
import Gdk from 'gi://Gdk';
import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import {accent, dashboardWidgets, effectiveTheme, savedLooks, saveLook} from './config.js';
import {resolveLanguage} from './i18n.js';

// The third field is the matching single-island scene. Keep the older indices
// stable for language changes and the size controls below.
const scenes = [
    ['player', '音乐播放'], ['duet', '双岛并行', 'player'], ['focus', '专注计时'], ['notice', '消息通知'],
    ['compact', '收起'], ['spectrum', '示例频谱'], ['launcher', '快捷启动器'], ['weather', '天气'],
    ['dashboard', '智能首页'], ['weather-hourly', '逐小时预报'], ['weather-details', '天气详情'],
    ['inbox', '消息中心'], ['inbox-later', '稍后列表'], ['inbox-edit', '调整提醒'],
    ['music-lyrics', '动态歌词'], ['music-sources', '音乐来源'], ['files', '文件暂存'],
    ['duet-files', '双岛暂存', 'files'], ['duet-dashboard', '双岛首页', 'dashboard'],
    ['compact-duet', '双任务收起', 'compact'], ['files-filter', '文件分类'], ['files-drop', '拖入预览'],
];

export function previewOptions(index, s, scheme) {
    const theme = effectiveTheme(s, scheme);
    const [scene, , single] = scenes[index];
    const fallback = !!single && (theme !== 'adaptive' || !s.duet);
    let name = fallback ? single : scene;
    const compact = name === 'compact' || name === 'compact-duet';
    const scale = name === 'notice' ? s.noticeScale : compact ? s.compactScale : s.scale;
    if (name === 'compact' && s.layout === 'inline')
        name = 'inline';
    const args = [name, theme, scale, s.radius, s.opacity, s.glow, accent(s), resolveLanguage(s.language),
        s.liquidTone, s.spectrumStyle, s.spectrum ? 'on' : 'off'].map(String);
    const dashboard = name === 'dashboard' || name === 'duet-dashboard';
    if (name.startsWith('weather') || dashboard)
        args.push(s.weatherUnit);
    if (dashboard)
        args.push(s.dashboardSmart ? 'on' : 'off', ...Object.keys(dashboardWidgets).map(k => String(s[k])),
            s.dashboardLayout, s.dashboardFeatured);
    return {args, fallback};
}

// Generate the same Cairo pixels as the running app without starting a second GTK window.
export function mountPreview(group, window, settings, translate) {
    const picture = new Gtk.Picture({name: 'island-preview', can_shrink: true, content_fit: Gtk.ContentFit.CONTAIN});
    const frame = new Gtk.AspectFrame({obey_child: false, ratio: 832 / 448, height_request: 164});
    frame.set_child(picture);
    frame.add_css_class('card');
    group.add(frame);
    const scene = new Adw.ComboRow();
    group.add(scene, scenes.map(([, title]) => title));
    const scheme = new Gio.Settings({schema_id: 'org.gnome.desktop.interface'});
    const local = Gio.File.new_for_uri(import.meta.url).get_parent().get_child('island');
    const exe = local.query_exists(null) ? local.get_path() : '/usr/bin/island';
    let timer = 0, child = null, closed = false, last = '';
    function refresh() {
        if (closed || scene.selected >= scenes.length)
            return;
        const {args, fallback} = previewOptions(scene.selected, settings(), scheme.get_string('color-scheme'));
        const key = JSON.stringify([args, fallback]);
        if (last === key)
            return;
        last = key;
        if (timer)
            GLib.source_remove(timer);
        timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 120, () => {
            timer = 0;
            child?.force_exit();
            try {
                child = Gio.Subprocess.new([exe, '--appearance-preview', ...args],
                    Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
                child.communicate_async(null, null, (proc, result) => {
                    try {
                        const [, bytes] = proc.communicate_finish(result);
                        if (!closed && child === proc && key === last) {
                            if (!proc.get_successful())
                                throw new Error('Preview failed');
                            picture.set_paintable(Gdk.Texture.new_from_bytes(bytes));
                            scene.subtitle = fallback ? translate('选择自适应主题并开启双岛并行，即可预览双栖。') : '';
                        }
                    } catch {
                        if (!closed && child === proc)
                            scene.subtitle = translate('预览不可用，请更新主程序');
                    } finally {
                        if (child === proc)
                            child = null;
                    }
                });
            } catch {
                scene.subtitle = translate('预览不可用，请更新主程序');
            }
            return GLib.SOURCE_REMOVE;
        });
    }
    function localize() {
        const index = scene.model ? scene.selected : 0;
        scene.title = translate('预览场景');
        scene.model = Gtk.StringList.new(scenes.map(([, title]) => translate(title)));
        scene.selected = index;
        refresh();
    }
    localize();
    scene.connect('notify::selected', refresh);
    const change = scheme.connect('changed::color-scheme', refresh);
    window.connect('close-request', () => {
        closed = true;
        if (timer)
            GLib.source_remove(timer);
        child?.force_exit();
        scheme.disconnect(change);
        return false;
    });
    return {refresh, localize, show(key) {
        const index = {compactScale: 4, noticeScale: 3, scale: 0}[key];
        if (index !== undefined && !(key === 'scale' && [0,1,2,16,17,18].includes(scene.selected)) &&
            !(key === 'compactScale' && scene.selected === 19))
            scene.selected = index;
        refresh();
    }};
}

export function mountLooks(group, current, apply, localize, translate, toast, {
    load = savedLooks, save = saveLook, limit = Infinity, title = '输入新方案名称并按回车保存',
    savedTitle = '已保存的方案',
} = {}) {
    const name = new Adw.EntryRow({show_apply_button: true});
    const list = new Adw.ComboRow();
    const buttons = new Gtk.Box({halign: Gtk.Align.CENTER, spacing: 10});
    const use = new Gtk.Button();
    const remove = new Gtk.Button();
    use.add_css_class('suggested-action');
    buttons.append(use);
    buttons.append(remove);
    group.add(name);
    group.add(list);
    group.add(buttons);
    group.index(use, [], buttons);
    group.index(remove, [], buttons);
    let names = [];
    function reload(select = names[list.selected]) {
        const next = [...load().keys()];
        if (list.model && names.length === next.length && names.every((n, i) => n === next[i]))
            return;
        names = next;
        list.model = Gtk.StringList.new(names);
        list.selected = Math.max(0, names.indexOf(select));
        buttons.visible = list.visible = !!names.length;
    }
    localize(() => {
        name.title = translate(title);
        list.title = translate(savedTitle);
        use.label = translate('应用方案');
        remove.label = translate('删除方案');
        reload();
    });
    name.connect('apply', () => {
        const key = name.text.trim();
        try {
            const presets = load();
            if (!key || key.length > 48 || presets.has(key)) {
                toast('请使用不重复的名称，最多 48 个字符');
                return;
            }
            if (presets.size >= limit) {
                toast('最多保存 5 份首页方案，请先删除一份');
                return;
            }
            save(key, current());
            reload(key);
            name.text = '';
            toast('方案已保存');
        } catch {
            toast('无法保存配置');
        }
    });
    use.connect('clicked', () => {
        try {
            const values = load().get(names[list.selected]);
            if (values)
                apply(values);
            else
                reload();
        } catch {
            toast('无法读取 config.ini');
        }
    });
    remove.connect('clicked', () => {
        try {
            const key = names[list.selected];
            if (key)
                save(key, null);
            reload();
        } catch {
            toast('无法保存配置');
        }
    });
    return reload;
}
