use super::events::*;
use super::*;

// GApplication forwards the request to the instance launched by GNOME.
// Only this instance owns the Wayland surface anchored beneath the clock.
unsafe extern "C" fn command_line(application: Ptr, command: Ptr, data: Ptr) -> i32 {
    let mut argc = 0;
    let args = unsafe { g_application_command_line_get_arguments(command, &mut argc) };
    let request = if argc == 2 {
        unsafe { text(*args.add(1)) }
    } else {
        String::new()
    };
    unsafe { g_strfreev(args) };
    let running = STATE.with_borrow(|s| s.is_some());
    if Panel::parse(&request).is_some() || request == "close" {
        if !running {
            return 2;
        }
        with(|a| a.panel(Panel::parse(&request)));
        return 0;
    }
    if request == "wechat-status" {
        if !running {
            return 2;
        }
        with(|a| {
            for client in chat::CLIENTS {
                let w = a.chat.watch(client);
                let status = string(&format!(
                    "RippleBar {}  {}信号（本次运行）  图标变化={}  请求注意={}  角标更新={}  备用提示={}  系统允许横幅={}  灵动岛可见条件={}\n",
                    env!("CARGO_PKG_VERSION"),
                    client.name(),
                    w.icons,
                    w.alerts,
                    w.badges,
                    w.shown,
                    chat::banners_allowed(client),
                    a.ui.allowed
                ));
                unsafe {
                    g_application_command_line_print(command, c"%s".as_ptr(), status.as_ptr());
                }
            }
        });
        return 0;
    }
    if request == "preview" || request == "end-preview" {
        if !running {
            return 2;
        }
        with(|a| {
            a.press = None;
            a.ui.preview(request == "preview", now());
            a.refresh_sources();
            if a.pointer.is_some() {
                a.ui.pointer(true, now());
            }
            a.wake();
        });
        return 0;
    }
    if !running {
        unsafe { activate(application, data) };
    }
    0
}

unsafe fn activate(application: Ptr, data: Ptr) {
    // options lives until g_application_run() returns.
    let options = unsafe { *(data as *const Options) };
    unsafe {
        let window = gtk_application_window_new(application);
        let area = gtk_drawing_area_new();
        gtk_window_set_title(window, c"RippleBar".as_ptr());
        gtk_window_set_decorated(window, 0);
        gtk_window_set_resizable(window, 0);
        let surface = Preferences::default().surface();
        gtk_window_set_default_size(window, surface.width, surface.height);
        gtk_widget_set_focusable(window, 0);
        gtk_widget_set_focusable(area, 0);
        gtk_widget_add_css_class(window, c"island".as_ptr());
        let css = gtk_css_provider_new();
        gtk_css_provider_load_from_string(css,c"window.island, window.island > decoration { background: transparent; border: none; box-shadow: none; padding: 0; margin: 0; border-radius: 0; }".as_ptr());
        gtk_style_context_add_provider_for_display(gtk_widget_get_display(window), css, 800);
        g_object_unref(css);
        gtk_window_set_child(window, area);
        gtk_drawing_area_set_draw_func(area, paint, NIL, NIL);
        connect(area, c"resize", resize as *const (), NIL);

        let mouse = gtk_event_controller_motion_new();
        connect(mouse, c"enter", motion as *const (), NIL);
        connect(mouse, c"motion", motion as *const (), NIL);
        connect(mouse, c"leave", leave as *const (), NIL);
        gtk_widget_add_controller(area, mouse);
        desktop::install(area);
        crate::transfer::install(area);
        let gesture = gtk_gesture_drag_new();
        connect(gesture, c"drag-begin", begin as *const (), NIL);
        connect(gesture, c"drag-update", drag as *const (), NIL);
        connect(gesture, c"drag-end", end as *const (), NIL);
        connect(gesture, c"cancel", cancel as *const (), NIL);
        gtk_widget_add_controller(area, gesture);
        connect(window, c"realize", realized as *const (), NIL);
        connect(window, c"map", realized as *const (), NIL);
        connect(
            gtk_settings_get_default(),
            c"notify::gtk-enable-animations",
            animation_changed as *const (),
            NIL,
        );
        let conn = g_application_get_dbus_connection(application);
        let mut ui = Ui::default();
        let middle = gtk_gesture_click_new();
        gtk_gesture_single_set_button(middle, 2);
        connect(middle, c"pressed", middle_click as *const (), NIL);
        gtk_widget_add_controller(area, middle);
        let click = gtk_gesture_click_new();
        gtk_gesture_single_set_button(click, 3);
        connect(click, c"pressed", secondary_click as *const (), NIL);
        gtk_widget_add_controller(area, click);
        if options.standalone {
            ui.allowed = true;
            ui.preview(true, now());
        } else if conn.is_null() {
            eprintln!("Island: no session bus");
            g_application_quit(application);
            return;
        } else {
            bus::start(conn);
            g_timeout_add(5000, check_bridge, application);
        }
        STATE.replace(Some(App {
            ui,
            chat: chat::Inbox::default(),
            chat_timer: 0,
            window,
            area,
            tools: Tools::default(),
            monitor_timer: 0,
            usage_timer: 0,
            glow_timer: 0,
            wake_timer: Default::default(),
            conn,
            options,
            media: Media::default(),
            mode: Mode::Hidden,
            surface,
            region: regions::InputRegion::default(),
            spectrum: Default::default(),
            audio_blocked: false,
            sent_light: None,
            native_chat: None,
            cover: Covers::new(options.online),
            icon: None,
            press: None,
            last_track: None,
            ack: None,
            indicator_timer: 0,
            guide_origin: None,
            indicator_ack: None,
            pointer: None,
            ticking: false,
            connected: false,
            header: None,
            animate: animations(),
        }));
        gtk_widget_set_visible(window, 1);
        with(|a| {
            // GTK may have installed its initial decoration mask during map.
            a.region.invalidate();
            a.start_desktop();
            a.wake();
        });
        g_unix_signal_add(2, stop, application);
        g_unix_signal_add(15, stop, application);
    }
}

const HANDLES_COMMAND_LINE: i32 = 1 << 3;

unsafe fn run_application(application: Ptr, options: &Options) -> i32 {
    connect(
        application,
        c"command-line",
        command_line as *const (),
        std::ptr::from_ref(options).cast_mut().cast(),
    );
    let verb = if let Some(tool) = options.tool {
        tool
    } else if options.wechat_status {
        c"wechat-status"
    } else if options.demo {
        c"preview"
    } else if options.end_demo {
        c"end-preview"
    } else {
        c"run"
    };
    let mut argv = [c"island".as_ptr(), verb.as_ptr(), std::ptr::null()];
    let status = unsafe { g_application_run(application, 2, argv.as_mut_ptr().cast()) };
    with(|app| app.stop_redraw_timers());
    STATE.replace(None);
    unsafe { g_object_unref(application) };
    status
}

#[test]
fn preview_request_does_not_open_an_unmanaged_window() {
    unsafe extern "C" {
        fn g_application_new(id: Str, flags: i32) -> Ptr;
    }
    // A local GApplication exercises actual argument marshalling without a display.
    let options = Options {
        tool: None,
        demo: true,
        end_demo: false,
        standalone: false,
        wechat_status: false,
        online: false,
        glow: 0.6,
    };
    let app = unsafe { g_application_new(std::ptr::null(), HANDLES_COMMAND_LINE) };
    assert_eq!(unsafe { run_application(app, &options) }, 2);
}

pub fn launch(options: Options) -> Result<(), String> {
    unsafe {
        let id = if options.standalone {
            c"io.github.island.Notch.Demo"
        } else {
            c"io.github.island.Notch"
        };
        let application = gtk_application_new(id.as_ptr(), HANDLES_COMMAND_LINE);
        let status = run_application(application, &options);
        if status == 0 {
            Ok(())
        } else if options.demo
            || options.end_demo
            || options.wechat_status
            || options.tool.is_some()
        {
            Err(
                "无法连接新版灵动岛。请启用或更新 island@local。独立预览请使用 --standalone-demo。"
                    .into(),
            )
        } else {
            Err(format!("GTK exited with {status}"))
        }
    }
}
