//! Narrow ABI surface for Ubuntu 24.04. All GObject handles are opaque.
//! Callback signatures follow the signal definitions in GTK 4.14 and GIO 2.80.
use std::ffi::{CStr, CString, c_char, c_void};
pub type Ptr = *mut c_void;
pub type Str = *const c_char;
pub const NIL: Ptr = std::ptr::null_mut();
pub fn string(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap()
}
pub unsafe fn text(s: Str) -> String {
    if s.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned()
    }
}
#[repr(C)]
#[derive(PartialEq, Eq, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}
#[repr(C)]
pub struct Error {
    pub domain: u32,
    pub code: i32,
    pub message: Str,
}
#[repr(C)]
pub struct ListNode {
    pub data: Ptr,
    pub next: *mut ListNode,
}

#[link(name = "libgtk-4.so.1", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    pub fn gtk_application_new(id: Str, flags: i32) -> Ptr;
    pub fn gtk_application_window_new(app: Ptr) -> Ptr;
    pub fn gtk_window_set_title(window: Ptr, title: Str);
    pub fn gtk_window_set_decorated(window: Ptr, value: i32);
    pub fn gtk_window_set_resizable(window: Ptr, value: i32);
    pub fn gtk_window_set_default_size(window: Ptr, w: i32, h: i32);
    pub fn gtk_window_set_child(window: Ptr, child: Ptr);
    pub fn gtk_drawing_area_new() -> Ptr;
    pub fn gtk_drawing_area_set_draw_func(
        area: Ptr,
        cb: unsafe extern "C" fn(Ptr, Ptr, i32, i32, Ptr),
        data: Ptr,
        drop: Ptr,
    );
    pub fn gtk_widget_set_visible(widget: Ptr, v: i32);
    pub fn gtk_widget_set_focusable(widget: Ptr, v: i32);
    pub fn gtk_widget_add_css_class(widget: Ptr, name: Str);
    pub fn gtk_widget_get_display(widget: Ptr) -> Ptr;
    pub fn gtk_widget_set_cursor_from_name(widget: Ptr, name: Str);
    pub fn gtk_widget_queue_draw(widget: Ptr);
    pub fn gtk_widget_add_tick_callback(
        widget: Ptr,
        cb: unsafe extern "C" fn(Ptr, Ptr, Ptr) -> i32,
        data: Ptr,
        drop: Ptr,
    ) -> u32;
    pub fn gtk_widget_add_controller(widget: Ptr, controller: Ptr);
    pub fn gtk_gesture_drag_new() -> Ptr;
    pub fn gtk_drop_target_new(kind: usize, actions: u32) -> Ptr;
    pub fn gtk_drop_target_get_formats(target: Ptr) -> Ptr;
    pub fn gtk_drop_target_get_actions(target: Ptr) -> u32;
    pub fn gtk_drop_target_set_preload(target: Ptr, preload: i32);
    pub fn gtk_drop_target_get_value(target: Ptr) -> Ptr;
    pub fn gtk_drop_target_get_current_drop(target: Ptr) -> Ptr;
    pub fn gdk_drop_get_formats(drop: Ptr) -> Ptr;
    pub fn gdk_drop_get_actions(drop: Ptr) -> u32;
    pub fn gdk_content_formats_match_gtype(first: Ptr, second: Ptr) -> usize;
    pub fn gdk_content_formats_contain_mime_type(formats: Ptr, mime: Str) -> i32;
    pub fn gdk_file_list_get_type() -> usize;
    pub fn gdk_file_list_get_files(files: Ptr) -> *const ListNode;
    pub fn gtk_drag_source_new() -> Ptr;
    pub fn gtk_drag_source_set_actions(source: Ptr, actions: u32);
    pub fn gtk_drag_source_set_icon(source: Ptr, paintable: Ptr, x: i32, y: i32);
    pub fn gtk_drag_source_get_drag(source: Ptr) -> Ptr;
    pub fn gtk_drag_icon_get_for_drag(drag: Ptr) -> Ptr;
    pub fn gtk_drag_icon_set_child(icon: Ptr, child: Ptr);
    pub fn gdk_texture_new_for_pixbuf(pixbuf: Ptr) -> Ptr;
    pub fn gdk_content_provider_new_for_bytes(mime: Str, bytes: Ptr) -> Ptr;
    pub fn gtk_gesture_click_new() -> Ptr;
    pub fn gtk_gesture_single_set_button(g: Ptr, b: u32);
    pub fn gtk_event_controller_motion_new() -> Ptr;
    pub fn gtk_event_controller_scroll_new(flags: u32) -> Ptr;
    pub fn gtk_event_controller_key_new() -> Ptr;
    pub fn gdk_keyval_to_unicode(key: u32) -> u32;
    pub fn gtk_widget_grab_focus(widget: Ptr) -> i32;
    pub fn gtk_accessible_update_property(widget: Ptr, property: i32, ...);
    pub fn gtk_settings_get_default() -> Ptr;
    pub fn gtk_css_provider_new() -> Ptr;
    pub fn gtk_css_provider_load_from_string(provider: Ptr, style: Str);
    pub fn gtk_style_context_add_provider_for_display(display: Ptr, provider: Ptr, priority: u32);
    pub fn gtk_native_get_surface(window: Ptr) -> Ptr;
    pub fn gdk_surface_set_input_region(surface: Ptr, region: Ptr);
    pub fn gdk_cairo_set_source_pixbuf(cr: Ptr, pixbuf: Ptr, x: f64, y: f64);
    pub fn gdk_pixbuf_get_from_surface(
        surface: Ptr,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> Ptr;
    pub fn gtk_icon_theme_get_for_display(display: Ptr) -> Ptr;
    pub fn gtk_icon_theme_lookup_icon(
        theme: Ptr,
        icon: Str,
        fallbacks: Ptr,
        size: i32,
        scale: i32,
        direction: i32,
        flags: i32,
    ) -> Ptr;
    pub fn gtk_icon_paintable_get_file(icon: Ptr) -> Ptr;
}

#[link(name = "libgobject-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    pub fn g_object_unref(o: Ptr);
    pub fn g_value_get_boxed(v: Ptr) -> Ptr;
    pub fn g_object_get(o: Ptr, first: Str, ...);
    pub fn g_signal_connect_data(
        o: Ptr,
        signal: Str,
        cb: *const (),
        data: Ptr,
        drop: Ptr,
        flags: i32,
    ) -> u64;
}
#[link(name = "libgio-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    pub fn g_application_run(app: Ptr, argc: i32, argv: Ptr) -> i32;
    pub fn g_application_command_line_get_arguments(cmd: Ptr, argc: *mut i32) -> *mut Str;
    pub fn g_application_command_line_print(cmd: Ptr, fmt: Str, ...);
    pub fn g_application_get_dbus_connection(app: Ptr) -> Ptr;
    pub fn g_application_quit(app: Ptr);
    pub fn g_settings_new(schema: Str) -> Ptr;
    pub fn g_settings_new_with_path(schema: Str, path: Str) -> Ptr;
    pub fn g_settings_get_boolean(settings: Ptr, key: Str) -> i32;
    pub fn g_desktop_app_info_new(id: Str) -> Ptr;
    pub fn g_app_info_launch(app: Ptr, files: Ptr, context: Ptr, error: Ptr) -> i32;
    pub fn g_file_new_for_uri(uri: Str) -> Ptr;
    pub fn g_file_new_for_path(path: Str) -> Ptr;
    pub fn g_file_get_path(file: Ptr) -> *mut c_char;
    pub fn g_file_is_native(file: Ptr) -> i32;
    pub fn g_file_get_uri(file: Ptr) -> *mut c_char;
    pub fn g_memory_input_stream_new_from_data(data: *const u8, size: isize, drop: Ptr) -> Ptr;
    pub fn g_dbus_connection_call(
        conn: Ptr,
        name: Str,
        path: Str,
        iface: Str,
        method: Str,
        args: Ptr,
        reply: Ptr,
        flags: i32,
        timeout: i32,
        cancel: Ptr,
        cb: unsafe extern "C" fn(Ptr, Ptr, Ptr),
        data: Ptr,
    );
    pub fn g_dbus_connection_call_finish(conn: Ptr, result: Ptr, error: *mut *mut Error) -> Ptr;
    pub fn g_dbus_connection_signal_subscribe(
        conn: Ptr,
        name: Str,
        iface: Str,
        signal: Str,
        path: Str,
        arg: Str,
        flags: i32,
        cb: unsafe extern "C" fn(Ptr, Str, Str, Str, Str, Ptr, Ptr),
        data: Ptr,
        drop: Ptr,
    ) -> u32;
    pub fn g_dbus_connection_emit_signal(
        conn: Ptr,
        name: Str,
        path: Str,
        iface: Str,
        signal: Str,
        args: Ptr,
        error: Ptr,
    ) -> i32;
}
#[link(name = "libglib-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    pub fn g_free(p: Ptr);
    pub fn g_base64_encode(data: *const u8, length: usize) -> *mut c_char;
    pub fn g_base64_decode(data: Str, length: *mut usize) -> *mut u8;
    pub fn g_slist_free(list: *const ListNode);
    pub fn g_bytes_new(data: *const u8, size: usize) -> Ptr;
    pub fn g_bytes_unref(bytes: Ptr);
    pub fn g_strfreev(arr: *mut Str);
    pub fn g_error_free(e: *mut Error);
    pub fn g_get_monotonic_time() -> i64;
    pub fn g_date_time_new_from_unix_local(at: i64) -> Ptr;
    pub fn g_date_time_get_utc_offset(dt: Ptr) -> i64;
    pub fn g_date_time_unref(dt: Ptr);
    pub fn g_timeout_add(ms: u32, cb: unsafe extern "C" fn(Ptr) -> i32, data: Ptr) -> u32;
    pub fn g_source_remove(id: u32) -> i32;
    pub fn g_unix_signal_add(sig: i32, cb: unsafe extern "C" fn(Ptr) -> i32, data: Ptr) -> u32;
    pub fn g_variant_new(fmt: Str, ...) -> Ptr;
    pub fn g_variant_unref(v: Ptr);
    pub fn g_variant_get_type_string(v: Ptr) -> Str;
    pub fn g_variant_get_variant(v: Ptr) -> Ptr;
    pub fn g_variant_get_child_value(v: Ptr, index: usize) -> Ptr;
    pub fn g_variant_n_children(v: Ptr) -> usize;
    pub fn g_variant_lookup_value(v: Ptr, key: Str, ty: Ptr) -> Ptr;
    pub fn g_variant_get_string(v: Ptr, n: Ptr) -> Str;
    pub fn g_variant_get_int64(v: Ptr) -> i64;
    pub fn g_variant_get_uint32(v: Ptr) -> u32;
    pub fn g_variant_get_int32(v: Ptr) -> i32;
    pub fn g_variant_get_boolean(v: Ptr) -> i32;
    pub fn g_variant_get_double(v: Ptr) -> f64;
}
#[link(
    name = "libgdk_pixbuf-2.0.so.0",
    kind = "dylib",
    modifiers = "+verbatim"
)]
unsafe extern "C" {
    pub fn gdk_pixbuf_new_from_stream_at_scale(
        stream: Ptr,
        w: i32,
        h: i32,
        ratio: i32,
        cancel: Ptr,
        error: Ptr,
    ) -> Ptr;
    pub fn gdk_pixbuf_get_width(buf: Ptr) -> i32;
    pub fn gdk_pixbuf_save_to_buffer(
        buf: Ptr,
        out: *mut *mut u8,
        len: *mut usize,
        format: Str,
        error: Ptr,
        ...
    ) -> i32;
    pub fn gdk_pixbuf_get_height(buf: Ptr) -> i32;
    pub fn gdk_pixbuf_get_rowstride(buf: Ptr) -> i32;
    pub fn gdk_pixbuf_get_n_channels(buf: Ptr) -> i32;
    pub fn gdk_pixbuf_read_pixels(buf: Ptr) -> *const u8;
}
#[link(name = "libcairo.so.2", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    pub fn cairo_image_surface_create(fmt: i32, w: i32, h: i32) -> Ptr;
    pub fn cairo_image_surface_get_width(surface: Ptr) -> i32;
    pub fn cairo_image_surface_get_height(surface: Ptr) -> i32;
    pub fn cairo_image_surface_get_format(surface: Ptr) -> i32;
    pub fn cairo_surface_get_type(surface: Ptr) -> i32;
    pub fn cairo_surface_reference(surface: Ptr) -> Ptr;
    pub fn cairo_surface_destroy(surface: Ptr);
    pub fn cairo_surface_write_to_png(surface: Ptr, path: Str) -> i32;
    pub fn cairo_create(surface: Ptr) -> Ptr;
    pub fn cairo_destroy(cr: Ptr);
    pub fn cairo_save(cr: Ptr);
    pub fn cairo_restore(cr: Ptr);
    pub fn cairo_rectangle(cr: Ptr, x: f64, y: f64, width: f64, height: f64);
    pub fn cairo_translate(cr: Ptr, x: f64, y: f64);
    pub fn cairo_rotate(cr: Ptr, angle: f64);
    pub fn cairo_curve_to(cr: Ptr, x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64);
    pub fn cairo_scale(cr: Ptr, x: f64, y: f64);
    pub fn cairo_new_path(cr: Ptr);
    pub fn cairo_move_to(cr: Ptr, x: f64, y: f64);
    pub fn cairo_line_to(cr: Ptr, x: f64, y: f64);
    pub fn cairo_set_line_width(cr: Ptr, width: f64);
    pub fn cairo_set_line_cap(cr: Ptr, cap: i32);
    pub fn cairo_stroke(cr: Ptr);
    pub fn cairo_arc(cr: Ptr, x: f64, y: f64, r: f64, a: f64, b: f64);
    pub fn cairo_close_path(cr: Ptr);
    pub fn cairo_clip(cr: Ptr);
    pub fn cairo_set_source_rgba(cr: Ptr, r: f64, g: f64, b: f64, a: f64);
    pub fn cairo_paint_with_alpha(cr: Ptr, a: f64);
    pub fn cairo_push_group(cr: Ptr);
    pub fn cairo_pop_group_to_source(cr: Ptr);
    pub fn cairo_mask(cr: Ptr, pattern: Ptr);
    pub fn cairo_fill_preserve(cr: Ptr);
    pub fn cairo_fill(cr: Ptr);
    pub fn cairo_pattern_create_radial(x: f64, y: f64, r: f64, x1: f64, y1: f64, r1: f64) -> Ptr;
    pub fn cairo_pattern_create_linear(x: f64, y: f64, x1: f64, y1: f64) -> Ptr;
    pub fn cairo_pattern_add_color_stop_rgba(p: Ptr, offset: f64, r: f64, g: f64, b: f64, a: f64);
    pub fn cairo_set_source(cr: Ptr, source: Ptr);
    pub fn cairo_get_source(cr: Ptr) -> Ptr;
    pub fn cairo_pattern_get_surface(pattern: Ptr, surface: *mut Ptr) -> i32;
    pub fn cairo_pattern_get_matrix(pattern: Ptr, matrix: *mut [f64; 6]);
    pub fn cairo_set_source_surface(cr: Ptr, surface: Ptr, x: f64, y: f64);
    pub fn cairo_pattern_destroy(p: Ptr);
    pub fn cairo_region_create_rectangles(rects: *const Rect, count: i32) -> Ptr;
    pub fn cairo_region_destroy(r: Ptr);
}
#[link(
    name = "libpangocairo-1.0.so.0",
    kind = "dylib",
    modifiers = "+verbatim"
)]
unsafe extern "C" {
    pub fn pango_cairo_create_layout(cr: Ptr) -> Ptr;
    pub fn pango_cairo_show_layout(cr: Ptr, layout: Ptr);
}
#[link(name = "libpango-1.0.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    pub fn pango_font_description_from_string(s: Str) -> Ptr;
    pub fn pango_font_description_set_absolute_size(desc: Ptr, size: f64);
    pub fn pango_font_description_free(desc: Ptr);
    pub fn pango_layout_set_font_description(layout: Ptr, desc: Ptr);
    pub fn pango_layout_set_text(layout: Ptr, s: Str, len: i32);
    pub fn pango_layout_set_width(layout: Ptr, w: i32);
    pub fn pango_layout_set_alignment(layout: Ptr, alignment: i32);
    pub fn pango_layout_set_ellipsize(layout: Ptr, mode: i32);
    pub fn pango_layout_set_single_paragraph_mode(layout: Ptr, v: i32);
    pub fn pango_layout_get_pixel_size(layout: Ptr, w: *mut i32, h: *mut i32);
    pub fn pango_layout_get_cursor_pos(layout: Ptr, index: i32, strong: *mut Rect, weak: *mut Rect);
}
