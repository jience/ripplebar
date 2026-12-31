import Pango from 'gi://Pango';
import PangoCairo from 'gi://PangoCairo';

// GDK indices and Shell indices are unrelated. Match their logical rectangles,
// including negative origins, portrait screens and fractional scale layouts.
export function displayLayout(screens, width, height, selected, session) {
    if (!screens.length || width <= 24 || height <= 24)
        return [];
    const left = Math.min(...screens.map(s => s.x));
    const top = Math.min(...screens.map(s => s.y));
    const spanX = Math.max(...screens.map(s => s.x + s.width)) - left;
    const spanY = Math.max(...screens.map(s => s.y + s.height)) - top;
    const scale = Math.min((width - 24) / spanX, (height - 24) / spanY);
    const same = (a, b) => b && a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height;
    return screens.map(s => {
        const primary = !!same(s, session?.primary);
        return {
            id: s.id, primary, current: !!same(s, session?.monitor),
            selected: selected ? s.id === selected : primary,
            x: (width - scale * spanX) / 2 + (s.x - left) * scale + 3,
            y: (height - scale * spanY) / 2 + (s.y - top) * scale + 3,
            width: Math.max(1, scale * s.width - 6), height: Math.max(1, scale * s.height - 6),
        };
    });
}

function paintScreen(cr, tile, dark, t) {
    const {x, y, width, height, id, primary, selected, current} = tile;
    const radius = Math.min(10, width / 2, height / 2);
    cr.newPath();
    for (const [cx, cy, angle] of [[x + width - radius, y + radius, -1],
        [x + width - radius, y + height - radius, 0], [x + radius, y + height - radius, 1],
        [x + radius, y + radius, 2]])
        cr.arc(cx, cy, radius, angle * Math.PI / 2, (angle + 1) * Math.PI / 2);
    cr.closePath();
    const ink = dark ? [0.93, 0.95, 1] : [0.1, 0.13, 0.2];
    const accent = dark ? [0.39, 0.88, 0.91] : [0.06, 0.44, 0.56];
    cr.setSourceRGBA(...(current ? accent : ink), current ? 0.15 : 0.055);
    cr.fillPreserve();
    cr.setSourceRGBA(...(selected ? accent : ink), selected ? 0.98 : 0.28);
    cr.setLineWidth(selected ? 2 : 1);
    cr.stroke();
    if (current) {
        cr.setSourceRGBA(...accent, 1);
        cr.setLineWidth(Math.min(5, height));
        cr.setLineCap(1);
        cr.moveTo(x + width * 0.38, y + 3);
        cr.lineTo(x + width * 0.62, y + 3);
        cr.stroke();
    }
    if (width < 35 || height < 23)
        return;
    const label = PangoCairo.create_layout(cr);
    const font = Pango.FontDescription.from_string('Sans Bold');
    font.set_absolute_size(13 * Pango.SCALE);
    label.set_font_description(font);
    label.set_width((width - 12) * Pango.SCALE);
    label.set_alignment(Pango.Alignment.CENTER);
    label.set_ellipsize(Pango.EllipsizeMode.END);
    label.set_text(id, -1);
    cr.setSourceRGBA(...ink, 1);
    const twoLines = primary && height >= 57;
    cr.moveTo(x + 6, y + (height - label.get_pixel_size()[1]) / 2 - (twoLines ? 10 : 0));
    PangoCairo.show_layout(cr, label);
    if (twoLines) {
        font.set_absolute_size(11 * Pango.SCALE);
        label.set_font_description(font);
        label.set_text(t('主屏'), -1);
        cr.setSourceRGBA(...ink, 0.74);
        cr.moveTo(x + 6, y + (height - label.get_pixel_size()[1]) / 2 + 10);
        PangoCairo.show_layout(cr, label);
    }
}

export function mountDisplays({group, monitors, select, settings, t, request, Adw, Gtk}) {
    const map = new Gtk.DrawingArea({name: 'ripplebar-displays', content_height: 152, hexpand: true});
    const status = new Adw.ActionRow({use_markup: false});
    const locate = new Gtk.Button();
    const test = new Gtk.Button();
    const actions = new Gtk.Box({halign: Gtk.Align.CENTER, spacing: 8, margin_top: 8, margin_bottom: 10});
    actions.append(locate);
    actions.append(test);
    group.add(map);
    group.add(status);
    group.add(actions);
    group.index(locate);
    group.index(test);

    let screens = [], session = null, listeners = [];
    const layout = (width, height) => displayLayout(screens, width, height, settings().connector, session);
    map.set_draw_func((_area, cr, width, height) => {
        const dark = Adw.StyleManager.get_default().dark;
        for (const tile of layout(width, height))
            paintScreen(cr, tile, dark, t);
    });
    const click = new Gtk.GestureClick({button: 1});
    click.connect('released', (_event, count, x, y) => {
        if (count !== 1)
            return;
        const hit = layout(map.get_width(), map.get_height()).find(tile =>
            x >= tile.x && x < tile.x + tile.width && y >= tile.y && y < tile.y + tile.height);
        if (hit)
            select(hit.id);
    });
    map.add_controller(click);
    map.set_cursor_from_name('pointer');
    locate.connect('clicked', () => request('locate'));
    test.connect('clicked', () => request('test'));
    const blocked = {
        starting: '灵动岛正在启动',
        locked: '解锁后可测试',
        overview: '退出概览后可测试',
        fullscreen: '退出全屏后可测试',
        calendar: '关闭日历后可测试',
        banner: '通知收起后可测试',
        sharing: '停止共享后可测试',
    };
    function refresh() {
        const current = layout(500, 152).find(tile => tile.current);
        const summon = settings().followMode === 'summon';
        const messages = [];
        if (!session) {
            messages.push(t('请先启用 RippleBar 扩展'));
        } else {
            if (current)
                messages.push(current.id + (current.primary ? ' · ' + t('主屏') : ''));
            else if (session.monitor)
                messages.push(session.monitor.width + ' × ' + session.monitor.height);
            if (session.fallback)
                messages.push(t('选定的显示器未连接，已回到主屏'));
            else if (summon && current && !current.selected)
                messages.push(t('已临时移至其他屏幕'));
            if (!session.allowed || !session.ready)
                messages.push(t(blocked[session.reason] ?? '当前无法显示，请检查扩展和桌面状态'));
        }
        status.title = t('灵动岛当前位置');
        status.subtitle = messages.join(' · ');
        locate.label = t('定位灵动岛');
        test.label = t('测试唤出');
        locate.sensitive = test.sensitive = !!session?.ready && !!session.allowed;
        map.tooltip_text = t(summon ? '边框表示启动屏幕，顶部短线表示当前位置。点击屏幕可更改启动屏幕。' :
            '边框表示所选屏幕，顶部短线表示灵动岛位置。点击屏幕可固定位置。');
        map.visible = screens.length > 0;
        map.queue_draw();
    }
    function clear() {
        for (const [monitor, id] of listeners)
            monitor.disconnect(id);
        listeners = [];
    }
    function read() {
        clear();
        screens = [];
        for (let i = 0; i < monitors.get_n_items(); i++) {
            const monitor = monitors.get_item(i);
            const id = monitor.get_connector();
            if (!id)
                continue;
            const {x, y, width, height} = monitor.get_geometry();
            if (width > 0 && height > 0)
                screens.push({id, x, y, width, height});
            listeners.push([monitor, monitor.connect('notify::geometry', read)]);
        }
        refresh();
    }
    return {read, clear, refresh, update(value) { session = value; refresh(); }};
}
