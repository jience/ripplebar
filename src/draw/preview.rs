//! Offline motion studies. Only the GNOME panel, wallpaper and pointer are
//! simulated here. The notch runs the same state machine and renderer as GTK.
use super::*;
use std::{fs, io};

const BAR: f64 = 30.;
const H: f64 = 278.;
const FRAMES: usize = 90;
const SCALE: f64 = 1.5;
const SPEED: f64 = 25.;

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
    let tools = Tools::default();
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
    ] {
        let sub = dir.join(key);
        fs::create_dir_all(&sub)?;
        let mut ui = Ui {
            allowed: true,
            ..Ui::default()
        };
        ui.prefs.inline = inline;
        ui.prefs.effect = effect;
        ui.preview(true, 0.);
        ui.update(0., false);
        for i in 0..FRAMES {
            let t = i as f64 / SPEED;
            if i == 16 {
                ui.clock_hover(true, pointer(t).0 - CX, t, true);
            }
            if i == 42 {
                ui.clock_hover(false, 0., t, true);
                ui.pointer(true, t);
            }
            if i == 63 {
                ui.pointer(false, t);
            }
            let mode = ui.update_view(t, true, Some(&tools.hub)).0;
            let path = sub.join(format!("{i:03}.png"));
            unsafe {
                let surface = cairo_image_surface_create(
                    0,
                    (WIDTH as f64 * SCALE) as i32,
                    (H * SCALE) as i32,
                );
                let ctx = cairo_create(surface);
                cairo_scale(ctx, SCALE, SCALE);
                let c = Canvas(ctx);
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
                    notice: None,
                    chat_badge: None,
                    indicator: None,
                    icon: None,
                    time: t,
                    animate: true,
                    drag: None,
                    glow,
                    hot: None,
                    pulse: ui.clock.pulse,
                }
                .draw(ctx);
                cairo_restore(ctx);
                cursor(&c, t);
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
