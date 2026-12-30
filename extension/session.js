// The preferences window runs in a separate process. Only publish display
// geometry and shortcut state here, never the user's complete settings.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

const SHELL = 'org.gnome.Shell';
const PATH = '/io/github/island/Session';
const IFACE = 'io.github.island.Session';
const XML = `<node><interface name="${IFACE}">
    <method name="Status"><arg direction="out" type="s" name="state"/></method>
    <method name="Show"><arg direction="in" type="s" name="action"/><arg direction="out" type="b" name="shown"/></method>
    <signal name="Changed"/>
</interface></node>`;
const actions = new Set(['locate', 'test', 'guide']);

export function exportSession(bus, read, show) {
    const obj = Gio.DBusExportedObject.wrapJSObject(XML, {
        Status: () => JSON.stringify(read()),
        Show: action => actions.has(action) && show(action),
    });
    obj.export(bus, PATH);
    let previous;
    return {
        changed(value = read()) {
            const state = JSON.stringify(value);
            if (previous !== state) {
                previous = state;
                obj.emit_signal('Changed', null);
            }
        },
        destroy() {
            obj.unexport();
        },
    };
}

function call(name, args, type) {
    return new Promise((resolve, reject) => {
        Gio.DBus.session.call(SHELL, PATH, IFACE, name, args, new GLib.VariantType(type),
            Gio.DBusCallFlags.NO_AUTO_START, 2000, null, (connection, result) => {
                try {
                    resolve(connection.call_finish(result).deepUnpack()[0]);
                } catch (e) {
                    reject(e);
                }
            });
    });
}

export async function requestSession(action) {
    if (!actions.has(action))
        return false;
    try {
        return await call('Show', new GLib.Variant('(s)', [action]), '(b)');
    } catch {
        return false;
    }
}

export function watchSession(callback) {
    let sequence = 0;
    let closed = false;
    const refresh = async () => {
        const current = ++sequence;
        let status = null;
        try {
            status = JSON.parse(await call('Status', null, '(s)'));
        } catch {
            // The extension may be disabled while its preferences are open.
        }
        if (!closed && current === sequence)
            callback(status);
    };
    let id = 0;
    try {
        id = Gio.DBus.session.signal_subscribe(SHELL, IFACE, 'Changed', PATH, null,
            Gio.DBusSignalFlags.NONE, refresh);
    } catch {
        // A standalone preview can run without a session bus.
    }
    refresh();
    return () => {
        closed = true;
        if (id)
            Gio.DBus.session.signal_unsubscribe(id);
        id = 0;
    };
}
