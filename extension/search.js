// Adw's built-in search only sees top-level preferences rows. Keep an index of
// the real controls so a match can expand its section without copying its value.
export function mountSearch({window, Gtk, Gdk, Adw, t, localize}) {
    const entries = new Map();
    const items = [];
    window.search_enabled = false;

    const words = value => value.normalize('NFKC').toLowerCase();
    function matches(query) {
        const phrase = words(query.trim());
        const terms = phrase.split(/\s+/);
        const contains = value => terms.every(term => value.includes(term));
        const hits = [];
        for (const {page, section, child, aliases, folded, container} of items) {
            const title = child.title || child.label;
            if (!title || child.visible === false || section.visible === false || container?.visible === false)
                continue;
            // Never index entry text, displayed values, credentials or user paths.
            const path = [page.title, section.title].filter(Boolean).join(' → ');
            const direct = words(title + ' ' + path);
            // Searching for Weather should find its controls before the idle
            // display selector, which merely offers Weather as an option.
            const rank = words(section.title || '') === phrase ? 0 : contains(words(title)) ? 1 :
                contains(direct) ? 2 : contains(direct + ' ' + words(aliases.map(t).join(' '))) ? 3 : -1;
            if (rank >= 0)
                hits.push({page, section, child, folded, title, path, rank});
        }
        return hits.sort((a,b) => a.rank - b.rank);
    }

    function reveal(item) {
        entries.get(window.visible_page)?.clear();
        window.visible_page = item.page;
        if (item.folded)
            item.section.expanded = true;
        const target = item.child.sensitive === false && item.folded ? item.section : item.child;
        target.grab_focus();
        // A newly expanded row may still be clipped while its revealer animates.
        const scroller = target.get_ancestor(Gtk.ScrolledWindow);
        if (!scroller)
            return;
        let started;
        target.add_tick_callback((widget, clock) => {
            started ??= clock.get_frame_time();
            const [ok, bounds] = widget.compute_bounds(scroller);
            if (ok) {
                const adj = scroller.vadjustment;
                const top = adj.value + bounds.origin.y;
                adj.clamp_page(top, top + bounds.size.height);
            }
            return clock.get_frame_time() - started < 350000;
        });
    }

    function addPage(page) {
        const group = new Adw.PreferencesGroup({name: 'ripplebar-search'});
        const box = new Gtk.Box({orientation: Gtk.Orientation.VERTICAL, spacing: 8});
        const entry = new Gtk.SearchEntry({name: 'ripplebar-query'});
        const list = new Gtk.ListBox({selection_mode: Gtk.SelectionMode.NONE, visible: false});
        list.add_css_class('boxed-list');
        box.append(entry);
        box.append(list);
        group.add(box);
        page.add(group);
        function update() {
            list.remove_all();
            list.visible = !!entry.text.trim();
            if (!list.visible)
                return;
            const hits = matches(entry.text);
            if (!hits.length)
                list.append(new Adw.ActionRow({title: t('未找到匹配的设置')}));
            for (const item of hits) {
                const row = new Adw.ActionRow({title: item.title, subtitle: item.path,
                    use_markup: false, activatable: true});
                row.connect('activated', () => reveal(item));
                list.append(row);
            }
        }
        entries.set(page, {entry, update, clear() {
            if (entry.text) {
                entry.text = '';
                update();
            }
        }});
        entry.connect('search-changed', update);
        entry.connect('activate', () => {
            if (!entry.text.trim())
                return;
            const [first] = matches(entry.text);
            if (first)
                reveal(first);
        });
        entry.connect('stop-search', () => entries.get(page).clear());
    }

    function section(page, group, expander = null) {
        const index = (child, aliases = [], container = null) => {
            items.push({page, section: expander ?? group, child, aliases, container, folded: !!expander});
        };
        return {index, add(child, aliases) {
            index(child, aliases);
            if (expander)
                expander.add_row(child);
            else
                group.add(child);
        }};
    }

    window.connect('notify::visible-page', () => {
        for (const [page, search] of entries) {
            if (page !== window.visible_page)
                search.clear();
        }
    });
    const keys = new Gtk.EventControllerKey();
    keys.set_propagation_phase(Gtk.PropagationPhase.CAPTURE);
    keys.connect('key-pressed', (_keys, key, _code, state) => {
        if (key !== Gdk.KEY_f || (state & Gtk.accelerator_get_default_mod_mask()) !== Gdk.ModifierType.CONTROL_MASK)
            return false;
        const page = window.visible_page;
        if (!entries.has(page))
            return false;
        page.scroll_to_top();
        entries.get(page).entry.grab_focus();
        return true;
    });
    window.add_controller(keys);
    return {section, addPage, finish() {
        localize(() => {
            for (const {entry, update} of entries.values()) {
                entry.placeholder_text = t('搜索所有设置（Ctrl+F）');
                update();
            }
        });
    }};
}
