// Preferences own city selection. The Shell only receives the committed choice.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import {searchCities, selectedCity, validCity} from './weather.js';

function label(place) {
    return [...new Set([place.name, place.admin1, place.country].filter(Boolean))].join(' · ');
}

export function mountCityChoices({window, group, city, online, rank, settings, localize, t, toast,
    bindings, save, Adw, Gtk, search = searchCities}) {
    const choices = new Adw.ComboRow({use_subtitle: true, use_markup: false});
    const find = new Gtk.Button({halign: Gtk.Align.CENTER});
    group.add(choices);
    group.add(find);

    let pending = null, deadline = 0, updating = false, matches = [], query = '', status = '';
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
        const labels = matches.map(label);
        // Identical city and region names still need an unambiguous choice.
        const names = labels.map((name, i) => labels.indexOf(name) === labels.lastIndexOf(name)
            ? name : name + ' (' + matches[i].latitude + ', ' + matches[i].longitude + ')');
        const first = status ? t(status) : saved?.name ? label(saved) : t('请查找并选择城市');
        updating = true;
        choices.title = t('城市候选');
        choices.model = Gtk.StringList.new([first, ...names]);
        choices.selected = 0;
        choices.visible = !!(status || saved || matches.length);
        choices.sensitive = matches.length > 0;
        find.label = t('查找城市');
        find.sensitive = enabled() && !!city.text.trim() && !pending;
        updating = false;
    };
    const reset = () => {
        cancel();
        matches = [];
        query = status = '';
        render();
    };
    const store = (value, location = null) => {
        try {
            save({weatherCity: value, weatherLocation: value ? JSON.stringify({query: value, ...location}) : ''});
            city.text = value;
        } catch {
            city.text = settings().weatherCity;
            toast('保存失败，请检查配置文件权限');
        }
        reset();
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
                return store(value, results[0]);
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
            store(query, matches[choices.selected - 1]);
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
        session(state) {
            paused = !state?.ready || state.reason === 'locked' ||
                (state.reason === 'sharing' && settings().sharePrivacy);
            toggle();
        },
    };
}
