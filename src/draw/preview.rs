//! Offline motion studies. Only the GNOME panel, wallpaper and pointer are
//! simulated here. The notch runs the same state machine and renderer as GTK.
use super::*;
use std::{fs, io};

const BAR: f64 = 30.;
const H: f64 = 278.;
const FRAMES: usize = 90;
const SCALE: f64 = 1.5;
const SPEED: f64 = 25.;

pub(super) fn files_demo(tools: &mut Tools) {
    let s = &mut tools.shelf;
    s.paths = [
        ("项目简报", "pdf"),
        ("暮色", "png"),
        ("预算", "xlsx"),
        ("素材包", "zip"),
    ]
    .map(|(name, ext)| format!("{}.{ext}", tr(name)).into())
    .to_vec();
    s.selected = s.paths[..2].to_vec();
    s.sizes = s
        .paths
        .iter()
        .cloned()
        .zip([1_200_000, 3_600_000, 250_000, 54_000_000].map(Some))
        .collect();
    if let Some(art) = Art::decode(include_bytes!("demo/coast.svg")) {
        tools.hub.thumb.insert(s.paths[1].clone(), art);
    }
}

// All sample views are silent. The lyric timestamps only exercise the text renderer.
pub(super) fn music_demo(h: &mut crate::hub::Hub, scene: &str, t: &Track) {
    use crate::hub::{Entry, parse_lrc};
    h.source_count = 3;
    h.source_name = "Rhythmbox".into();
    h.manual_source = true;
    if scene == "music-lyrics" {
        h.lyrics_on = true;
        h.song = t.title.clone();
        h.lyrics = parse_lrc(&format!(
            "[01:29.00]<01:29.00>{}   <01:31.50>{}<01:35.00>\n[01:36.00]{}",
            tr("沿着海岸线"),
            tr("海风掠过窗台"),
            tr("远处的灯")
        ));
    }
    h.media.entries = vec![
        Entry {
            starred: true,
            ..Entry::new(&t.owner, &t.title, &h.source_name, 0)
        },
        Entry::new("radio", tr("沿着海岸线"), "Firefox", 0),
        Entry::new("stream", tr("海风掠过窗台"), "VLC", 0),
    ];
}

/// A single offline frame for the preferences window. No D-Bus or user data.
pub fn appearance(args: &[String]) -> Result<(), String> {
    use crate::hub::{Accent, Theme};
    use std::io::Write;
    let [
        scene,
        theme,
        scale,
        radius,
        opacity,
        glow,
        accent,
        language,
        extra @ ..,
    ] = args
    else {
        return Err(
            "Expected scene, theme, scale, radius, opacity, glow, accent and language".into(),
        );
    };
    let number = |s: &str, min, max| {
        s.parse::<f64>()
            .ok()
            .filter(|n| n.is_finite() && (min..=max).contains(n))
            .ok_or_else(|| "Invalid preview value".to_owned())
    };
    crate::i18n::select(language);
    let mut tools = Tools::default();
    tools.hub.style.theme = Theme::parse(theme);
    tools.hub.style.accent = Accent::parse(accent);
    tools.hub.style.liquid_tone = extra.first().cloned().unwrap_or_else(|| "mist".into());
    tools.hub.style.spectrum_style = extra.get(1).cloned().unwrap_or_else(|| "bars".into());
    tools.hub.style.spectrum_enabled = scene == "spectrum"
        || (matches!(scene.as_str(), "duet" | "player" | "music-lyrics")
            && extra.get(2).is_some_and(|v| v == "on"));
    if tools.hub.style.spectrum_enabled {
        tools.hub.style.spectrum = Some(crate::spectrum::demo(1.));
    }
    if scene == "launcher" {
        let examples: [(&str, &[u8]); 6] = [
            ("文件", include_bytes!("demo/files.svg")),
            ("浏览器", include_bytes!("demo/web.svg")),
            ("音乐", include_bytes!("demo/music.svg")),
            ("相册", include_bytes!("demo/photos.svg")),
            ("便笺", include_bytes!("demo/notes.svg")),
            ("日历", include_bytes!("demo/calendar.svg")),
        ];
        for (i, (name, image)) in examples.into_iter().enumerate() {
            tools.launcher.add(
                NIL,
                &format!("example{i}.desktop"),
                &format!("{}\n", tr(name)),
            );
            if let Some(entry) = tools.launcher.entries.last_mut() {
                entry.icon = Art::decode(image);
            }
        }
    }
    tools.hub.focus.started = matches!(scene.as_str(), "duet" | "duet-files" | "compact-duet");
    tools.hub.focus.running = tools.hub.focus.started;
    tools.hub.focus.seconds = 1094;
    tools.hub.focus.total = 4320;
    let mut track = Track::demo();
    track.title = tr("落日航线").into();
    track.artist = tr("南岸").into();
    if matches!(scene.as_str(), "music-lyrics" | "music-sources") {
        track.title = tr("远处的灯").to_owned();
        music_demo(&mut tools.hub, scene, &track);
    }
    let mode = match scene.as_str() {
        "files" | "duet-files" | "files-filter" | "files-drop" | "files-documents" => {
            files_demo(&mut tools);
            tools.shelf.filter_menu = scene == "files-filter";
            tools.shelf.dragging = scene == "files-drop";
            tools.shelf.incoming = tools.shelf.dragging.then_some(3);
            if scene == "files-documents" {
                tools.shelf.set_filter(crate::tools::Filter::Document);
                tools.shelf.toggle_all();
            }
            Mode::Panel(Panel::Files)
        }
        "music-lyrics" => Mode::Expanded,
        "music-sources" => Mode::Panel(Panel::Music),
        "duet" | "player" | "spectrum" => Mode::Expanded,
        "launcher" => Mode::Panel(Panel::Launcher),
        "inbox" | "inbox-later" | "inbox-group" | "inbox-edit" => {
            inbox::demo(&mut tools.hub, scene);
            Mode::Panel(Panel::Inbox)
        }
        "more" => {
            tools.hub.toggle_more(Panel::Dashboard);
            Mode::Panel(Panel::Dashboard)
        }
        "dashboard" | "duet-dashboard" | "dashboard-next" | "dashboard-summary"
        | "dashboard-drag" => {
            dashboard::demo(&mut tools);
            tools.hub.style.duet = scene == "duet-dashboard";
            tools.hub.weather.fahrenheit = extra.get(3).is_some_and(|v| v == "f");
            if let Some(smart) = extra.get(4) {
                tools.hub.dashboard.configure(smart == "on", |_, default| {
                    extra
                        .get(4 + default as usize)
                        .and_then(|v| v.parse::<u8>().ok())
                        .map_or(default, f64::from)
                });
            }
            tools.hub.dashboard.set_layout(
                extra.get(12).map_or("auto", String::as_str),
                extra.get(13).map_or("auto", String::as_str),
            );
            tools.hub.dashboard.page = usize::from(scene == "dashboard-next");
            if scene == "dashboard-drag" {
                let board = tools.dashboard();
                if let [first, _, ..] = board.visible() {
                    let (x, y, w, h) = board.rect(0);
                    tools.begin_card(*first, x + w / 2., y + h / 2.);
                    let (x, y, w, h) = board.rect(1);
                    tools.drag_card(Some((x + w * 0.55, y + h * 0.70)), 90., 1.);
                }
            }
            if scene == "dashboard-summary" {
                Mode::Live(Panel::Dashboard)
            } else {
                Mode::Panel(Panel::Dashboard)
            }
        }
        "weather" | "weather-hourly" | "weather-details" => {
            weather::demo(&mut tools.hub, false);
            tools.hub.weather_cities = 3;
            tools.hub.weather.page = match scene.as_str() {
                "weather-hourly" => 1,
                "weather-details" => 5,
                _ => 0,
            };
            tools.hub.weather.fahrenheit = extra.get(3).is_some_and(|v| v == "f");
            Mode::Panel(Panel::Weather)
        }
        "notice" => Mode::Notice,
        "compact" | "inline" | "compact-duet" => Mode::Compact,
        "focus" => Mode::Panel(Panel::Focus),
        _ => return Err("Invalid preview scene".into()),
    };
    tools.sync_dashboard_sources(matches!(mode, Mode::Expanded | Mode::Compact));
    let mut shape = tools.hub.presented_shape(
        mode,
        tools
            .hub
            .layout(mode, matches!(mode, Mode::Expanded | Mode::Compact)),
    );
    shape.radius = number(radius, 8., 40.)?;
    shape.scale = number(scale, 0.85, 1.6)?;
    let art = Art::demo();
    let notice = Notice::demo();
    let view = View {
        pulse: None,
        mode,
        tools: &tools,
        opacity: number(opacity, 0.65, 1.)?,
        shape,
        track: matches!(
            mode,
            Mode::Compact | Mode::Expanded | Mode::Panel(Panel::Music)
        )
        .then_some(&track),
        cover: art.as_ref(),
        notice: (mode == Mode::Notice).then_some(&notice),
        chat_badge: None,
        indicator: None,
        icon: None,
        time: 1.,
        animate: false,
        drag: None,
        volume_drag: None,
        glow: number(glow, 0., 1.)?,
        hot: None,
    };
    const W: i32 = 832;
    const H: i32 = 448;
    unsafe {
        let surface = cairo_image_surface_create(0, W, H);
        let cr = cairo_create(surface);
        let c = Canvas(cr, false);
        c.gradient(
            (0., 0.),
            (832., 448.),
            &[
                (0., (0.15, 0.08, 0.24), 1.),
                (0.56, (0.37, 0.09, 0.29), 1.),
                (1., (0.84, 0.26, 0.16), 1.),
            ],
        );
        cairo_paint_with_alpha(cr, 1.);
        c.color(WHITE, 0.06);
        c.polygon(&[(0., 158.), (442., 448.), (254., 448.)]);
        c.color((0., 0., 0.), 0.21);
        c.polygon(&[(488., 0.), (832., 232.), (832., 0.)]);
        if let Some(coast) = Art::album(include_bytes!("demo/coast.svg")) {
            c.cover(&coast, (0., 42., 832., 406.), 0., 0.5);
        }
        c.color((0., 0., 0.), 1.);
        c.fill_box(0., 0., 832., 42., 0.);
        c.color(WHITE, 1.);
        c.centered("11:08", 416., 20., 160., 20., true);
        c.pill(20., 17., 26., 8.);
        c.pill(789., 16., 23., 11.);
        cairo_translate(cr, 0., 42.);
        if scene == "inline" {
            view.art_tile(&c, &track, 341., -32., 22.);
            c.color(view.accent(super::player::JADE), 1.);
            c.waveform(470., -21., 1., true);
            c.pill(381., -2., 26., 2.);
        } else {
            view.draw_projected(cr, Surface::MAX.project(shape));
        }
        let buf = gdk_pixbuf_get_from_surface(surface, 0, 0, W, H);
        cairo_destroy(cr);
        cairo_surface_destroy(surface);
        if buf.is_null() {
            return Err("Preview unavailable".into());
        }
        let mut data = std::ptr::null_mut();
        let mut len = 0;
        let ok = gdk_pixbuf_save_to_buffer(
            buf,
            &mut data,
            &mut len,
            c"png".as_ptr(),
            NIL,
            std::ptr::null::<i8>(),
        );
        g_object_unref(buf);
        if ok == 0 {
            return Err("Preview encoding failed".into());
        }
        let result = io::stdout().write_all(std::slice::from_raw_parts(data, len));
        g_free(data.cast());
        result.map_err(|e| e.to_string())
    }
}

fn pointer(t: f64) -> (f64, f64) {
    let ease = |x: f64| {
        let n = x.clamp(0., 1.);
        n * n * (3. - 2. * n)
    };
    let intro = ease((t - 0.08) / 0.47);
    let player = ease((t - 1.52) / 0.59);
    let exit = ease((t - 2.26) / 0.37);
    let x = CX + 21. + 145. * (1. - intro) - 146. * player - 112. * exit;
    let y = 14. + 166. * (1. - intro) + 159. * player + 81. * exit;
    (x, y)
}

fn chrome(c: &Canvas, ui: &Ui, mode: Mode, t: f64, label: &str) {
    c.color((0.21, 0.035, 0.138), 1.);
    unsafe {
        cairo_paint_with_alpha(c.0, 1.);
    }
    c.glow(434., 237., 400., (0.95, 0.27, 0.22), 0.40);
    c.glow(78., 156., 300., (0.54, 0.18, 0.72), 0.35);
    c.color((0.06, 0.002, 0.04), 0.38);
    c.polygon(&[(331., 0.), (512., 0.), (512., 153.)]);
    c.color((0.8, 0.36, 0.45), 0.15);
    c.polygon(&[(311., 0.), (512., 0.), (512., 112.)]);
    c.color((0.04, 0., 0.05), 0.20);
    c.polygon(&[(0., 94.), (210., H), (0., H)]);
    c.color((0.7, 0.17, 0.46), 0.15);
    c.polygon(&[(0., 158.), (257., H), (0., H)]);
    c.color((0., 0., 0.), 1.);
    c.polygon(&[(0., 0.), (512., 0.), (512., BAR), (0., BAR)]);
    c.color(WHITE, 0.98);
    c.pill(15., 12., 18., 6.);
    c.color(WHITE, 0.46);
    c.pill(37., 12., 6., 6.);
    c.color(WHITE, 0.98);
    c.round(476., 10., 17., 10., 2.);
    c.fill();
    c.pill(494., 13., 1.5, 4.);
    c.polygon(&[
        (455., 13.),
        (458., 13.),
        (462., 10.),
        (462., 20.),
        (458., 17.),
        (455., 17.),
    ]);
    unsafe {
        cairo_set_line_width(c.0, 1.4);
        for r in [3., 5.5] {
            cairo_arc(c.0, 462., 15., r, -0.8, 0.8);
            cairo_stroke(c.0);
        }
        for r in [4.5, 8.] {
            cairo_arc(c.0, 440., 19., r, PI * 1.26, PI * 1.74);
            cairo_stroke(c.0);
        }
    }
    c.pill(438.6, 17.5, 2.8, 2.8);
    if ui.clock.active() {
        c.color(WHITE, 0.105);
        c.pill(CX - 83., 1., 166., 27.);
    }
    c.color(WHITE, 1.);
    let time = format!("12月25日  11:08:{:02}", 34 + t.floor() as u32);
    c.text(&time, CX - 57., 14., 146., 13., true);
    if mode == Mode::Compact && ui.prefs.inline {
        thread_local! {static COVER:Option<Art>=Art::demo();}
        c.glow(CX - 81., 14., 21., AMBER, 0.23);
        COVER.with(|art| {
            if let Some(a) = art {
                c.cover(a, (CX - 90., 6., 18., 18.), 4., 0.81);
            } else {
                c.picture(None, CX - 90., 6., 18., Picture::Sunset);
            }
        });
        c.color(super::player::JADE, 1.);
        if let Some(track) = ui.track(t).filter(|t| t.length > 0.) {
            c.pill(CX - 57., 28., 115. * track.elapsed(t) / track.length, 2.);
        }
        unsafe {
            cairo_save(c.0);
            cairo_translate(c.0, CX + 72., 15.);
            cairo_scale(c.0, 0.8, 0.8);
            c.waveform(0., 0., t, true);
            cairo_restore(c.0);
        }
    }
    if let Some(p) = ui.clock.pulse {
        let color = match p.effect {
            Effect::Sparks => AMBER,
            Effect::Jelly => (1., 0.4, 0.82),
            Effect::Aurora => (0.4, 1., 0.75),
            _ => (0.35, 0.88, 1.),
        };
        unsafe {
            cairo_save(c.0);
            c.round(CX - 105., 0., 210., BAR, 0.);
            cairo_clip(c.0);
            for i in 0..3 {
                let u = (t - p.start - 0.075 * i as f64) / 0.42;
                if !(0. ..1.).contains(&u) {
                    continue;
                }
                let d = 1. - (1. - u).powi(2);
                c.color(color, 0.63 * (1. - d));
                cairo_save(c.0);
                cairo_translate(c.0, CX + p.x, 15.);
                cairo_scale(c.0, 1., 0.6);
                cairo_set_line_width(c.0, 1. + 3. * d);
                cairo_arc(c.0, 0., 0., 2. + 128. * d, 0., PI * 2.);
                cairo_stroke(c.0);
                cairo_restore(c.0);
            }
            cairo_restore(c.0);
        }
    }
    c.color(WHITE, 0.78);
    c.text(label, 16., H - 17., 250., 11., true);
}

fn cursor(c: &Canvas, t: f64) {
    let (x, y) = pointer(t);
    unsafe {
        cairo_save(c.0);
        cairo_translate(c.0, x, y);
        for (scale, col) in [(1., WHITE), (0.75, (0.02, 0.02, 0.03))] {
            c.color(col, 1.);
            if scale < 1. {
                cairo_translate(c.0, 1.5, 2.8);
            }
            cairo_scale(c.0, scale, scale);
            c.polygon(&[
                (0., 0.),
                (0., 18.),
                (4.1, 14.),
                (7.2, 21.),
                (10.8, 19.4),
                (7.5, 12.6),
                (13.6, 12.5),
            ]);
        }
        cairo_restore(c.0);
    }
}

pub fn render(dir: &Path, glow: f64) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let demo = Art::demo();
    for (key, effect, inline, label) in [
        ("ripple", Effect::Ripple, true, "A   /   水波涟漪"),
        ("aurora", Effect::Aurora, true, "A   /   极光流动"),
        ("sparks", Effect::Sparks, true, "A   /   星尘迸发"),
        ("jelly", Effect::Jelly, true, "A   /   弹性果冻"),
        (
            "stacked",
            Effect::Ripple,
            false,
            "B   /   双行融合  ·  水波涟漪",
        ),
        ("fusion", Effect::None, false, ""),
        ("panels", Effect::None, false, ""),
    ] {
        let mut tools = Tools::default();
        let sub = dir.join(key);
        fs::create_dir_all(&sub)?;
        let mut ui = Ui {
            allowed: true,
            ..Ui::default()
        };
        ui.prefs.inline = inline;
        ui.prefs.effect = effect;
        let frames = match key {
            "fusion" => {
                ui.preview(true, 0.);
                ui.motion.profile = MotionProfile::Soft;
                ui.motion.speed = 0.55;
                tools.hub.style.profile = ui.motion.profile;
                tools.hub.style.speed = ui.motion.speed;
                170
            }
            "panels" => {
                dashboard::demo(&mut tools);
                files_demo(&mut tools);
                tools.hub.style.duet = false;
                tools.hub.style.speed = 0.65;
                ui.motion.speed = tools.hub.style.speed;
                tools.sync_dashboard_sources(false);
                ui.panel = Some(Panel::Dashboard);
                144
            }
            _ => {
                ui.preview(true, 0.);
                FRAMES
            }
        };
        if matches!(key, "fusion" | "panels") {
            ui.update_view(0., false, Some(&tools.hub));
        } else {
            ui.update(0., false);
        }
        for i in 0..frames {
            let t = i as f64 / SPEED;
            match key {
                "fusion" => match i {
                    12 | 140 => ui.toggle_pin(t),
                    37 => {
                        tools.hub.focus.started = true;
                        tools.hub.focus.running = true;
                        tools.hub.focus.seconds = 1094;
                    }
                    65 => ui.notice = Some(Notice::demo()),
                    92 => ui.notice = None,
                    116 => tools.hub.focus.reset(),
                    _ => {}
                },
                "panels" => match i {
                    20 => tools.hub.dashboard.set_layout("grid", "auto"),
                    40 => tools.hub.dashboard.page = 1,
                    61 | 85 | 109 => {
                        tools.hub.style.direction = if i == 109 { -1. } else { 1. };
                        ui.panel = Some(match i {
                            61 => Panel::Files,
                            85 => Panel::Weather,
                            _ => {
                                tools.hub.dashboard.set_layout("auto", "auto");
                                tools.hub.dashboard.page = 0;
                                Panel::Dashboard
                            }
                        });
                    }
                    _ => {}
                },
                _ => match i {
                    16 => ui.clock_hover(true, pointer(t).0 - CX, t, true),
                    42 => {
                        ui.clock_hover(false, 0., t, true);
                        ui.pointer(true, t);
                    }
                    63 => ui.pointer(false, t),
                    _ => {}
                },
            };
            let mode = ui.update_view(t, true, Some(&tools.hub)).0;
            tools.update_panel_motion(mode, t, true);
            let path = sub.join(format!("{i:03}.png"));
            unsafe {
                let surface = cairo_image_surface_create(
                    0,
                    (WIDTH as f64 * SCALE) as i32,
                    (H * SCALE) as i32,
                );
                let ctx = cairo_create(surface);
                cairo_scale(ctx, SCALE, SCALE);
                let c = Canvas(ctx, false);
                chrome(&c, &ui, mode, t, label);
                cairo_save(ctx);
                cairo_translate(ctx, 0., BAR);
                View {
                    mode,
                    tools: &tools,
                    opacity: 1.,
                    shape: ui.motion.shape,
                    track: ui.track(t),
                    cover: demo.as_ref(),
                    notice: ui.notice.as_ref(),
                    chat_badge: None,
                    indicator: None,
                    icon: None,
                    time: t,
                    animate: true,
                    drag: None,
                    volume_drag: None,
                    glow,
                    hot: None,
                    pulse: ui.clock.pulse,
                }
                .draw(ctx);
                cairo_restore(ctx);
                if !matches!(key, "fusion" | "panels") {
                    cursor(&c, t);
                }
                let status =
                    cairo_surface_write_to_png(surface, string(&path.to_string_lossy()).as_ptr());
                cairo_destroy(ctx);
                cairo_surface_destroy(surface);
                if status != 0 {
                    return Err(io::Error::other(format!(
                        "Failed to write {}",
                        path.display()
                    )));
                }
            }
        }
    }
    Ok(())
}
