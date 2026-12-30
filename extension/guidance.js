// Small, temporary hints in stage coordinates. The pointer still reaches the
// actual clock or the top edge, and testing uses the normal hover handlers.
import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import Pango from 'gi://Pango';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {choices} from './config.js';

const marker = () => GLib.build_filenamev([GLib.get_user_state_dir(), 'island', 'welcome-seen']);

export function hintText(kind, state, settings, opened) {
    const t = settings.translate;
    const primary = state.monitor.index === state.primary?.index;
    const place = t(primary ? '主显示器' : '副显示器') + ' ' + (state.monitor.index + 1);
    const shortcut = state.shortcut === 'active' ? choices.shortcutKey[state.shortcutKey] : '';
    let title = t('欢迎使用 RippleBar');
    let body;
    if (kind === 'locate') {
        title = 'RippleBar';
        body = state.fallback ? t('所选显示器未连接，已回到主屏。') :
            t(primary ? '灵动岛在时钟下方。' : '灵动岛在此屏顶部中央。');
    } else if (opened) {
        title = t('保持展开与收起');
        body = t(opened === 'player' ? '点击图钉保持播放器展开，再次点击取消固定。' :
            opened === 'panel' ? '右键点击面板顶部收起，也可以再次按面板快捷键。' :
                '移入面板继续操作。点击图钉保持展开，右键点击面板顶部收起。');
    } else {
        if (kind === 'test')
            title = t('试试唤出灵动岛');
        if (primary)
            body = t(settings.clockHover ? '悬停在时间上试试。右键点击时钟打开工具，左键仍可查看日历。' :
                '时钟悬停已关闭。右键点击时钟打开工具，左键仍可查看日历。');
        else
            body = settings.edgeHover
                ? t('把鼠标移到亮线处，停留约 %s 毫秒。').replace('%s', String(settings.edgeDelay))
                : t('副屏手势已关闭。可在「交互 → 副屏手势」中开启。');
    }
    return {title, body, place, shortcut, primary};
}

export class Guidance {
    constructor(report) {
        this.report = report;
        this.pending = !GLib.file_test(marker(), GLib.FileTest.EXISTS);
    }

    sync(state, settings, anchor, top, height) {
        if (!state.allowed) {
            this.clear();
            this.state = null;
            return;
        }
        const changed = state.monitor.index !== this.state?.monitor.index ||
            settings !== this.settings || anchor !== this.anchor || top !== this.top || height !== this.height;
        this.state = state;
        this.settings = settings;
        this.anchor = anchor;
        this.top = top;
        this.height = height;
        if (this.kind && changed)
            this.show(this.kind, this.opened);
        if (this.pending && !this.start && !this.kind) {
            this.start = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1400, () => {
                this.start = 0;
                if (this.state)
                    this.show('guide');
                return GLib.SOURCE_REMOVE;
            });
        }
    }

    clear() {
        if (this.kind && this.kind !== 'locate' && !this.opened)
            this.report('stop');
        if (this.start)
            GLib.source_remove(this.start);
        if (this.timer)
            GLib.source_remove(this.timer);
        this.start = this.timer = 0;
        this.card?.destroy();
        this.line?.destroy();
        this.card = this.line = this.kind = null;
        this.opened = false;
    }

    activated(view) {
        if (this.kind && this.kind !== 'locate' && !this.opened &&
            ['temporary', 'panel', 'player'].includes(view))
            this.show(this.kind, view);
    }

    show(kind, opened = false) {
        if (!this.state?.allowed)
            return false;
        this.clear();
        this.kind = kind;
        this.opened = opened;
        const settings = this.settings;
        const m = this.state.monitor;
        const {title, body, place, shortcut, primary} = hintText(kind, this.state, settings, opened);
        const width = Math.min(348, m.width - 16);
        const left = Math.round(Math.max(m.x + 8, Math.min(m.x + m.width - width - 8, this.anchor - width / 2)));
        const stack = 'orientation' in St.BoxLayout.prototype ?
            {orientation: Clutter.Orientation.VERTICAL} : {vertical: true};
        const card = new St.BoxLayout({...stack, reactive: false, width,
            style: 'padding: 14px 18px; spacing: 6px; border-radius: 18px; background-color: rgba(17,22,34,0.97); ' +
                'border: 1px solid rgba(140,240,209,0.28); box-shadow: 0px 6px 20px rgba(0,0,0,0.24);'});
        const label = (text, style) => {
            const row = new St.Label({text, style, reactive: false});
            row.clutter_text.ellipsize = Pango.EllipsizeMode.NONE;
            row.clutter_text.line_wrap = true;
            row.clutter_text.line_wrap_mode = Pango.WrapMode.WORD_CHAR;
            card.add_child(row);
        };
        label(place + (kind !== 'locate' && shortcut ? '    ·    ' + shortcut : ''),
            'color: #89edd5; font-size: 12px; font-weight: bold;');
        label(title, 'color: white; font-size: 16px; font-weight: bold;');
        label(body, 'color: #d8dfed; font-size: 13px;');
        this.card = card;
        Main.uiGroup.add_child(card);
        const [, naturalHeight] = card.get_preferred_height(width);
        const offset = kind === 'locate' ? 18 : Math.min(this.height + 12, m.height * 0.48);
        card.set_position(left, Math.round(Math.max(m.y, Math.min(
            m.y + m.height - naturalHeight - 8, this.top + offset))));
        if (!opened && (kind === 'locate' || (primary ? settings.clockHover : settings.edgeHover))) {
            const span = Math.min(m.width, primary ? 112 : settings.edgeWidth);
            this.line = new St.Widget({reactive: false, width: span, height: 3,
                style: 'border-radius: 2px; background-color: #89edd5; box-shadow: 0px 1px 9px rgba(137,237,213,0.6);'});
            this.line.set_position(Math.round(this.anchor - span / 2), this.top);
            Main.uiGroup.add_child(this.line);
        }
        this.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, kind === 'locate' ? 2400 : opened ? 5500 : 12000, () => {
            this.timer = 0;
            this.clear();
            return GLib.SOURCE_REMOVE;
        });
        if (!opened && kind !== 'locate')
            this.report('watch');
        if (this.pending && kind === 'guide') {
            this.pending = false;
            try {
                const file = marker();
                GLib.mkdir_with_parents(GLib.path_get_dirname(file), 0o700);
                GLib.file_set_contents(file, '1\n');
            } catch {
                console.warn('RippleBar: unable to save the welcome state');
            }
        }
        return true;
    }
}
