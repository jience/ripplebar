import Adw from 'gi://Adw';
import Gtk from 'gi://Gtk';
import Gdk from 'gi://Gdk';
import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import {accent, dashboardWidgets, effectiveTheme, savedLooks, saveLook} from './config.js';
import {resolveLanguage} from './i18n.js';

// Generate the same Cairo pixels as the running app without starting a second GTK window.
export function mountPreview(group, window, settings, translate) {
    const picture = new Gtk.Picture({name: 'island-preview', can_shrink: true, content_fit: Gtk.ContentFit.CONTAIN});
    const frame = new Gtk.AspectFrame({obey_child: false, ratio: 832 / 448, height_request: 164});
    frame.set_child(picture);
    frame.add_css_class('card');
    group.add(frame);
    const scene = new Adw.ComboRow();
    group.add(scene);
    const scheme = new Gio.Settings({schema_id: 'org.gnome.desktop.interface'});
    const local = Gio.File.new_for_uri(import.meta.url).get_parent().get_child('island');
    const exe = local.query_exists(null) ? local.get_path() : '/usr/bin/island';
    const scenes = ['player', 'duet', 'focus', 'notice', 'compact', 'spectrum', 'launcher', 'weather',
        'dashboard', 'weather-hourly', 'weather-details', 'inbox', 'inbox-later', 'inbox-edit',
        'music-lyrics', 'music-sources'];
    let timer = 0, child = null, closed = false, last = '';
    function refresh() {
        if (closed || scene.selected >= scenes.length)
            return;
        const s = settings();
        const theme = effectiveTheme(s, scheme.get_string('color-scheme'));
        let name = scenes[scene.selected];
        if (name === 'duet' && !s.duet)
            name = 'player';
        const scale = name === 'notice' ? s.noticeScale : name === 'compact' ? s.compactScale : s.scale;
        if (name === 'compact' && s.layout === 'inline')
            name = 'inline';
        const args = [exe, '--appearance-preview', name, theme, scale, s.radius, s.opacity, s.glow,
            accent(s), resolveLanguage(s.language), s.liquidTone, s.spectrumStyle,
            s.spectrum ? 'on' : 'off'].map(String);
        if (name.startsWith('weather') || name === 'dashboard')
            args.push(s.weatherUnit);
        if (name === 'dashboard')
            args.push(s.dashboardSmart ? 'on' : 'off', ...Object.keys(dashboardWidgets).map(k => String(s[k])));
        const key = JSON.stringify(args);
        if (last === key)
            return;
        last = key;
        if (timer)
            GLib.source_remove(timer);
        timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 120, () => {
            timer = 0;
            child?.force_exit();
            try {
                child = Gio.Subprocess.new(args, Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
                child.communicate_async(null, null, (proc, result) => {
                    try {
                        const [, bytes] = proc.communicate_finish(result);
                        if (!closed && child === proc && key === last) {
                            if (!proc.get_successful())
                                throw new Error('Preview failed');
                            picture.set_paintable(Gdk.Texture.new_from_bytes(bytes));
                            scene.subtitle = '';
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
        scene.model = Gtk.StringList.new(['音乐播放','双岛并行','专注计时','消息通知','收起','示例频谱','快捷启动器',
            '天气','智能首页','逐小时预报','天气详情','消息中心','稍后列表','调整提醒',
            '动态歌词','音乐来源'].map(translate));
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
        if (index !== undefined && !(key === 'scale' && [0,1,2].includes(scene.selected)))
            scene.selected = index;
        refresh();
    }};
}

export function mountLooks(group, current, apply, localize, translate, toast) {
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
        names = [...savedLooks().keys()];
        list.model = Gtk.StringList.new(names);
        list.selected = Math.max(0, names.indexOf(select));
        buttons.visible = list.visible = !!names.length;
    }
    localize(() => {
        name.title = translate('输入新方案名称并按回车保存');
        list.title = translate('已保存的方案');
        use.label = translate('应用方案');
        remove.label = translate('删除方案');
        reload();
    });
    name.connect('apply', () => {
        const key = name.text.trim();
        if (!key || key.length > 48 || savedLooks().has(key)) {
            toast('请使用不重复的名称，最多 48 个字符');
            return;
        }
        try {
            saveLook(key, current());
            reload(key);
            name.text = '';
            toast('方案已保存');
        } catch {
            toast('无法保存配置');
        }
    });
    use.connect('clicked', () => {
        const values = savedLooks().get(names[list.selected]);
        if (values)
            apply(values);
        else
            reload();
    });
    remove.connect('clicked', () => {
        try {
            const key = names[list.selected];
            if (key)
                saveLook(key, null);
            reload();
        } catch {
            toast('无法保存配置');
        }
    });
}
