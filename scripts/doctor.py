#!/usr/bin/python3
"""Read the current GNOME session without changing settings or reading track titles."""

import argparse
import subprocess
import sys
import time
from gi.repository import Gio, GLib


def call(bus, name, path, interface, method, args=None):
    return bus.call_sync(name, path, interface, method, args, None,
                         Gio.DBusCallFlags.NONE, 2500, None).unpack()[0]


def check(bus):
    dbus = 'org.freedesktop.DBus'
    names = call(bus, dbus, '/org/freedesktop/DBus', dbus, 'ListNames')
    shell = 'org.gnome.Shell.Extensions'
    try:
        info = call(bus, shell, '/org/gnome/Shell/Extensions', shell,
                    'GetExtensionInfo', GLib.Variant('(s)', ('island@local',)))
        state = {1: '运行中', 2: '未启用', 3: '错误', 4: '版本不兼容',
                 6: '已加载', 7: '正在停用', 8: '正在启用'}
        print('GNOME 扩展：', state.get(info.get('state'), '未找到'))
        if info.get('error'):
            print('扩展错误：', info['error'])
    except GLib.Error as error:
        print('无法读取扩展状态：', error.message)

    running = 'io.github.island.Notch' in names
    print('RippleBar 主程序：', '已注册' if running else '未注册')
    players = [name for name in names if name.startswith('org.mpris.MediaPlayer2.')]
    playing = False
    for player in players:
        try:
            props = GLib.Variant('(ss)', ('org.mpris.MediaPlayer2.Player', 'PlaybackStatus'))
            status = call(bus, player, '/org/mpris/MediaPlayer2',
                          'org.freedesktop.DBus.Properties', 'Get', props)
            playing |= status == 'Playing'
            print('播放器：', player.split('.')[3], status)
        except GLib.Error as error:
            print('播放状态不可用：', error.code)
    if not players:
        print('未检测到接入 MPRIS 的播放器。')
    if running and not playing:
        print('当前没有播放中的媒体。请检查「外观 → 空闲显示」，或在「显示位置」中点击「定位灵动岛」。')
    if not running:
        print('主程序未在当前会话注册，无法显示灵动岛。')
    return running


EVENTS = {
    ('org.freedesktop.Notifications', 'Notify'): '系统通知请求',
    ('org.gtk.Notifications', 'AddNotification'): '系统通知请求',
    ('org.freedesktop.portal.Notification', 'AddNotification'): '系统通知请求',
    ('io.github.island.Bridge', 'State'): '扩展状态',
    ('io.github.island.Bridge', 'Painted'): '绘制回执',
}


def stages(lines):
    # Profile mode contains only message headers. A portal or GNOME proxy
    # may relay a request, so report presence rather than message counts.
    seen = set()
    for line in lines.splitlines():
        fields = line.split()
        if len(fields) >= 8 and not line.startswith('#'):
            event = EVENTS.get(tuple(fields[-2:]))
            if event:
                seen.add(event)
    return seen


def sample(seconds, *, control=False):
    rules = [f"interface='{iface}',member='{member}'" for iface, member in EVENTS]
    with subprocess.Popen(['stdbuf', '-oL', 'dbus-monitor', '--session', '--profile', *rules],
                          stdout=subprocess.PIPE, text=True) as proc:
        try:
            time.sleep(0.3)
            if proc.poll() is not None:
                raise RuntimeError('无法启动会话通知检测。')
            if control:
                subprocess.run(['notify-send', '-t', '2500', 'RippleBar', '系统通知通路测试'],
                               check=True, timeout=5)
            else:
                print(f'现在请从另一个账号发来一条消息，保持聊天窗口最小化，等待 {seconds} 秒。', flush=True)
            try:
                proc.communicate(timeout=seconds)
                raise RuntimeError('会话通知检测意外中断。')
            except subprocess.TimeoutExpired:
                proc.terminate()
                lines, _ = proc.communicate()
        finally:
            if proc.poll() is None:
                proc.terminate()
    result = stages(lines)
    print('系统测试' if control else '收信测试',
          ' '.join(f"{name}={'有' if name in result else '无'}"
                   for name in dict.fromkeys(EVENTS.values())), flush=True)
    return result


def notifications():
    print('仅检测通知事件标记，不记录消息正文。请退出全屏，不要点击测试横幅。', flush=True)
    baseline = sample(6, control=True)
    if '系统通知请求' not in baseline:
        print('无法检测基准通知，不能据此判断应用是否发出了通知。')
        return
    if '绘制回执' not in baseline:
        print('普通系统通知未收到灵动岛回执，请先确认免打扰、全屏和扩展状态。')
        return
    received = sample(30)
    if '系统通知请求' not in received:
        print('本次未检测到标准通知请求。请检查客户端提醒设置、会话静音和发送账号。')
    elif '扩展状态' not in received:
        print('有通知请求，未观察到扩展状态变化。请检查应用横幅设置、通知优先级和聊天窗口焦点。')
    elif '绘制回执' not in received:
        print('扩展状态有变化，但未收到绘制回执。可能为原生横幅回退或渲染异常。')
    else:
        print('测试时段有绘制回执。若混有其他应用通知，请在安静时段重新验证。')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--notifications', action='store_true', help='检测系统通知及灵动岛回执')
    args = parser.parse_args()
    try:
        if check(Gio.bus_get_sync(Gio.BusType.SESSION, None)) and args.notifications:
            notifications()
    except GLib.Error as error:
        sys.exit('无法连接桌面会话，请在 Ubuntu 桌面终端运行。' + error.message)
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        sys.exit(str(error))
