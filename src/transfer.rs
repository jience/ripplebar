//! Native file-list drag and drop. Never advertise MOVE to either endpoint.
use crate::{
    app::{self, App, connect},
    model::Mode,
    native::*,
    tools::{Action, Panel, Tools},
};
use std::{
    cell::Cell,
    ffi::{CStr, CString, OsStr},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

mod preview;
#[cfg(test)]
mod tests;

const COPY: u32 = 1;

fn uri_list(path: &Path) -> Option<Vec<u8>> {
    if !path.is_absolute() || !path.exists() {
        return None;
    }
    let path = CString::new(path.as_os_str().as_bytes()).ok()?;
    unsafe {
        let file = g_file_new_for_path(path.as_ptr());
        let raw = g_file_get_uri(file);
        let mut data = CStr::from_ptr(raw).to_bytes().to_vec();
        g_free(raw.cast());
        g_object_unref(file);
        data.extend_from_slice(b"\r\n");
        Some(data)
    }
}

unsafe fn local_paths(list: Ptr) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if list.is_null() {
        return paths;
    }
    unsafe {
        // GDK hands over the GSList nodes but retains the GFile objects.
        let head = gdk_file_list_get_files(list);
        let mut node = head;
        while !node.is_null() && paths.len() < 256 {
            let raw = g_file_get_path((*node).data);
            if !raw.is_null() {
                paths.push(PathBuf::from(OsStr::from_bytes(
                    CStr::from_ptr(raw).to_bytes(),
                )));
                g_free(raw.cast());
            }
            node = (*node).next;
        }
        g_slist_free(head);
    }
    paths
}

fn allowed(a: &App) -> bool {
    a.ui.allowed && a.ui.notice.is_none() && a.ui.indicator.is_none()
}

fn private(tools: &Tools) -> bool {
    tools.hub.sharing || tools.hub.privacy
}

// Portal transfer formats can redeem a file-transfer token. Leave these to
// GTK at drop time, even if the sender also advertises a plain URI list.
unsafe fn plain_offer(formats: Ptr) -> bool {
    unsafe {
        gdk_content_formats_contain_mime_type(formats, c"text/uri-list".as_ptr()) != 0
            && [
                c"application/vnd.portal.filetransfer",
                c"application/vnd.portal.files",
            ]
            .iter()
            .all(|mime| gdk_content_formats_contain_mime_type(formats, mime.as_ptr()) == 0)
    }
}

unsafe fn compatible(target: Ptr, formats: Ptr, actions: u32) -> bool {
    // Mirror GtkDropTarget's default acceptance. GdkDrop has already added
    // the GTypes which GTK can deserialize from the source's MIME formats.
    unsafe {
        let target_formats = gtk_drop_target_get_formats(target);
        actions & gtk_drop_target_get_actions(target) != 0
            && (target_formats.is_null()
                || gdk_content_formats_match_gtype(target_formats, formats) != 0)
    }
}

unsafe extern "C" fn accept(target: Ptr, drop: Ptr, _: Ptr) -> i32 {
    // ::accept is first-wins. An after-handler would never run, and GTK
    // checks preload before ::enter.
    let formats = unsafe { gdk_drop_get_formats(drop) };
    let supported = unsafe { compatible(target, formats, gdk_drop_get_actions(drop)) };
    let mut accept = false;
    let mut preload = false;
    app::with(|a| {
        accept = supported && allowed(a);
        preload = accept && !private(&a.tools) && unsafe { plain_offer(formats) };
    });
    // Release the app borrow before GTK can emit any property notifications.
    unsafe { gtk_drop_target_set_preload(target, i32::from(preload)) };
    i32::from(accept)
}

unsafe fn native_count(list: Ptr) -> Option<usize> {
    if list.is_null() {
        return None;
    }
    let head = unsafe { gdk_file_list_get_files(list) };
    let mut node = head;
    let mut count = 0;
    while !node.is_null() {
        // No paths, stat calls, thumbnails, or file contents on hover.
        unsafe {
            count += usize::from(g_file_is_native((*node).data) != 0);
            node = (*node).next;
        }
    }
    unsafe { g_slist_free(head) };
    (count > 0).then_some(count)
}

unsafe fn update_incoming(a: &mut App, target: Ptr) {
    let mut count = None;
    if allowed(a)
        && !private(&a.tools)
        && a.tools.shelf.dragging
        && a.ui.panel == Some(Panel::Files)
    {
        let value = unsafe { gtk_drop_target_get_value(target) };
        if !value.is_null() {
            count = unsafe { native_count(g_value_get_boxed(value)) };
        }
    }
    if count != a.tools.shelf.incoming {
        a.tools.shelf.incoming = count;
        a.wake();
    }
}

unsafe extern "C" fn incoming(target: Ptr, _: Ptr, _: Ptr) {
    app::with(|a| unsafe {
        if gtk_drop_target_get_current_drop(target).is_null() {
            // A failed asynchronous preload may finish without ::drop.
            if a.tools.shelf.dragging || a.tools.shelf.incoming.is_some() {
                a.tools.shelf.hide_drop();
                a.wake();
            }
        } else {
            update_incoming(a, target);
        }
    });
}

unsafe extern "C" fn drop_files(_: Ptr, value: Ptr, _: f64, _: f64, _: Ptr) -> i32 {
    let mut accepted = false;
    app::with(|a| {
        a.tools.shelf.hide_drop();
        if !allowed(a) {
            a.wake();
            return;
        }
        let paths = unsafe { local_paths(g_value_get_boxed(value)) };
        accepted = a.tools.shelf.add(paths);
        if accepted {
            a.tools.hub.style.added = app::now();
        }
        if !a.tools.hub.sharing {
            a.panel(Some(Panel::Files));
        } else {
            a.wake();
        }
    });
    accepted as i32
}

#[test]
fn gdk_file_list_skips_remote_uris_and_keeps_local_paths() {
    unsafe extern "C" {
        fn gdk_file_list_new_from_array(files: *const Ptr, count: usize) -> Ptr;
        fn g_boxed_free(t: usize, p: Ptr);
    }
    unsafe {
        let files = [
            g_file_new_for_uri(c"file:///tmp/a%20b".as_ptr()),
            g_file_new_for_uri(c"https://example.invalid/image".as_ptr()),
            g_file_new_for_path(c"/tmp/设计.png".as_ptr()),
        ];
        let list = gdk_file_list_new_from_array(files.as_ptr(), files.len());
        for f in files {
            g_object_unref(f);
        }
        for _ in 0..2 {
            assert_eq!(native_count(list), Some(2));
            assert_eq!(
                local_paths(list),
                vec![PathBuf::from("/tmp/a b"), PathBuf::from("/tmp/设计.png")]
            );
        }
        g_boxed_free(gdk_file_list_get_type(), list);
    }
}
unsafe extern "C" fn enter(target: Ptr, _: f64, _: f64, _: Ptr) -> u32 {
    let mut result = 0;
    app::with(|a| {
        a.tools.shelf.hide_drop();
        if allowed(a) {
            if a.tools.hub.sharing {
                result = COPY;
                return;
            }
            if a.ui.panel != Some(Panel::Files)
                || a.tools.hub.more_cursor.is_some()
                || a.tools.shelf.preview.is_some()
                || a.tools.shelf.filter_menu
            {
                a.panel(Some(Panel::Files));
            }
            a.tools.shelf.dragging = true;
            unsafe { update_incoming(a, target) };
            a.wake();
            result = COPY;
        }
    });
    result
}
unsafe extern "C" fn leave(_: Ptr, _: Ptr) {
    app::with(|a| {
        a.tools.shelf.hide_drop();
        a.wake();
    });
}
fn drag_items(tools: &Tools, x: f64, y: f64) -> Option<(usize, &[PathBuf])> {
    if tools.shelf.filter_menu {
        return None;
    }
    let Action::Tile(i) = tools.hit(Panel::Files, x, y)? else {
        return None;
    };
    let shelf = &tools.shelf;
    let paths = if shelf.selected.contains(&shelf.paths[i]) {
        let visible = shelf.visible();
        if !shelf
            .selected
            .iter()
            .all(|p| visible.iter().any(|&i| &shelf.paths[i] == p))
        {
            return None;
        }
        &shelf.selected[..]
    } else {
        &shelf.paths[i..=i]
    };
    Some((i, paths))
}

// Only scalar metadata crosses the synchronous prepare → drag-begin boundary.
// GTK owns the source for the whole drag and emits drag-end on cancellation.
thread_local! {
    static NEXT: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
    static ACTIVE: Cell<Ptr> = const { Cell::new(NIL) };
}

pub(crate) fn hide_preview() {
    NEXT.set(None);
    let source = ACTIVE.replace(NIL);
    if !source.is_null() {
        unsafe {
            let drag = gtk_drag_source_get_drag(source);
            if !drag.is_null() {
                gtk_drag_icon_set_child(gtk_drag_icon_get_for_drag(drag), NIL);
            }
            gtk_drag_source_set_icon(source, NIL, 0, 0);
        }
    }
}

unsafe extern "C" fn drag_begin(source: Ptr, _: Ptr, _: Ptr) {
    let Some((index, count)) = NEXT.take() else {
        return;
    };
    ACTIVE.set(source);
    app::with(|a| {
        if allowed(a) {
            preview::set_icon(source, &a.tools, index, count);
        }
    });
}

unsafe extern "C" fn drag_end(source: Ptr, _: Ptr, _: i32, _: Ptr) {
    if ACTIVE.get() == source {
        hide_preview();
    }
}

unsafe extern "C" fn prepare(_: Ptr, x: f64, y: f64, _: Ptr) -> Ptr {
    NEXT.set(None);
    let mut provider = NIL;
    app::with(|a| {
        if !allowed(a) || a.mode != Mode::Panel(Panel::Files) || a.tools.hub.more_cursor.is_some() {
            return;
        }
        let (x, y) = a.coords(x, y);
        let Some((x, y)) = a.ui.motion.shape.panel_coords(x, y) else {
            return;
        };
        let Some((i, paths)) = drag_items(&a.tools, x, y) else {
            return;
        };
        let Some(data) = paths
            .iter()
            .map(|p| uri_list(p))
            .collect::<Option<Vec<_>>>()
            .map(|v| v.concat())
        else {
            a.tools.shelf.feedback = crate::i18n::tr("文件已移动或不可用").into();
            a.wake();
            return;
        };
        unsafe {
            let bytes = g_bytes_new(data.as_ptr(), data.len());
            provider = gdk_content_provider_new_for_bytes(c"text/uri-list".as_ptr(), bytes);
            g_bytes_unref(bytes);
            if !provider.is_null() {
                NEXT.set(Some((i, paths.len())));
            }
        }
    });
    provider
}
pub fn install(area: Ptr) {
    unsafe {
        let target = gtk_drop_target_new(gdk_file_list_get_type(), COPY);
        connect(target, c"accept", accept as *const (), NIL);
        connect(target, c"notify::value", incoming as *const (), NIL);
        connect(target, c"notify::current-drop", incoming as *const (), NIL);
        connect(target, c"drop", drop_files as *const (), NIL);
        connect(target, c"enter", enter as *const (), NIL);
        connect(target, c"leave", leave as *const (), NIL);
        gtk_widget_add_controller(area, target);
        let source = gtk_drag_source_new();
        gtk_drag_source_set_actions(source, COPY);
        connect(source, c"prepare", prepare as *const (), NIL);
        connect(source, c"drag-begin", drag_begin as *const (), NIL);
        connect(source, c"drag-end", drag_end as *const (), NIL);
        gtk_widget_add_controller(area, source);
    }
}

#[test]
fn drag_uses_visible_item_and_cross_page_selection_only() {
    use crate::hub::Theme;
    let mut tools = Tools::default();
    tools.shelf.paths = (0..6).map(|i| format!("/sample/{i}").into()).collect();
    tools.shelf.change(Action::Tile(0));
    tools.shelf.change(Action::Tile(4));
    tools.shelf.change(Action::Next);
    for theme in [Theme::Adaptive, Theme::Mist, Theme::Black] {
        tools.hub.style.theme = theme;
        let layout = tools.file_layout();
        let (x, y, w, h) = layout.bounds(0);
        let (cx, cy) = (x + w / 2., y + h / 2.);
        assert_eq!(
            drag_items(&tools, cx, cy),
            Some((4, tools.shelf.selected.as_slice()))
        );
        let (x, y, w, h) = layout.bounds(1);
        assert_eq!(
            drag_items(&tools, x + w / 2., y + h / 2.),
            Some((5, &tools.shelf.paths[5..]))
        );
        let (rx, ry) = layout.remove_center(0);
        assert!(drag_items(&tools, rx, ry).is_none());
        tools.shelf.preview = Some(4);
        assert!(drag_items(&tools, cx, cy).is_none());
        tools.shelf.preview = None;
        tools.hub.toggle_more(Panel::Files);
        assert!(drag_items(&tools, cx, cy).is_none());
        tools.hub.toggle_more(Panel::Files);
    }
}

#[test]
fn local_uri_is_escaped_once_and_only_when_available() {
    let dir = std::env::temp_dir().join(format!("island #中文-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let uri = String::from_utf8(uri_list(&dir).unwrap()).unwrap();
    assert!(uri.starts_with("file:///") && uri.contains("%20%23") && uri.ends_with("\r\n"));
    std::fs::remove_dir(dir.clone()).unwrap();
    assert!(uri_list(&dir).is_none());
}
