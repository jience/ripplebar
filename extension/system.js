// GNOME 46 integration. Use the Shell's existing mixer and never change
// system settings. The user still gets the original OSD if Island is busy.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

export function levelEvent(icon, level) {
    const name = icon?.get_names?.()[0] ?? '';
    const muted = name.includes('muted');
    if (!muted && !Number.isFinite(level))
        return null;
    let kind;
    if (name.startsWith('audio-volume-') || name.startsWith('audio-headphones'))
        kind = muted ? 'muted' : 'volume';
    else if (name.startsWith('display-brightness'))
        kind = 'brightness';
    else
        return null;
    const percent = muted ? 0 : Math.round(Math.max(0, Math.min(level, 2)) * 100);
    return [kind, kind === 'brightness' ? Math.min(100, percent) : percent, ''];
}

export function batteryState(present, type, state, percent) {
    // UPower DisplayDevice, DeviceKind.BATTERY only. Desktop UPS, mice,
    // phones and screen brightness should not trigger charging hints.
    if (!present || type !== 2 || !Number.isFinite(percent))
        return null;
    const kind = ({1: 'charging', 2: 'battery', 4: 'charged'})[state];
    return kind ? [kind, Math.max(0, Math.min(100, Math.round(percent))), ''] : null;
}

function headphones(stream) {
    const form = stream.get_form_factor();
    if (form === 'headphone' || form === 'headset')
        return true;
    const port = stream.get_ports().length ? stream.get_port()?.port : '';
    return /headphone|headset/i.test(port ?? '');
}

export class SystemEvents {
    constructor(available, send) {
        this._available = available;
        this._send = send;
        this._serial = 0;
        this._timeout = 0;
    }

    _emit([kind, percent, label]) {
        this._serial = (this._serial + 1) >>> 0;
        this._send('Indicator', new GLib.Variant('(usis)', [this._serial, kind, percent, label]));
    }

    showLevel(icon, level, native) {
        const event = levelEvent(icon, level);
        if (!event || !this._available()) {
            this.cancel(false);
            return native();
        }
        this._native = native;
        // Holding a key refreshes the value, without extending a stalled
        // renderer's first deadline indefinitely.
        if (!this._timeout) {
            this._timeout = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 250, () => {
                this._timeout = 0;
                this.cancel(true);
                return GLib.SOURCE_REMOVE;
            });
        }
        this._emit(event);
    }

    reply(name, serial) {
        if (serial !== this._serial || !this._timeout)
            return;
        if (name === 'IndicatorPainted')
            this.cancel(false);
        else if (name === 'IndicatorDeclined')
            this.cancel(true);
    }

    cancel(fallback) {
        if (this._timeout)
            GLib.source_remove(this._timeout);
        this._timeout = 0;
        const native = this._native;
        this._native = null;
        if (fallback && native) {
            native();
            this._send('CancelIndicator', new GLib.Variant('(u)', [this._serial]));
        }
    }

    _device(event) {
        if (this.devices !== false && !this._timeout && this._available())
            this._emit(event);
    }

    watchAudio(mixer) {
        this._mixer = mixer;
        this._changeSink = mixer.connect('default-sink-changed', () => this._setSink());
        this._setSink();
    }

    _setSink() {
        if (this._port)
            this._sink.disconnect(this._port);
        this._port = 0;
        this._sink = this._mixer.get_default_sink();
        if (!this._sink)
            return;
        this._port = this._sink.connect('notify::port', () => this._output());
        this._output();
    }

    _output() {
        const headset = headphones(this._sink);
        const description = String(this._sink.get_description() ?? '').replace(/\s+/g, ' ').trim().slice(0, 100);
        const previous = this._audio;
        this._audio = {headset, description};
        if (!previous)
            return;
        if (headset && (!previous.headset || previous.description !== description))
            this._device(['headphones', -1, description]);
        else if (!headset && previous.headset)
            this._device(['output', -1, description]);
    }

    watchBattery() {
        const token = new Gio.Cancellable();
        this._token = token;
        Gio.DBusProxy.new_for_bus(Gio.BusType.SYSTEM, Gio.DBusProxyFlags.DO_NOT_AUTO_START,
            null, 'org.freedesktop.UPower', '/org/freedesktop/UPower/devices/DisplayDevice',
            'org.freedesktop.UPower.Device', token, (_source, result) => {
                try {
                    const proxy = Gio.DBusProxy.new_for_bus_finish(result);
                    if (token.is_cancelled())
                        return;
                    this._proxy = proxy;
                    const read = key => proxy.get_cached_property(key)?.deepUnpack();
                    const update = () => this.batteryChanged(batteryState(read('IsPresent'),
                        read('Type'), read('State'), read('Percentage')));
                    this._powerChanged = proxy.connect('g-properties-changed', update);
                    update();
                } catch (e) {
                    if (!token.is_cancelled())
                        console.debug('Island: UPower unavailable: ' + e.message);
                }
            });
    }

    batteryChanged(event) {
        if (!event)
            return;
        const last = this._power;
        this._power = event[0];
        if (last && last !== this._power)
            this._device(event);
    }

    destroy() {
        this.cancel(true);
        this._token?.cancel();
        if (this._powerChanged)
            this._proxy.disconnect(this._powerChanged);
        if (this._port)
            this._sink.disconnect(this._port);
        if (this._changeSink)
            this._mixer.disconnect(this._changeSink);
    }
}
