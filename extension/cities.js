// Preferences own city selection. The Shell only receives the committed choice.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import {searchCities, selectedCity, validCity} from './weather.js';
import {cityLimit, weatherPlaces} from './config.js';

function label(place) {
    return [...new Set([place.name, place.admin1, place.country].filter(Boolean))].join(' · ');
}

function labels(places) {
    const names = places.map(label);
    // Identical city and region names still need an unambiguous choice.
    return names.map((name, i) => names.indexOf(name) === names.lastIndexOf(name)
        ? name : name + ' (' + places[i].latitude + ', ' + places[i].longitude + ')');
}

export function mountCityChoices({window, group, city, online, rank, settings, localize, t, toast,
    bindings, save, Adw, Gtk, search = searchCities}) {
    const choices = new Adw.ComboRow({use_subtitle: true, use_markup: false});
    const find = new Gtk.Button({halign: Gtk.Align.CENTER});
    group.add(choices);
    group.add(find);
    const history = new Adw.ComboRow({use_subtitle: true, use_markup: false});
    const actions = new Gtk.Box({halign: Gtk.Align.CENTER, spacing: 8, margin_top: 8, margin_bottom: 8});
    const remove = new Gtk.Button(), clear = new Gtk.Button();
    actions.append(remove);
    actions.append(clear);
    group.add(history);
    group.add(actions);
    group.index(remove, [], actions);
    group.index(clear, [], actions);

    let pending = null, deadline = 0, updating = false, matches = [], query = '', status = '';
    let confirming = false;
    // A missing Shell service can mean the screen has just been locked.
    let paused = true;
    const enabled = () => !paused && online.active && settings().weatherEnabled && settings().weatherRank > 0;
    const cancel = () => {
        pending?.cancel();
        pending = null;
        if (deadline)
            GLib.source_remove(deadline);
        deadline = 0;
    };
    const render = () => {
        const saved = selectedCity(settings());
        const {places, active} = weatherPlaces(settings());
        const first = status ? t(status) : saved?.name ? label(saved) : t('请查找并选择城市');
        updating = true;
        choices.title = t('城市候选');
        choices.model = Gtk.StringList.new([first, ...labels(matches)]);
        choices.selected = 0;
        choices.visible = !!(status || (saved && !saved.name) || matches.length);
        choices.sensitive = matches.length > 0;
        find.label = t('查找城市');
        find.sensitive = enabled() && !!city.text.trim() && !pending;
        history.title = t('已保存城市');
        history.model = Gtk.StringList.new([
            t(settings().weatherCity && active < 0 ? '选择已保存城市' : '使用 GNOME 天气'),
            ...labels(places),
        ]);
        history.selected = active + 1;
        history.visible = actions.visible = places.length > 0;
        remove.sensitive = active >= 0;
        remove.label = t('删除当前城市');
        clear.label = t(confirming ? '再次点击清空' : '清空城市列表');
        updating = false;
    };
    const reset = () => {
        cancel();
        matches = [];
        query = status = '';
        confirming = false;
        render();
    };
    const store = (value, location = null, places = weatherPlaces(settings()).places) => {
        try {
            save({weatherCity: value, weatherLocation: value ? JSON.stringify({query: value, ...location}) : '',
                weatherCities: places.length ? JSON.stringify(places) : ''});
            city.text = value;
        } catch {
            city.text = settings().weatherCity;
            toast('保存失败，请检查配置文件权限');
        }
        reset();
    };
    const remember = (value, place) => {
        const {places} = weatherPlaces(settings());
        const others = places.filter(p => p.latitude !== place.latitude || p.longitude !== place.longitude);
        store(value, place, [{query: value, ...place}, ...others].slice(0, cityLimit));
    };
    const apply = async () => {
        const value = city.text.trim();
        if (!value)
            return store('');
        if (!validCity(value)) {
            city.text = settings().weatherCity;
            reset();
            toast('城市名最多 80 个字符，请勿包含控制字符');
            return;
        }
        if (!enabled()) {
            if (value !== settings().weatherCity)
                store(value);
            return;
        }
        if (pending && query === value)
            return;
        cancel();
        confirming = false;
        matches = [];
        query = value;
        const request = new Gio.Cancellable();
        pending = request;
        status = '正在查找城市…';
        render();
        deadline = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 15, () => {
            deadline = 0;
            request.cancel();
            return GLib.SOURCE_REMOVE;
        });
        try {
            const results = await search(value, settings().language, request);
            if (pending !== request || !enabled() || city.text.trim() !== value)
                return;
            request.set_error_if_cancelled();
            if (results.length === 1)
                return remember(value, results[0]);
            matches = results;
            status = results.length ? '请选择所在地区' : '未找到城市，请检查城市名';
        } catch {
            if (pending === request)
                status = '城市查询失败，请重试';
        } finally {
            if (pending === request) {
                cancel();
                render();
            }
        }
    };
    let wasEnabled = enabled();
    const toggle = () => {
        if (wasEnabled === enabled())
            return;
        wasEnabled = enabled();
        reset();
        const saved = selectedCity(settings());
        if (enabled() && saved && !saved.name && city.text.trim() === settings().weatherCity)
            apply();
    };
    choices.connect('notify::selected', () => {
        if (!updating && enabled() && matches[choices.selected - 1] && city.text.trim() === query)
            remember(query, matches[choices.selected - 1]);
    });
    history.connect('notify::selected', () => {
        if (updating)
            return;
        const place = weatherPlaces(settings()).places[history.selected - 1];
        if (history.selected === 0)
            store('');
        else if (place)
            store(place.query, place);
    });
    remove.connect('clicked', () => {
        const {places, active} = weatherPlaces(settings());
        if (active < 0)
            return;
        places.splice(active, 1);
        const next = places[active] ?? places[0];
        store(next?.query ?? '', next, places);
    });
    clear.connect('clicked', () => {
        if (confirming)
            return store('', null, []);
        confirming = true;
        render();
    });
    city.connect('notify::text', reset);
    city.connect('apply', apply);
    find.connect('clicked', apply);
    online.connect('notify::active', toggle);
    rank.connect('notify::value', toggle);
    window.connect('close-request', () => {
        cancel();
        return false;
    });
    bindings.push(reset);
    localize(render);
    return {
        external(update) {
            const current = settings();
            if (current.weatherLocation === update.weatherLocation && current.weatherCity === update.weatherCity &&
                current.weatherCities === update.weatherCities)
                return;
            const editing = city.text.trim() !== current.weatherCity;
            for (const key of ['weatherLocation', 'weatherCity', 'weatherCities'])
                current[key] = update[key];
            if (!editing)
                city.text = current.weatherCity;
            reset();
        },
        session(state) {
            paused = !state?.ready || state.reason === 'locked' ||
                (state.reason === 'sharing' && settings().sharePrivacy);
            toggle();
        },
    };
}
