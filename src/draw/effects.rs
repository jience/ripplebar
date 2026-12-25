//! Clock reveal effects are deterministic functions of elapsed time. They
//! render inside the same clip as the controls and never change hit regions.
use super::*;

const AQUA: Rgb = (0.25, 0.92, 1.);
const INDIGO: Rgb = (0.23, 0.36, 1.);
const PINK: Rgb = (1., 0.33, 0.71);

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}
fn stroke(
    c: &Canvas,
    color: Rgb,
    alpha: f64,
    width: f64,
    points: impl Iterator<Item = (f64, f64)>,
) {
    unsafe {
        cairo_new_path(c.0);
        for (x, y) in points {
            cairo_line_to(c.0, x, y);
        }
        c.color(color, alpha);
        cairo_set_line_width(c.0, width);
        cairo_set_line_cap(c.0, 1);
        cairo_stroke(c.0);
    }
}

pub(super) fn paint(c: &Canvas, p: Pulse, now: f64, s: Shape) {
    let age = (now - p.start) / p.effect.duration();
    if !(0. ..1.).contains(&age) {
        return;
    }
    let x = CX + p.x;
    let a = (1. - age).powf(1.2) * s.opacity.min(1.);
    match p.effect {
        Effect::Ripple => ripple(c, x, age, a),
        Effect::Aurora => aurora(c, x, age, a),
        Effect::Sparks => sparks(c, x, age, a),
        Effect::Jelly => jelly(c, x, age, a, s),
        Effect::None => {}
    }
}

fn ripple(c: &Canvas, x: f64, t: f64, a: f64) {
    // Successive crests spread from the pointer. A darker trough followed
    // by a narrow specular highlight gives each wave a refractive edge.
    c.glow(x, -10., 240., INDIGO, a * 0.86);
    c.glow(x, 2., 120., AQUA, a * 0.66);
    for i in 0..4 {
        let age = t - 0.115 * i as f64;
        if age < 0. {
            continue;
        }
        let r = 8. + 355. * age.powf(0.86);
        let opacity = a * (1. - 0.10 * i as f64);
        let arc = |off: f64| {
            (0..=104).map(move |n| {
                let theta = PI * n as f64 / 104.;
                let rad = r
                    + off
                    + 2.5 * (6. * theta - 15. * t).sin()
                    + 1.8 * (10. * theta + 10. * t).cos();
                (x + rad * theta.cos(), -5. + rad * 0.72 * theta.sin())
            })
        };
        for (offset, width, col, alpha) in [
            (-5., 13., (0., 0.05, 0.22), 0.57),
            (4., 22., (0.02, 0.62, 1.), 0.14),
            (1., 7., AQUA, 0.24),
            (0., 1.65, (0.69, 0.97, 1.), 0.97),
            (4.5, 0.9, INDIGO, 0.95),
        ] {
            stroke(c, col, alpha * opacity, width, arc(offset));
        }
        for n in 0..5 {
            let angle = 0.34 + n as f64 * 0.60 + 0.15 * (12. * t + n as f64).sin();
            c.glow(
                x + r * angle.cos(),
                -5. + r * 0.72 * angle.sin(),
                10.,
                WHITE,
                0.6 * opacity,
            );
        }
    }
}

fn aurora(c: &Canvas, origin: f64, t: f64, a: f64) {
    let sweep = CX - 250. + t * 620.;
    c.glow(origin, 0., 245., (0.22, 0.20, 0.85), a);
    c.glow(sweep, 65., 128., (0.10, 1., 0.77), a * 0.95);
    c.glow(CX * 2. - sweep, 50., 128., (0.81, 0.22, 1.), a * 0.78);
    for j in 0..3 {
        let phase = j as f64 * 1.7;
        let wave = |x: f64| {
            38. + 80. * t
                + 18. * (x * 0.022 - 9. * t + phase).sin()
                + 16. * (x * 0.035 + 5. * t - phase).cos()
                + j as f64 * 21.
        };
        for i in 0..155 {
            let dx = i as f64 * 2.6 - 200.;
            let y = wave(dx);
            let col = mix(
                (0.65, 0.25, 1.),
                (0.06, 1., 0.76),
                0.5 + 0.5 * (dx * 0.014 + phase - t * 7.).sin(),
            );
            let h = 40. + 32. * (phase + dx * 0.042 + 9. * t).cos();
            let x = CX + dx;
            stroke(
                c,
                col,
                0.14 * a,
                2.8,
                [(x - 10., y - h), (x, y)].into_iter(),
            );
            stroke(
                c,
                col,
                0.35 * a,
                3.,
                [(x - 2., y - h * 0.2), (x, y)].into_iter(),
            );
        }
        for (width, alpha) in [(10., 0.11), (4., 0.26), (1., 0.8)] {
            stroke(
                c,
                mix(AQUA, PINK, j as f64 / 2.),
                a * alpha,
                width,
                (0..=128).map(|i| {
                    let x = i as f64 * 3.2 - 205.;
                    (CX + x, wave(x))
                }),
            );
        }
    }
}

fn sparks(c: &Canvas, x: f64, t: f64, a: f64) {
    c.glow(x, 0., 190., AMBER, a * 0.88);
    let rand = |i: f64| (i.sin() * 43758.5453).rem_euclid(1.);
    for i in 0..86 {
        let n = i as f64 + 1.;
        let age = t - 0.24 * rand(n * 3.2);
        if age < 0. {
            continue;
        }
        let angle = 0.08 + (PI - 0.16) * rand(n * 14.35);
        let velocity = 160. + 470. * rand(n * 17.12);
        let pos = |p: f64| {
            let d = velocity * (1. - (-1.75 * p).exp()) / 1.75;
            (x + d * angle.cos(), d * angle.sin() * 0.72 + 80. * p * p)
        };
        let (px, py) = pos(age);
        if py > 190. || (px - CX).abs() > 210. {
            continue;
        }
        let size = 0.6 + 1.4 * rand(n * 11.3);
        let col = mix((1., 0.28, 0.06), (1., 0.92, 0.58), rand(n * 81.2));
        let flash = a * (0.69 + 0.31 * (n + age * 27.).sin());
        stroke(
            c,
            col,
            flash * 0.68,
            size,
            [pos((age - 0.041).max(0.)), (px, py)].into_iter(),
        );
        c.glow(px, py, size * 5.6, col, flash);
        c.color(WHITE, flash);
        c.pill(px - size / 2., py - size / 2., size, size);
        if i % 5 == 0 {
            let r = size * 3.4;
            c.polygon(&[
                (px, py - r),
                (px + 0.9, py - 0.9),
                (px + r * 0.7, py),
                (px + 0.9, py + 0.9),
                (px, py + r),
                (px - 0.9, py + 0.9),
                (px - r * 0.7, py),
                (px - 0.9, py - 0.9),
            ]);
        }
    }
}

fn jelly(c: &Canvas, x: f64, t: f64, a: f64, s: Shape) {
    let bounce = (1. - (-5.5 * t).exp() * (13. * t).cos()).min(1.15);
    let y = s.h * (0.36 + 0.45 * bounce);
    c.glow(x, y, 177., (0.58, 0.16, 0.96), a * 0.85);
    c.glow(CX - s.w * 0.39, y - 10., 91., PINK, a);
    c.glow(CX + s.w * 0.39, y - 10., 91., (0.22, 0.58, 1.), a);
    for j in 0..3 {
        let y0 = s.h - 7. - j as f64 * 5.;
        let band = || {
            (0..=96).map(|i| {
                let n = (i as f64 - 48.) / 48.;
                let elastic = (1. - n * n) * (13. * t - 1.2 * j as f64).sin() * 34. * a;
                (
                    CX + n * (s.w / 2. - 7.),
                    y0 + elastic - n.powi(8) * s.radius * 0.55,
                )
            })
        };
        let col = mix(PINK, AQUA, j as f64 / 2.);
        stroke(c, col, a * 0.35, 9., band());
        stroke(c, mix(col, WHITE, 0.5), a * 0.86, 1.8, band());
    }
}
