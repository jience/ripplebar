// Preserve DateMenuButton, its native label, calendar and keyboard handling.
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const colors = {ripple: '#65d9ff', aurora: '#74f8d0', sparks: '#ffad58', jelly: '#dd89ff'};
const magnets = {soft: 0.6, normal: 1, strong: 1.4};
const lights = {wechat: '#42e589', dingtalk: '#53b8ff'};
const buttons = Clutter.ModifierType.BUTTON1_MASK | Clutter.ModifierType.BUTTON2_MASK |
    Clutter.ModifierType.BUTTON3_MASK | Clutter.ModifierType.BUTTON4_MASK | Clutter.ModifierType.BUTTON5_MASK;

export class Clock {
    constructor(send, reposition, sync, summonPrimary = null) {
        this._send = send;
        this._summonPrimary = summonPrimary;
        this._signals = [];
        this._visible = true;
        this._kind = '';
        this._menu = Main.panel.statusArea.dateMenu;
        this._label = this._menu?._clockDisplay;
        const box = this._label?.get_parent();
        if (!box || !this._menu.menu)
            return;

        const makeSlot = () => new St.Bin({width: 26, height: 18, visible: false,
            reactive: true, y_align: Clutter.ActorAlign.CENTER});
        this._left = makeSlot();
        this._right = makeSlot();
        box.insert_child_at_index(this._left, 0);
        box.add_child(this._right);
        this._listen(this._menu, 'notify::hover', () => this._hover());
        this._listen(this._menu, 'captured-event', (_, event) => this._buttons(event));
        this._listen(this._menu.menu, 'open-state-changed', () => {
            this.cancel();
            sync();
        });
        const queue = () => {
            if (!this._enabled || this._move)
                return;
            const move = GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
                if (this._move !== move || !this.enabled)
                    return GLib.SOURCE_REMOVE;
                this._move = 0;
                reposition();
                if (this._progress)
                    this.progress(this._fraction);
                this._syncUnread();
                return GLib.SOURCE_REMOVE;
            });
            this._move = move;
        };
        this._listen(this._label, 'notify::mapped', () => {
            if (!this._label.mapped) {
                this.cancel();
                this.progress('');
                this._removeLight();
            }
            queue();
        });
        this._listen(this._label, 'notify::allocation', queue);
        this._listen(this._menu.container, 'notify::allocation', queue);
        this._listen(Main.panel._centerBox, 'notify::allocation', queue);
    }

    _listen(obj, name, fn) {
        this._signals.push([obj, obj.connect(name, fn)]);
    }

    get enabled() {
        return !!this._enabled;
    }

    get calendarOpen() {
        return this.enabled && this._menu.menu.isOpen;
    }

    center() {
        return this.enabled ? this._labelCenter() : null;
    }

    _labelCenter() {
        if (!this._label?.mapped || this._destroyed)
            return null;
        const [x, y] = this._label.get_transformed_position();
        const [width] = this._label.get_transformed_size();
        const center = x + width / 2;
        const primary = Main.layoutManager.primaryMonitor;
        // During hotplug the previous allocation may outlive the old monitor.
        return primary && width > 0 && center >= primary.x && center < primary.x + primary.width &&
            y >= primary.y && y < primary.y + primary.height ? center : null;
    }

    configure(enabled, settings) {
        if (this._destroyed)
            return;
        enabled = enabled && !!this._left;
        const old = this._settings;
        const rebuild = this._enabled !== enabled || !old || old.layout !== settings.layout;
        if (rebuild || !enabled || old.clockHover !== settings.clockHover || old.followMode !== settings.followMode)
            this.cancel();
        if (!enabled)
            this._cancelMove();
        this._enabled = enabled;
        this._settings = settings;
        this._inline = this.enabled && settings.layout === 'inline';
        if (this._left && rebuild)
            this.update('', '');
        else if (this._left && ['theme','animate','lightMotion','accentColor','colorMode'].some(key => old[key] !== settings[key]))
            this.update(this._kind, this._value);
        if (!this.magnetic)
            this._stopMagnet();
        this._syncUnread();
    }

    get magnetic() {
        const s = this._settings;
        return this.enabled && this._visible && s.clockHover && Object.hasOwn(magnets, s.magnet) &&
            s.animate && !s.lightMotion && St.Settings.get().enable_animations;
    }

    visible(value) {
        this._visible = !!value;
        if (!this._visible)
            this._cancelDelay();
        if (!this.magnetic)
            this._stopMagnet();
        this._syncUnread();
    }

    // Only the visual halo moves. Neither the calendar hit area nor the clock
    // label can drift toward a pointer or cause the island to chase itself.
    approach(x, y) {
        if (!this.magnetic)
            return;
        const center = this.center();
        if (center === null || this.calendarOpen || Main.overview.visible) {
            this._stopMagnet();
            return;
        }
        const [, top] = this._menu.get_transformed_position();
        const [, height] = this._menu.get_transformed_size();
        const [width] = this._label.get_transformed_size();
        const strength = magnets[this._settings.magnet];
        const dx = x - center;
        const dy = y - top;
        const distance = Math.hypot(Math.max(0, Math.abs(dx) - width / 2), Math.max(0, dy - height) * 1.4);
        const pull = dy < 0 ? 0 : Math.max(0, 1 - distance / (110 * strength));
        // A small activation strip in the panel adds hysteresis without
        // opening for pointer movement over application title bars below.
        const near = dy >= 0 && dy < height && (!this._light || x < this._light.x) &&
            Math.abs(dx) <= width / 2 + 32 * strength + (this._near ? 8 : 0);
        if (!!this._near !== near) {
            this._near = near;
            this._hover();
        }
        if (pull === 0) {
            if (this._attracted) {
                this._attracted = false;
                const actor = this._halo;
                actor.ease({translation_x: 0, scale_x: 1, scale_y: 1, opacity: 0,
                    duration: 240, mode: Clutter.AnimationMode.EASE_OUT_BACK,
                    onComplete: () => {
                        if (this._halo === actor && !this._attracted)
                            this._stopMagnet();
                    }});
            }
            return;
        }
        if (!this._halo) {
            this._halo = new St.Widget({reactive: false, opacity: 0,
                style: 'border-radius: 20px; background-color: rgba(113, 228, 243, 0.13); border: 1px solid rgba(155, 237, 255, 0.42);'});
            this._halo.set_pivot_point(0.5, 0.5);
            Main.uiGroup.add_child(this._halo);
        }
        this._attracted = true;
        const span = width + (this._inline ? 56 : 20);
        this._halo.set_position(Math.round(center - span / 2), top + 3);
        this._halo.set_size(span, Math.max(1, height - 6));
        const shift = Math.max(-1, Math.min(1, dx / span * 2)) * pull * strength;
        this._halo.ease({translation_x: 17 * shift, scale_x: 1 + Math.abs(shift) * 0.11,
            scale_y: 1 + 0.12 * pull * strength, opacity: Math.round(215 * pull),
            duration: 105, mode: Clutter.AnimationMode.EASE_OUT_QUAD});
    }

    _stopMagnet() {
        this._attracted = false;
        this._halo?.destroy();
        this._halo = null;
        if (this._near) {
            this._near = false;
            if (!this._menu.hover)
                this._release();
        }
    }

    unread(client) {
        this._unread = Object.hasOwn(lights, client) ? client : '';
        this._syncUnread();
    }

    _syncUnread() {
        const client = this.enabled && this._visible && this._settings.unreadLight !== false &&
            !this.calendarOpen && this._label.mapped
            ? this._unread : '';
        if (this._lightClient !== client) {
            this._removeLight();
            if (!client)
                return;
            this._lightClient = client;
            const color = lights[client];
            const caption = this._settings.translate?.('最近提醒') ?? '最近提醒';
            this._light = new St.Button({reactive: true, width: 19, height: 19,
                accessible_name: caption, style: 'padding: 0; background-color: transparent;'});
            const lamp = new St.Widget({reactive: false, width: 7, height: 7,
                x_align: Clutter.ActorAlign.CENTER, y_align: Clutter.ActorAlign.CENTER,
                style: 'border-radius: 4px; background-color: ' + color + '; box-shadow: 0px 0px 7px 2px ' + color + ';'});
            this._light.set_child(lamp);
            this._light.connect('clicked', () => this._send('ClockAction', new GLib.Variant('(s)', ['inbox'])));
            Main.uiGroup.add_child(this._light);
        }
        if (!client)
            return;
        // Sit just beyond the menu rather than reserving space in the centered clock.
        const [x, y] = this._menu.get_transformed_position();
        const [width, height] = this._menu.get_transformed_size();
        this._light.set_position(Math.round(x + width + 2), Math.round(y + (height - 19) / 2));
        const animate = this._settings.animate && !this._settings.lightMotion && St.Settings.get().enable_animations;
        if (!animate) {
            if (this._breath)
                GLib.source_remove(this._breath);
            this._breath = 0;
            this._light.remove_all_transitions();
            this._light.opacity = 220;
        } else if (!this._breath) {
            let dim = false;
            const pulse = () => {
                dim = !dim;
                this._light.ease({opacity: dim ? 90 : 255, duration: 1450, mode: Clutter.AnimationMode.EASE_IN_OUT_SINE});
                return GLib.SOURCE_CONTINUE;
            };
            pulse();
            this._breath = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1500, pulse);
        }
    }

    _removeLight() {
        if (this._breath)
            GLib.source_remove(this._breath);
        this._breath = 0;
        this._light?.destroy();
        this._light = null;
        this._lightClient = '';
    }

    _canSummon() {
        return !this.enabled && this._visible && this._settings?.followMode === 'summon' &&
            !!this._summonPrimary && !this._summoning && !this._menu.menu.isOpen && !Main.overview.visible;
    }

    _summon(intent, x, y) {
        if (!this._canSummon())
            return false;
        const center = this._labelCenter();
        const [width] = this._label.get_transformed_size();
        const [, top] = this._menu.get_transformed_position();
        const [, height] = this._menu.get_transformed_size();
        if (center === null || x < center - width / 2 || x >= center + width / 2 || y < top || y >= top + height)
            return false;
        // Moving to the primary reconfigures this Clock synchronously. A
        // pointer refresh during that call must not start another hover.
        this._summoning = true;
        try {
            return this._summonPrimary(intent) === true && this.enabled;
        } finally {
            this._summoning = false;
        }
    }

    _hover() {
        if (!this._menu.hover && !this._near) {
            this._release();
            return;
        }
        if (this._summoning || !this._visible || !this._settings?.clockHover || this.calendarOpen || this._delay || this._over)
            return;
        if (!this.enabled && (!this._canSummon() || (global.get_pointer()[2] & buttons)))
            return;
        const delay = GLib.timeout_add(GLib.PRIORITY_DEFAULT, Math.max(1, this._settings.hover), () => {
            if (this._delay !== delay)
                return GLib.SOURCE_REMOVE;
            this._delay = 0;
            const [x, y, state] = global.get_pointer();
            if (!this.enabled && (!this._menu.hover || (state & buttons) || !this._summon('hover', x, y)))
                return GLib.SOURCE_REMOVE;
            const center = this.center();
            if (this._near && !this._menu.hover) {
                // Reject a crossing since the last shared pointer sample.
                const [, top] = this._menu.get_transformed_position();
                const [, height] = this._menu.get_transformed_size();
                const [width] = this._label.get_transformed_size();
                this._near = y >= top && y < top + height && (!this._light || x < this._light.x) &&
                    Math.abs(x - center) <= width / 2 + 32 * magnets[this._settings.magnet] + 8;
            }
            if (center !== null && this._visible && (this._menu.hover || this._near) && !this.calendarOpen && !Main.overview.visible) {
                this._over = true;
                this._send('ClockHover', new GLib.Variant('(bd)', [true, x - center]));
                this._flash(x);
            }
            return GLib.SOURCE_REMOVE;
        });
        this._delay = delay;
    }

    _buttons(event) {
        if (event.type() !== Clutter.EventType.BUTTON_PRESS || this._menu.menu.isOpen)
            return Clutter.EVENT_PROPAGATE;
        const button = event.get_button();
        const [x, y] = event.get_coords();
        if (!this.enabled) {
            this._cancelDelay();
            // Shell opens the recalled panel itself. Sending "tools" here
            // would toggle it closed again if it was already visible.
            if (button === 3 && !(global.get_pointer()[2] & buttons & ~Clutter.ModifierType.BUTTON3_MASK) &&
                this._summon('toggle', x, y))
                return Clutter.EVENT_STOP;
            return Clutter.EVENT_PROPAGATE;
        }
        const overSlot = slot => {
            const [left] = slot.get_transformed_position();
            const [width] = slot.get_transformed_size();
            return slot.visible && x >= left && x < left + width;
        };
        const wing = this._inline && (overSlot(this._left) || overSlot(this._right));
        const command = name => {
            this._send('ClockAction', new GLib.Variant('(s)', [name]));
            return Clutter.EVENT_STOP;
        };
        if (button === 3)
            return command('tools');
        if (button === 2 && this._settings.middle)
            return command('toggle');
        if (button !== 1 || !wing)
            return Clutter.EVENT_PROPAGATE;
        const mediaAction = overSlot(this._left) ? 'raise' : 'toggle';
        const action = {wechat: 'open', dingtalk: 'open', files: 'files', summary: 'monitor', focus: 'focus',
            music: mediaAction, paused: mediaAction, weather: 'weather', dashboard: 'dashboard'}[this._kind || this._heldKind];
        return action ? command(action) : Clutter.EVENT_PROPAGATE;
    }

    // This overlay is clipped to the top panel and never takes pointer input.
    // The matching animation below the panel runs on GTK's frame clock.
    _flash(x) {
        this._endFlash();
        const color = colors[this._settings.effect];
        if (!color || this._settings.lightMotion || !this._settings.animate || !St.Settings.get().enable_animations)
            return;
        const [mx, my] = this._menu.get_transformed_position();
        const [width, height] = this._menu.get_transformed_size();
        if (width < 2 || height < 2)
            return;
        const clip = new St.Widget({reactive: false, x: mx, y: my, width, height,
            clip_to_allocation: true, layout_manager: new Clutter.FixedLayout()});
        Main.uiGroup.add_child(clip);
        this._overlay = clip;
        for (let i = 0; i < 3; i++) {
            const ring = new St.Widget({reactive: false, x: x - mx - 26, y: height / 2 - 26,
                width: 52, height: 52, opacity: 160, scale_x: 0.08, scale_y: 0.08,
                style: 'border-radius: 26px; border: 1px solid ' + color + ';'});
            ring.set_pivot_point(0.5, 0.5);
            clip.add_child(ring);
            ring.ease({scale_x: 5, scale_y: 3, opacity: 0, delay: i * 75, duration: 420,
                mode: Clutter.AnimationMode.EASE_OUT_QUAD,
                onComplete: () => {
                    if (i === 2 && this._overlay === clip)
                        this._endFlash();
                }});
        }
    }

    _endFlash() {
        const actor = this._overlay;
        this._overlay = null;
        actor?.destroy();
    }

    _cancelMove() {
        if (this._move)
            GLib.source_remove(this._move);
        this._move = 0;
    }

    _cancelDelay() {
        if (this._delay)
            GLib.source_remove(this._delay);
        this._delay = 0;
    }

    _release() {
        this._cancelDelay();
        if (this._over)
            this._send('ClockHover', new GLib.Variant('(bd)', [false, 0]));
        this._over = false;
        this._heldKind = '';
    }

    cancel() {
        this._stopMagnet();
        this._release();
        this._endFlash();
    }

    _accent(fallback) {
        const s = this._settings;
        if (s.colorMode === 'art' && this._artAccent)
            return this._artAccent;
        return s.colorMode === 'custom' && /^#[0-9a-f]{6}$/i.test(s.accentColor)
            ? s.accentColor : fallback;
    }

    setArtAccent(value) {
        this._artAccent = /^#[0-9a-f]{6}$/i.test(value) ? value : null;
    }

    _wave(playing) {
        const wave = new St.BoxLayout({style: 'spacing: 2px;'});
        const tint = this._accent(this._settings.theme === 'adaptive' ? '#70efcf' :
            this._settings.theme === 'vinyl' ? '#ff803d' : '#ffb36e');
        const bars = Array.from({length: 5}, () => {
            const bar = new St.Widget({width: 2, height: 14, y_align: Clutter.ActorAlign.CENTER,
                style: 'background-color: ' + tint + '; border-radius: 1px;'});
            bar.set_pivot_point(0.5, 0.5);
            wave.add_child(bar);
            return bar;
        });
        const dynamic = playing && this._settings.animate && !this._settings.lightMotion &&
            St.Settings.get().enable_animations;
        const draw = () => {
            const t = GLib.get_monotonic_time() / 160000;
            for (const [i, bar] of bars.entries())
                bar.scale_y = playing ? 0.6 + 0.35 * Math.sin(t + i * 2.35) : 0.28;
            return GLib.SOURCE_CONTINUE;
        };
        draw();
        if (dynamic)
            this._waveTick = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 75, draw);
        return wave;
    }

    // This is a sibling of the clock, not a child in its layout. It cannot
    // change the calendar's natural width or intercept clicks.
    progress(value) {
        const fraction = Number(value);
        if (value === '' || !this._inline || !['music', 'paused'].includes(this._kind) ||
            !['adaptive', 'vinyl'].includes(this._settings.theme) ||
            !this._label.mapped || !Number.isFinite(fraction)) {
            this._progress?.destroy();
            this._progress = null;
            this._fill = null;
            return;
        }
        this._fraction = Math.max(0, Math.min(fraction, 1));
        const [x] = this._label.get_transformed_position();
        const [width] = this._label.get_transformed_size();
        const [, y] = this._menu.get_transformed_position();
        const [, height] = this._menu.get_transformed_size();
        if (!this._progress) {
            const color = this._accent(this._settings.theme === 'vinyl' ? '#ff803d' : '#70efcf');
            this._progress = new St.Widget({reactive: false, height: 2, clip_to_allocation: true,
                style: 'background-color: rgba(255,255,255,0.10);', layout_manager: new Clutter.FixedLayout()});
            this._fill = new St.Widget({reactive: false, height: 2, style: 'background-color: ' + color + ';'});
            this._progress.add_child(this._fill);
            Main.uiGroup.add_child(this._progress);
        }
        this._progress.set_position(Math.round(x), Math.round(y + height - 2));
        this._progress.width = width;
        this._fill.width = Math.round(width * this._fraction);
    }

    update(kind, value) {
        this._value = value;
        if (!this._left)
            return;
        this.progress('');
        if (this._waveTick)
            GLib.source_remove(this._waveTick);
        this._waveTick = 0;
        if (this._over && this._kind && !kind)
            this._heldKind = this._kind;
        this._kind = this._inline ? kind : '';
        // Equal side widths make the native clock stationary, including when
        // the unread indicator appears or the seconds change.
        for (const slot of [this._left, this._right]) {
            slot.get_child()?.destroy();
            slot.width = kind === 'dashboard' ? 80 : kind === 'summary' ? 72 : ['focus', 'weather'].includes(kind) ? 54 : 26;
            slot.visible = this._inline;
        }
        if (!this._kind)
            return;
        const text = (label, color) => new St.Label({text: label,
            style: 'font-size: 11px; font-weight: bold; color: ' + color + ';'});
        const icon = name => new St.Icon({icon_name: name, icon_size: 16});
        let left, right;
        if (kind === 'music' || kind === 'paused') {
            if (value && value.length < 16000) {
                const bytes = new GLib.Bytes(GLib.base64_decode(value));
                left = new St.Icon({gicon: new Gio.BytesIcon({bytes}), icon_size: 17});
            } else {
                left = icon('audio-x-generic-symbolic');
            }
            right = this._wave(kind === 'music');
        } else if (kind === 'focus') {
            left = icon('alarm-symbolic');
            right = text(value, '#ffac71');
        } else if (kind === 'weather' && value.includes('|')) {
            const [sky, temperature] = value.split('|');
            left = icon('weather-' + sky + '-symbolic');
            right = text(temperature, temperature.startsWith('~') ? '#ffac71' : '#80dbff');
        } else if (kind === 'dashboard') {
            const [first, second] = value.split('|');
            left = text(first, '#8dece0');
            right = second ? text(second, '#b9c8ff') : icon('view-grid-symbolic');
        } else if (kind === 'summary') {
            const [cpu, ram] = value.split('|');
            left = text('CPU ' + cpu, '#80dbff');
            right = text((this._settings.translate?.('内存') ?? '内存') + ' ' + ram, '#c3a2ff');
        } else if (kind === 'files') {
            left = icon('folder-symbolic');
            right = text(value, '#87e1ff');
        } else if (kind === 'wechat' || kind === 'dingtalk') {
            left = kind === 'wechat' ? icon('wechat') : new St.Icon({
                gicon: new Gio.FileIcon({file: Gio.File.new_for_path('/opt/apps/com.alibabainc.dingtalk/files/logo.ico')}),
                icon_size: 16});
            right = new St.Widget({width: 7, height: 7,
                style: 'border-radius: 4px; background-color: ' + (kind === 'wechat' ? '#42e589' : '#53b8ff') + ';'});
        }
        if (left && right) {
            this._left.set_child(left);
            this._right.set_child(right);
        }
    }

    destroy() {
        if (this._destroyed)
            return;
        this._destroyed = true;
        this._enabled = false;
        this._inline = false;
        this._summonPrimary = null;
        this._removeLight();
        this.cancel();
        this.progress('');
        this._cancelMove();
        if (this._waveTick)
            GLib.source_remove(this._waveTick);
        for (const [obj, id] of this._signals)
            obj.disconnect(id);
        this._left?.destroy();
        this._right?.destroy();
    }
}
