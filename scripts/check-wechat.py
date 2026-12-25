#!/usr/bin/python3
"""Summarize tray events only. Never request tooltip, titles or menu items."""
import collections
import pathlib
import sys
from gi.repository import Gio, GLib

TRAY = 'org.kde.StatusNotifierItem'
FDO = 'org.freedesktop.StatusNotifierItem'
LAUNCHER = 'com.canonical.Unity.LauncherEntry'
PROPS = 'org.freedesktop.DBus.Properties'
DBUS = 'org.freedesktop.DBus'
WATCHER = 'org.kde.StatusNotifierWatcher'
NAMES = {
    '微信': {'wechat', 'weixin', 'com.tencent.wechat', '微信'},
    '钉钉': {'com.alibabainc.dingtalk', 'com.alibabainc.', 'dingtalk', 'dingding', '钉钉'},
}


def endpoint(entry):
    service, sep, suffix = entry.partition('/')
    return service.rstrip('@'), '/' + suffix if sep else '/StatusNotifierItem'


def check(bus):
    def call(name, path, interface, method, signature, *args):
        try:
            return bus.call_sync(name, path, interface, method, GLib.Variant(signature, args),
                                 None, Gio.DBusCallFlags.NO_AUTO_START, 900, None).unpack()[0]
        except GLib.Error:
            return None

    identities = {}
    counts = {name: collections.Counter() for name in NAMES}

    def identify(owner, path, iface):
        if owner in identities and identities[owner][0]:
            return True
        pid = call(DBUS, '/org/freedesktop/DBus', DBUS, 'GetConnectionUnixProcessID', '(s)', owner)
        proc = pathlib.Path('/proc') / str(pid)
        try:
            exe = (proc / 'exe').readlink().name
        except OSError:
            exe = ''
        try:
            name = (proc / 'comm').read_text().strip()
        except OSError:
            name = ''
        app_id = ''
        if iface in (TRAY, FDO):
            app_id = call(owner, path, PROPS, 'Get', '(ss)', iface, 'Id') or ''
        match = next((label for label, aliases in NAMES.items()
                      if any(value.casefold() in aliases for value in (exe, name, str(app_id)))), None)
        if match and owner not in identities:
            print('识别到%s  可执行文件匹配=%s  进程名匹配=%s  托盘ID匹配=%s' %
                  (match, exe.casefold() in NAMES[match], name.casefold() in NAMES[match],
                   str(app_id).casefold() in NAMES[match]), flush=True)
        identities[owner] = (match, path)
        return match

    def changed(_bus, owner, path, iface, member, params, *_):
        if iface == LAUNCHER:
            if params.get_child_value(0).get_string().lower() not in (
                    'application://wechat.desktop', 'application://com.tencent.wechat.desktop',
                    'application://com.alibabainc.dingtalk.desktop', 'application://dingtalk.desktop'):
                return
        elif iface == PROPS:
            iface = params.get_child_value(0).get_string()
        if owner not in identities or identities[owner][1] != path:
            identify(owner, path, iface)
        app = identities[owner][0]
        if app:
            if member == 'NewStatus':
                status = params.get_child_value(0).get_string()
                if status in ('Active', 'Passive', 'NeedsAttention'):
                    member += '.' + status
            counts[app][member] += 1

    for iface in (TRAY, FDO):
        for member in ('NewIcon', 'NewStatus', 'NewOverlayIcon', 'NewAttentionIcon', 'NewIconThemePath'):
            bus.signal_subscribe(None, iface, member, None, None, Gio.DBusSignalFlags.NONE, changed)
        bus.signal_subscribe(None, PROPS, 'PropertiesChanged', None, iface, Gio.DBusSignalFlags.NONE, changed)
    bus.signal_subscribe(None, LAUNCHER, 'Update', None, None, Gio.DBusSignalFlags.NONE, changed)
    items = call(WATCHER, '/StatusNotifierWatcher', PROPS, 'Get', '(ss)', WATCHER,
                 'RegisteredStatusNotifierItems')
    for entry in items or []:
        service, path = endpoint(entry)
        owner = call(DBUS, '/org/freedesktop/DBus', DBUS, 'GetNameOwner', '(s)', service)
        if owner:
            identify(owner, path, TRAY)
    print('托盘服务可用=%s' % (items is not None), flush=True)
    print('请保持微信和钉钉最小化，在 45 秒内接收群消息。', flush=True)
    loop = GLib.MainLoop()
    GLib.timeout_add_seconds(45, loop.quit)
    loop.run()
    for app, stats in counts.items():
        print(app, '事件计数', dict(stats) or '无')


if __name__ == '__main__':
    try:
        check(Gio.bus_get_sync(Gio.BusType.SESSION, None))
    except GLib.Error:
        sys.exit('请在当前 GNOME 桌面的终端运行。')
