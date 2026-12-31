// Included inside a temporary copy of draw::preview by render.sh.
use std::io::Write;

#[repr(C)]
struct SvgBox {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[link(name = "librsvg-2.so.2", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn rsvg_handle_new_from_file(name: Str, error: Ptr) -> Ptr;
    fn rsvg_handle_render_document(
        handle: Ptr,
        cr: Ptr,
        viewport: *const SvgBox,
        error: Ptr,
    ) -> i32;
    fn cairo_image_surface_get_data(surface: Ptr) -> *const u8;
    fn cairo_surface_flush(surface: Ptr);
    fn cairo_surface_status(surface: Ptr) -> i32;
}

const SKY: Rgb = (0.46, 0.87, 1.);
const NAVY: Rgb = (0.030, 0.046, 0.096);
const STILLS: &[usize] = &[
    0, 12, 34, 77, 98, 122, 159, 191, 218, 259, 285, 319, 354, 382, 403, 428, 445, 472, 487, 504,
    522, 555, 583, 615, 650,
];

fn ease(f: f64, from: f64, to: f64) -> f64 {
    let u = ((f - from) / (to - from)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn tween(x: f64, y: f64, t: f64) -> f64 {
    x + (y - x) * t
}

fn label(c: &Canvas, text: &str, x: f64, y: f64, size: f64, weight: bool, col: Rgb, alpha: f64) {
    unsafe {
        let layout = pango_cairo_create_layout(c.0);
        let font = pango_font_description_from_string(
            if weight { c"Sans Bold" } else { c"Sans" }.as_ptr(),
        );
        pango_font_description_set_absolute_size(font, size * 1024.);
        pango_layout_set_font_description(layout, font);
        pango_font_description_free(font);
        pango_layout_set_text(layout, string(text).as_ptr(), -1);
        let (mut w, mut h) = (0, 0);
        pango_layout_get_pixel_size(layout, &mut w, &mut h);
        c.color(col, alpha);
        cairo_move_to(
            c.0,
            (x - w as f64 / 2.).round(),
            (y - h as f64 / 2.).round(),
        );
        pango_cairo_show_layout(c.0, layout);
        g_object_unref(layout);
    }
}
fn mark(c: &Canvas, svg: Ptr, x: f64, y: f64, size: f64) {
    let rect = SvgBox {
        x,
        y,
        width: size,
        height: size,
    };
    unsafe {
        assert_ne!(rsvg_handle_render_document(svg, c.0, &rect, NIL), 0);
    }
}
fn backdrop(c: &Canvas, f: f64) {
    c.color(NAVY, 1.);
    unsafe {
        cairo_paint_with_alpha(c.0, 1.);
    }
    c.glow(260. + f * 0.4, 40., 1260., (0.05, 0.34, 0.57), 0.34);
    c.glow(1710., 835. - f * 0.5, 1180., (0.58, 0.13, 0.51), 0.22);
    for i in 0..4 {
        unsafe {
            cairo_new_path(c.0);
            c.color(SKY, 0.08 - i as f64 * 0.012);
            cairo_set_line_width(c.0, 1.5);
            cairo_arc(
                c.0,
                960.,
                180.,
                825. + i as f64 * 102. + 24. * (f / 110.).sin(),
                0.,
                2. * PI,
            );
            cairo_stroke(c.0);
        }
    }
}
fn caption(c: &Canvas, en: &str, zh: &str, frame: f64) {
    let a = ease(frame, 0., 8.);
    label(c, en, 960., 881. + (1. - a) * 22., 74., true, WHITE, a);
    label(c, zh, 960., 978. + (1. - a) * 15., 58., false, SKY, a);
}

fn point(c: &Canvas, x: f64, y: f64, k: f64, alpha: f64) {
    if alpha <= 0. {
        return;
    }
    unsafe {
        cairo_save(c.0);
        cairo_translate(c.0, x, y);
        cairo_scale(c.0, k, k);
        cairo_push_group(c.0);
        let (px, py) = pointer(0.);
        cairo_translate(c.0, -px, -py);
        cursor(c, 0.);
        cairo_pop_group_to_source(c.0);
        cairo_paint_with_alpha(c.0, alpha);
        cairo_restore(c.0);
    }
}

fn preview_ui(effect: Effect, frame: usize, start: usize) -> Ui {
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    ui.prefs.inline = true;
    ui.prefs.effect = effect;
    ui.preview(true, 0.);
    ui.update(0., false);
    for n in start..=frame {
        let t = n as f64 / 30.;
        if n == start {
            ui.clock_hover(true, 21., t, true);
        }
        ui.update(t, true);
    }
    ui
}

struct Scene {
    ui: Ui,
    tools: Tools,
    mode: Mode,
    time: f64,
    hot: Option<Hit>,
}
impl Scene {
    fn draw(&self, c: &Canvas, icon: Option<&Art>) {
        self.draw_with_tint(c, icon, None);
    }
    fn draw_with_tint(&self, c: &Canvas, icon: Option<&Art>, tint: Option<Rgb>) {
        chrome(c, &self.ui, self.mode, self.time, "");
        if let Some(color) = tint {
            c.color(color, 0.48);
            c.polygon(&[(0., BAR), (512., BAR), (512., H), (0., H)]);
        }
        unsafe {
            cairo_save(c.0);
            cairo_translate(c.0, 0., BAR);
        }
        View {
            mode: self.mode,
            tools: &self.tools,
            opacity: 1.,
            shape: self.ui.motion.shape,
            track: self.ui.track(self.time),
            cover: None,
            notice: self.ui.notice.as_ref(),
            chat_badge: None,
            indicator: self.ui.indicator.as_ref(),
            icon,
            time: self.time,
            animate: true,
            drag: None,
            volume_drag: None,
            glow: 0.60,
            hot: self.hot,
            pulse: self.ui.clock.pulse,
        }
        .draw(c.0);
        unsafe {
            cairo_restore(c.0);
        }
    }
    fn plain(mode: Mode, f: f64) -> Self {
        let mut ui = Ui {
            allowed: true,
            ..Ui::default()
        };
        ui.motion.shape = Shape::for_mode(mode);
        Self {
            ui,
            tools: Tools::default(),
            mode,
            time: f / 30.,
            hot: None,
        }
    }
}

fn screen(c: &Canvas, cx: f64, y: f64, scale: f64, height: f64, paint: impl FnOnce(&Canvas)) {
    unsafe {
        let left = cx - CX * scale;
        let w = 512. * scale;
        c.color((0., 0., 0.), 0.28);
        c.round(left - 3., y + 13., w + 6., height + 5., 37.);
        c.fill();
        c.color((0.60, 0.76, 0.91), 0.35);
        c.round(left - 2., y - 2., w + 4., height + 4., 34.);
        c.fill();
        cairo_save(c.0);
        c.round(left, y, w, height, 32.);
        cairo_clip(c.0);
        cairo_translate(c.0, left, y);
        cairo_scale(c.0, scale, scale);
        paint(c);
        cairo_restore(c.0);
    }
}

fn player(c: &Canvas, frame: usize, icon: Option<&Art>) {
    let f = frame as f64;
    let mut ui = preview_ui(Effect::Ripple, frame.min(90), 29);
    let mut mode = if frame < 29 {
        Mode::Compact
    } else {
        Mode::Expanded
    };
    let mut hot = None;
    let click = ease(f, 107., 114.) - ease(f, 114., 122.);
    let t = f / 30.;
    if frame >= 114 {
        let track = ui.demo.as_mut().unwrap();
        track.title = "星河夜航".into();
        track.sampled = 114. / 30.;
        track.position = 0.;
    }
    if (102..133).contains(&frame) {
        hot = Some(Hit::Next);
    }
    if (180..246).contains(&frame) {
        ui.notice = Some(Notice::chat(Client::Wechat));
        ui.clock = ClockHover::default();
        mode = Mode::Notice;
        for n in 180..=frame {
            ui.motion.advance(Mode::Notice, n as f64 / 30., true);
        }
    } else if frame >= 246 {
        ui.motion.shape = Shape::for_mode(Mode::Notice);
        for n in 246..=frame {
            ui.motion.advance(Mode::Expanded, n as f64 / 30., true);
        }
    }
    let zoom =
        2.68 + 0.15 * ease(f, 0., 69.) + 0.12 * ease(f, 92., 132.) - 0.23 * ease(f, 173., 205.);
    screen(c, 960., 139., zoom, zoom * 226., |c| {
        let scene = Scene {
            ui,
            tools: Tools::default(),
            mode,
            time: t,
            hot,
        };
        scene.draw(c, if mode == Mode::Notice { icon } else { None });
        let first = ease(f, 4., 24.);
        let seek = ease(f, 72., 107.);
        let x = 394. - 117. * first + 43. * seek + 18. * (PI * seek).sin();
        let y = 177. - 163. * first + 150. * seek;
        if (114..130).contains(&frame) {
            let u = (f - 114.) / 16.;
            c.color(WHITE, 0.9 * (1. - u));
            unsafe {
                cairo_arc(c.0, x, y, 6. + 21. * u, 0., 2. * PI);
                cairo_set_line_width(c.0, 1.7);
                cairo_stroke(c.0);
            }
        }
        point(c, x, y, 1. - 0.17 * click, 1. - ease(f, 125., 138.));
    });
    if f < 90. {
        caption(
            c,
            "Hover over the clock.",
            "鼠标移到时钟，播放器随水波展开",
            f,
        );
    } else if f < 180. {
        caption(
            c,
            "Skip a track. Stay in your window.",
            "不用切换窗口，直接切歌",
            f - 90.,
        );
    } else {
        caption(
            c,
            "A message comes in. Music stays on.",
            "微信提醒短暂出现，音乐继续播放",
            f - 180.,
        );
    }
}

fn pdf(c: &Canvas, x: f64, y: f64, size: f64, a: f64) {
    if a <= 0. {
        return;
    }
    c.color((0.98, 0.97, 0.98), a);
    c.round(
        x - size * 0.43,
        y - size * 0.5,
        size * 0.86,
        size,
        size * 0.1,
    );
    c.fill();
    c.color((0.90, 0.28, 0.23), a);
    c.round(
        x - size * 0.50,
        y - size * 0.14,
        size * 0.87,
        size * 0.41,
        size * 0.05,
    );
    c.fill();
    label(
        c,
        "PDF",
        x - size * 0.065,
        y + size * 0.06,
        size * 0.29,
        true,
        WHITE,
        a,
    );
}

fn files(c: &Canvas, f: f64) {
    let s = 1.66;
    let y = 224.;
    let src = (535. - 137. * s, y + 258. * s);
    let slot = (535. - 44. * s, y + 116. * s);
    let dest = (1385. + 39. * s, y + 166. * s);
    for (i, cx) in [535., 1403.].into_iter().enumerate() {
        screen(c, cx, y, s, 517., |c| {
            let mut scene = Scene::plain(
                if i == 0 {
                    Mode::Panel(Panel::Files)
                } else {
                    Mode::Hidden
                },
                f + 270.,
            );
            scene.tools.shelf.paths.push("Notes.txt".into());
            if f >= 41. {
                scene.tools.shelf.paths.push("Trip.pdf".into());
            }
            scene.tools.shelf.dragging = (33. ..41.).contains(&f);
            scene.draw(c, None);
        });
        c.color((0.7, 0.81, 1.), 0.25);
        c.pill(cx - 55., y + 536., 110., 9.);
    }
    pdf(c, src.0, src.1, 72., 1.);
    label(c, "Trip.pdf", src.0, src.1 + 59., 30., true, WHITE, 1.);
    let a = ease(f, 7., 41.);
    let b = ease(f, 57., 95.);
    let x = tween(tween(src.0, slot.0, a), dest.0, b);
    let py = tween(tween(src.1, slot.1, a), dest.1, b) - 64. * (PI * b).sin();
    let flying = ease(f, 5., 10.) - ease(f, 38., 42.) + ease(f, 55., 60.) - ease(f, 93., 97.);
    pdf(c, x, py, 70., flying);
    let settle = ease(f, 93., 99.);
    pdf(c, dest.0, dest.1, 76., settle);
    label(
        c,
        "Trip.pdf",
        dest.0,
        dest.1 + 62.,
        32.,
        true,
        WHITE,
        settle,
    );
    point(
        c,
        x + 7. + ease(f, 96., 110.) * 96.,
        py - 2. + ease(f, 96., 110.) * 16.,
        2.2,
        1.,
    );
    caption(
        c,
        "Drop it here. Copy it there.",
        "把文件拖进暂存区，再拖到另一块屏幕",
        f,
    );
}

fn levels(c: &Canvas, f: f64) {
    let volume = f < 45.;
    let n = f % 45.;
    let percent = if volume {
        28. + 44. * ease(n, 1., 24.)
    } else {
        72. - 30. * ease(n, 1., 23.)
    };
    let mut scene = Scene::plain(Mode::Indicator, 390. + f);
    scene.ui.indicator = Indicator::new(
        12,
        if volume { "volume" } else { "brightness" },
        percent.round() as i32,
        String::new(),
    );
    let scale = 3.2 + 0.28 * ease(f, 0., 78.);
    screen(c, 960., 200., scale, 469., |c| scene.draw(c, None));
    caption(
        c,
        "Volume and brightness at a glance.",
        "调节音量和亮度，数值就在顶栏下方",
        f,
    );
}

fn quad(c: &Canvas, n: usize) {
    let t = n.min(62);
    for (i, (label_text, effect, start, theme)) in [
        ("Ripple   水波", Effect::Ripple, 6, SKY),
        ("Aurora   极光", Effect::Aurora, 11, (0.49, 0.98, 0.8)),
        ("Sparks   星尘", Effect::Sparks, 16, (1., 0.69, 0.41)),
        ("Jelly   果冻", Effect::Jelly, 21, (0.88, 0.69, 1.)),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 8. + 956. * (i % 2) as f64;
        let y = 8. + 536. * (i / 2) as f64;
        c.round(x, y, 948., 528., 20.);
        unsafe {
            cairo_save(c.0);
            cairo_clip(c.0);
            cairo_translate(c.0, x, y);
        }
        let mut ui = preview_ui(effect, t, start);
        if let Some(pulse) = &mut ui.clock.pulse {
            pulse.start += 16.;
        }
        let track = ui.demo.as_mut().unwrap();
        track.title = "星河夜航".into();
        track.sampled = 114. / 30.;
        track.position = 0.;
        let scene = Scene {
            ui,
            tools: Tools::default(),
            mode: if t >= start {
                Mode::Expanded
            } else {
                Mode::Compact
            },
            time: 16. + t as f64 / 30.,
            hot: None,
        };
        unsafe {
            cairo_save(c.0);
            let z = if i == 0 {
                1. + 0.06 * (t as f64 / 62.).powi(2)
            } else {
                1.
            };
            cairo_translate(c.0, 474., 0.);
            cairo_scale(c.0, z * 948. / 512., z * 948. / 512.);
            cairo_translate(c.0, -CX, 0.);
        }
        let tint = match i {
            1 => Some((0.05, 0.55, 0.67)),
            2 => Some((0.83, 0.36, 0.16)),
            _ => None,
        };
        scene.draw_with_tint(c, None, tint);
        unsafe {
            cairo_restore(c.0);
        }
        c.color(NAVY, 1.);
        c.polygon(&[(0., 442.), (948., 442.), (948., 528.), (0., 528.)]);
        c.color(theme, 1.);
        c.pill(362., 442., 224., 3.);
        label(c, label_text, 474., 485., 43., true, theme, 1.);
        unsafe {
            cairo_restore(c.0);
        }
    }
}

fn outro(c: &Canvas, f: f64, svg: Ptr) {
    let z = ease(f, 0., 18.);
    for i in 0..3 {
        let j = i as f64;
        c.color(SKY, 0.19 * z / (1. + j * 0.37));
        unsafe {
            cairo_set_line_width(c.0, 2.);
            cairo_arc(c.0, 960., 327., (306. + j * 150.) * z, 0., 2. * PI);
            cairo_stroke(c.0);
        }
    }
    let size = 213. * z;
    if z > 0. {
        mark(c, svg, 960. - size / 2., 327. - size / 2., size);
    }
    let title = ease(f, 6., 23.);
    label(
        c,
        "RippleBar",
        960.,
        558. + (1. - title) * 24.,
        155.,
        true,
        WHITE,
        title,
    );
    let tag = ease(f, 15., 29.);
    label(
        c,
        "Ubuntu 24.04    /    GNOME 46    /    Wayland",
        960.,
        706.,
        44.,
        false,
        (0.8, 0.86, 1.),
        tag,
    );
    label(
        c,
        "github.com/jience/ripplebar",
        960.,
        821.,
        62.,
        true,
        SKY,
        ease(f, 20., 34.),
    );
}

fn paint_frame(c: &Canvas, n: usize, svg: Ptr, icon: Option<&Art>) {
    let f = n as f64;
    backdrop(c, f.min(604.));
    if n < 480 {
        mark(c, svg, 91., 38., 69.);
        c.color(WHITE, 1.);
        c.text("RippleBar", 177., 70., 340., 43., true);
        label(c, "GNOME 46   /   WAYLAND", 1582., 73., 30., true, SKY, 1.);
    }
    match n {
        0..=269 => player(c, n, icon),
        270..=389 => files(c, f - 270.),
        390..=479 => levels(c, f - 390.),
        480..=569 => quad(c, n - 480),
        _ => outro(c, f - 570., svg),
    }
}

pub fn film() -> io::Result<()> {
    let stills = std::env::args().any(|v| v == "--stills");
    let mut out = std::io::stdout().lock();
    let icon = crate::art::bytes("/usr/share/icons/hicolor/256x256/apps/wechat.png", false)
        .and_then(|data| Art::decode(&data));
    unsafe {
        let svg = rsvg_handle_new_from_file(c"docs/assets/ripplebar.svg".as_ptr(), NIL);
        assert!(!svg.is_null());
        let surface = cairo_image_surface_create(0, 1920, 1080);
        for n in 0..660 {
            if stills && !STILLS.contains(&n) {
                continue;
            }
            let cr = cairo_create(surface);
            paint_frame(&Canvas(cr, false), n, svg, icon.as_ref());
            cairo_destroy(cr);
            cairo_surface_flush(surface);
            assert_eq!(cairo_surface_status(surface), 0);
            if stills {
                let name = string(&format!("dist/launch/frame-{n:03}.png"));
                assert_eq!(cairo_surface_write_to_png(surface, name.as_ptr()), 0);
            } else {
                out.write_all(std::slice::from_raw_parts(
                    cairo_image_surface_get_data(surface),
                    1920 * 1080 * 4,
                ))?;
            }
        }
        cairo_surface_destroy(surface);
        g_object_unref(svg);
    }
    Ok(())
}
