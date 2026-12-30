import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

function limit(text, size) {
    // Slice on Unicode characters, including when the last one is an emoji.
    return [...text.slice(0, size * 2)].slice(0, size).join('');
}

function plain(value, size = 512) {
    return limit(String(value ?? '').replace(/<[^>]+>/g, '').replace(/&lt;/g, '<')
        .replace(/&gt;/g, '>').replace(/&amp;/g, '&')
        .replace(/[\s\p{Cc}\p{Cf}]+/gu, ' ').trim(), size);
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

function desktopId(value) {
    return String(value ?? '').trim().toLowerCase().replace(/\.desktop$/, '');
}

function chatClient(key) {
    if (['com.alibabainc.dingtalk','dingtalk','dingding','钉钉'].includes(key))
        return 'dingtalk';
    if (['wechat','weixin','com.tencent.wechat','微信'].includes(key))
        return 'wechat';
    return '';
}

function sourceInfo(source, translate) {
    // A tray source title can be a conversation or window title. Only match
    // known clients against it; never send it as the application's identity.
    const app = source?.app;
    const id = desktopId(app?.get_id?.());
    const windowBacked = app?.is_window_backed?.();
    const name = windowBacked ? '' : plain(app?.get_name?.(), 80);
    const safeName = /[/\\]|^file:/i.test(name) ? '' : name;
    const client = chatClient(id || desktopId(safeName) || desktopId(source?.title));
    const trustedId = !windowBacked && /^[\p{L}\p{N}][\p{L}\p{N}._+-]{0,127}$/u.test(id) ? id : '';
    const appName = safeName || (client ? plain(translate(client === 'wechat' ? '微信' : '钉钉'), 80) :
        limit(trustedId, 80));
    const appKey = client || trustedId || limit(safeName.toLowerCase(), 128);
    return {id: id || desktopId(source?.title), appKey, appName, client};
}

export class Banners {
    constructor(tray, critical, stage, emit) {
        this._tray = tray;
        this._critical = critical;
        this._stage = stage;
        this._emit = emit;
        this._serial = 0;
        this._versions = new WeakMap();
    }

    _send(allowed, title = '', body = '', icon = '', client = '', history = null) {
        this._serial = (this._serial + 1) >>> 0;
        this._emit(new GLib.Variant('(ubsss)', [this._serial, allowed, title, body, icon]),
            {serial: this._serial, client, history});
    }

    _version(note, title, body, hidden) {
        // A monitor or settings change replays State for the same Shell note.
        // Track the revision without keeping another copy of the conversation.
        const stamp = [note.datetime?.to_unix?.(), note.datetime?.get_microsecond?.()].join(':');
        const digest = hidden ? null :
            GLib.compute_checksum_for_string(GLib.ChecksumType.SHA256, title + '\t' + body, -1);
        let version = this._versions.get(note);
        if (!version || version.stamp !== stamp || (version.digest && digest && version.digest !== digest)) {
            version = {stamp};
            this._versions.set(note, version);
        }
        version.digest = digest;
        return version;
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
        const t = this.settings?.translate ?? (s => s);
        const {id, appKey, appName, client} = sourceInfo(note?.source, t);
        if (!note || note === this._revealed || !tray._bannerBin || !tray._banner ||
            note.urgency === this._critical || note.source?.policy?.forceExpanded ||
            ((note.actions?.length || note.resident) && !client) ||
            (note.actions?.length && typeof tray._expandActiveNotification !== 'function') ||
            this.settings?.blockApps?.split(',').some(value => {
                const key = desktopId(value);
                return key && (key === id || key === appKey || (client && chatClient(key) === client));
            })) {
            this._send(false);
            return;
        }
        this._note = note;
        // A single replacement can update several properties synchronously.
        const changed = () => {
            if (!this._pending)
                this._pending = GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
                    this._pending = 0;
                    this.sync(true);
                    return GLib.SOURCE_REMOVE;
                });
        };
        this._updates = ['notify::datetime', 'notify::title', 'notify::body']
            .map(signal => note.connect(signal, changed));
        for (const signal of ['action-added', 'notify::urgency', 'notify::resident'])
            this._updates.push(note.connect(signal, () => this.sync(true)));
        this._destroy = note.connect('destroy', () => {
            if (this._note === note) {
                this.restore();
                this._send(false);
            }
        });
        const hidden = this.settings?.privacy || this.sharing;
        const title = (!hidden && plain(note.title)) || appName || plain(t('通知'));
        const body = hidden ? plain(t('收到一条新通知')) : plain(note.body);
        let history = null;
        if (!this.sharing && (client || this.settings?.history)) {
            const version = this._version(note, title, body, hidden);
            if (this.settings?.history && !version.recorded) {
                history = {app: appKey + '\t' + appName, text: title + '\t' + body};
                version.recorded = true;
            }
            this._client = client;
        }
        this._send(true, title, body, hidden ? '' : iconName(note), this._client, history);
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
            const version = this._versions.get(this._note);
            if (this._client && !this.sharing && version && !version.announced) {
                version.announced = true;
                this.onChat?.(this._client, serial);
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
                tray._expandActiveNotification?.();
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
        if (this._pending)
            GLib.source_remove(this._pending);
        this._pending = 0;
        if (this._bin)
            this._bin.translation_y = this._oldY;
        this._bin = null;
        if (this._note) {
            for (const id of this._updates)
                this._note.disconnect(id);
            this._note.disconnect(this._destroy);
        }
        this._client = '';
        this._note = null;
    }
}
