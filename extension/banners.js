import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

function plain(value) {
    return String(value ?? '').replace(/<[^>]+>/g, '').replace(/&lt;/g, '<')
        .replace(/&gt;/g, '>').replace(/&amp;/g, '&').replace(/\s+/g, ' ').trim().slice(0, 512);
}

function iconName(note) {
    // Some chat clients attach an in-memory avatar. Fall back to the
    // desktop icon instead of passing unsupported pixel data over D-Bus.
    for (const icon of [note.gicon, note.source?.icon]) {
        if (icon instanceof Gio.ThemedIcon)
            return icon.get_names()[0] ?? '';
        if (icon instanceof Gio.FileIcon)
            return icon.get_file().get_uri();
    }
    return '';
}

function chatClient(source) {
    const id = source?.app?.get_id?.()?.toLowerCase().replace(/\.desktop$/, '');
    const key = id || source?.title?.trim().toLowerCase();
    if (['com.alibabainc.dingtalk','dingtalk','dingding','钉钉'].includes(key))
        return 'dingtalk';
    if (['wechat','weixin','com.tencent.wechat','微信'].includes(key))
        return 'wechat';
    return '';
}

export class Banners {
    constructor(tray, critical, stage, emit) {
        this._tray = tray;
        this._critical = critical;
        this._stage = stage;
        this._emit = emit;
        this._serial = 0;
        this._announced = new WeakMap();
    }

    _send(allowed, title = '', body = '', icon = '') {
        this._serial = (this._serial + 1) >>> 0;
        this._emit(new GLib.Variant('(ubsss)', [this._serial, allowed, title, body, icon]));
    }

    sync(allowed) {
        this.restore();
        const tray = this._tray;
        if (!tray.visible || this._revealed !== tray._notification)
            this._revealed = null;
        if (!allowed || (tray.visible && this.settings?.banners === false)) {
            this._send(false);
            return;
        }
        if (!tray.visible) {
            this._send(true);
            return;
        }

        // GNOME retains ownership of the queue, sound, expiry and history.
        // Leave urgent banners and explicit expanded-banners preferences alone.
        const note = tray._notification;
        if (!note || note === this._revealed || !tray._bannerBin || !tray._banner ||
            note.urgency === this._critical || note.source?.policy?.forceExpanded ||
            ((note.actions?.length || note.resident) && !chatClient(note.source)) ||
            (note.actions?.length && typeof tray._expandActiveNotification !== 'function')) {
            this._send(false);
            return;
        }
        this._note = note;
        this._updates = note.connect('notify::datetime', () => this.sync(true));
        this._action = note.connect('action-added', () => this.sync(true));
        this._destroy = note.connect('destroy', () => {
            if (this._note === note) {
                this.restore();
                this._send(false);
            }
        });
        const source = note.source?.app?.get_id?.() ?? note.source?.title ?? '';
        const appId = source.toLowerCase().replace(/\.desktop$/, '');
        if (appId && this.settings?.blockApps?.split(',').some(id =>
            id.trim().toLowerCase().replace(/\.desktop$/, '') === appId)) {
            this.restore();
            this._send(false);
            return;
        }
        if (this.settings?.privacy || this.sharing) {
            const t = this.settings.translate ?? (s => s);
            this._send(true, plain(note.source?.app?.get_name?.()) || t('通知'),
                t('收到一条新通知'), iconName({source: note.source}));
        } else {
            this._send(true, plain(note.title) || plain(note.source?.title) || (this.settings?.translate?.('通知') ?? '通知'),
                plain(note.body), iconName(note));
        }
        this._timeout = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 450, () => {
            this._timeout = 0;
            this.restore();
            this._send(false);
            return GLib.SOURCE_REMOVE;
        });
    }

    hover(active) {
        if (this._note && this._bin && this._tray._notification === this._note) {
            this._held = active;
            this._tray._updateNotificationTimeout?.(active ? 0 : 2000);
        }
    }

    reply(member, serial) {
        const tray = this._tray;
        if (serial !== this._serial || !this._note || this._note !== tray._notification || !tray.visible)
            return;
        if (member === 'Painted' && this._timeout) {
            GLib.source_remove(this._timeout);
            this._timeout = 0;
            this._bin = tray._bannerBin;
            this._oldY = this._bin.translation_y;
            // Move the native hit area along with the visual. Do not touch
            // Shell's opacity/y animations, as their completion expires the banner.
            this._bin.translation_y = -this._stage.height * 2;
            const client = chatClient(this._note.source);
            const stamp = this._note.datetime?.to_unix?.() ?? 0;
            if (client && !this.sharing && this._announced.get(this._note) !== stamp) {
                this._announced.set(this._note, stamp);
                this.onChat?.(client,serial);
            }
        } else if (member === 'Snooze' && this._bin) {
            // Dismiss only this banner. Never activate the notification or any of its actions.
            this.hover(false);
            if (typeof tray._expireNotification === 'function')
                tray._expireNotification();
            else
                tray._updateNotificationTimeout?.(1);
        } else if (member === 'Open' && this._bin) {
            const note = this._note;
            if (note.actions?.length) {
                // The user can explicitly choose Reply/Mark read. Never guess.
                this._revealed = note;
                this.restore();
                this._send(false);
                tray._expandActiveNotification();
            } else {
                note.activate();
            }
        }
    }

    restore() {
        if (this._held)
            this.hover(false);
        this._held = false;
        if (this._timeout)
            GLib.source_remove(this._timeout);
        this._timeout = 0;
        if (this._bin)
            this._bin.translation_y = this._oldY;
        this._bin = null;
        if (this._note) {
            this._note.disconnect(this._updates);
            this._note.disconnect(this._action);
            this._note.disconnect(this._destroy);
        }
        this._note = null;
    }
}
