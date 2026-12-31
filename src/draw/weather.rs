//! One weather glyph at three sizes, from the compact island to the forecast.
use super::*;
use crate::weather::{Day, Forecast, Hour, Report, Status, condition};

pub(super) const SKY: Rgb = (0.48, 0.83, 1.);
const SUN: Rgb = (1., 0.78, 0.29);
const MOON: Rgb = (0.82, 0.83, 1.);

impl Canvas {
    pub(super) fn sky_icon(&self, code: u8, day: bool, (x, y): (f64, f64), size: f64) {
        if self.1 {
            Canvas(self.0, false).sky_icon(code, day, (x, y), size);
            return;
        }
        let cr = self.0;
        unsafe {
            cairo_save(cr);
            cairo_translate(cr, x, y);
            cairo_scale(cr, size / 24., size / 24.);
            cairo_set_line_cap(cr, 1);
            cairo_set_line_width(cr, 1.8);
            if code <= 2 {
                cairo_save(cr);
                if code > 0 {
                    cairo_translate(cr, 4., -4.);
                    cairo_scale(cr, 0.7, 0.7);
                }
                if day {
                    self.color(SUN, 1.);
                    self.pill(-6., -6., 12., 12.);
                    for _ in 0..8 {
                        self.stroke(&[(0., 8.6), (0., 10.5)]);
                        cairo_rotate(cr, PI / 4.);
                    }
                } else {
                    self.color(MOON, 1.);
                    cairo_new_path(cr);
                    cairo_move_to(cr, -1., -10.);
                    cairo_curve_to(cr, -14., -7., -11., 10., 0., 10.);
                    cairo_curve_to(cr, 5., 10., 9., 7., 10., 2.);
                    cairo_curve_to(cr, 2., 4., -4., -3., -1., -10.);
                    self.fill();
                    self.pill(5., -7., 2.6, 2.6);
                }
                cairo_restore(cr);
            }
            if code > 0 {
                // Leave room under the cloud for rain, fog or lightning.
                cairo_translate(
                    cr,
                    0.,
                    if code <= 2 {
                        3.
                    } else if code == 3 {
                        0.
                    } else {
                        -3.
                    },
                );
                self.gradient(
                    (0., -7.),
                    (0., 6.),
                    &[(0., WHITE, 1.), (1., (0.68, 0.79, 0.91), 1.)],
                );
                cairo_new_path(cr);
                cairo_move_to(cr, -6., 6.);
                cairo_curve_to(cr, -13., 6., -12., -4., -6., -4.);
                cairo_curve_to(cr, -3., -11., 6., -8., 6., -2.);
                cairo_curve_to(cr, 12., -2., 12., 6., 6., 6.);
                self.fill();
                self.color(SKY, 1.);
                match code {
                    45 | 48 => {
                        self.pill(-9., 8., 15., 1.7);
                        self.pill(-5., 11.5, 14., 1.7);
                    }
                    71..=77 | 85 | 86 => {
                        for (x, y) in [(-6., 8.), (-1., 10.), (4., 8.)] {
                            self.pill(x, y, 2.6, 2.6);
                        }
                    }
                    95.. => {
                        self.color(SUN, 1.);
                        self.polygon(&[
                            (-1., 3.),
                            (4., 3.),
                            (1., 7.),
                            (4., 7.),
                            (-2., 14.),
                            (-1., 9.),
                            (-4., 9.),
                        ]);
                    }
                    51.. => {
                        for x in [-5., 0., 5.] {
                            self.stroke(&[(x, 8.5), (x - 1.4, 11.7)]);
                        }
                    }
                    _ => (),
                }
            }
            cairo_restore(cr);
        }
    }

    fn rain_chance(&self, x: f64, y: f64, rain: Option<f64>) {
        let Some(value) = rain else {
            self.color(DIM, 0.9);
            self.centered("—", x, y, 40., 11., false);
            return;
        };
        self.color(SKY, 0.95);
        self.polygon(&[(x - 15., y - 4.), (x - 18., y + 1.), (x - 12., y + 1.)]);
        self.pill(x - 18., y - 1.7, 6., 6.);
        self.label(&format!("{value:.0}%"), (x - 10., y, 31.), 10.5, false, 2);
    }
}

impl View<'_> {
    pub(super) fn weather_compact(&self, c: &Canvas) {
        let weather = &self.tools.hub.weather;
        let Some(r) = &weather.report else {
            c.color(DIM, 1.);
            c.centered(weather.message(), CX, 20., 238., 12., false);
            return;
        };
        c.sky_icon(r.code, r.day, (147., 20.), 22.);
        c.color(WHITE, 1.);
        c.text(&r.city, 166., 20., 88., 13., true);
        c.color(self.panel_ink(SKY).2, 1.);
        c.centered(&weather.temp(r.temp), 279., 20., 47., 15., true);
        let stale = matches!(weather.status, Status::Stale);
        c.color(if stale { AMBER } else { DIM }, 1.);
        c.label(
            if stale {
                weather.message()
            } else {
                condition(r.code)
            },
            (306., 20., 71.),
            11.,
            false,
            2,
        );
    }

    pub(super) fn weather_panel(&self, c: &Canvas) {
        let h = &self.tools.hub;
        let weather = &h.weather;
        let Some(r) = &weather.report else {
            c.sky_icon(2, true, (CX, 85.), 48.);
            c.color(WHITE, 0.9);
            c.centered(weather.message(), CX, 137., 337., 13., false);
            return;
        };
        if let Some(hours) = weather.hours() {
            self.weather_hourly(c, r, hours);
            return;
        }
        if weather.page == 5 && weather.has_forecast() {
            self.weather_details(c, r);
            return;
        }
        if self.motion_enabled() && weather.needs_animation() {
            self.weather_motion(c, r);
        }
        let (ink, dim, accent) = self.panel_ink(SKY);
        c.color(ink, 1.);
        c.text(&r.city, 88., 57., 134., 15., true);
        c.sky_icon(r.code, r.day, (108., 91.), 42.);
        c.color(ink, 1.);
        let temp = weather.temp(r.temp);
        let value = format!("{}{}", temp.trim_end_matches('°'), weather.unit());
        let size = match value.chars().count() {
            0..=4 => 29.,
            5 => 24.,
            _ => 20.,
        };
        c.text(&value, 137., 90., 89., size, true);
        if matches!(weather.status, Status::Stale) {
            let age = h.at.saturating_sub(r.fetched) / 60;
            c.color(AMBER, 1.);
            c.text(
                &format!("{} · {age}m", weather.message()),
                88.,
                119.,
                135.,
                11.,
                true,
            );
        } else {
            c.color(accent, 1.);
            c.text(condition(r.code), 88., 119., 135., 12., true);
        }

        c.color(WHITE, 0.12);
        c.pill(226., 50., 1., 76.);
        c.pill(86., 136., 340., 1.);
        let days = [tr("今天"), tr("明天"), tr("后天")];
        for (i, day) in r.days.iter().enumerate() {
            let y = 59. + i as f64 * 29.;
            c.color(ink, 0.9);
            c.text(days[i], 238., y, 57., 11., false);
            c.sky_icon(day.code, true, (305., y), 18.);
            c.color(ink, 1.);
            c.label(&weather.temp(day.high), (316., y, 32.), 12., true, 2);
            c.color(dim, 1.);
            c.label(&weather.temp(day.low), (350., y, 31.), 11.5, false, 2);
            c.rain_chance(406., y, Some(day.rain));
        }
        c.color(dim, 1.);
        for (x, label) in [
            (138., format!("{}  {}", tr("体感"), weather.temp(r.feels))),
            (250., format!("{}  {:.0}%", tr("湿度"), r.humidity)),
            (364., format!("{}  {:.0} km/h", tr("风速"), r.wind)),
        ] {
            c.centered(&label, x, 155., 112., 11.5, false);
        }
    }

    fn forecast_header(&self, c: &Canvas, report: &Report, title: &str) {
        let weather = &self.tools.hub.weather;
        let mut context = title.to_owned();
        let stale = weather.status == Status::Stale;
        if stale {
            context.push_str(" · ");
            context.push_str(weather.message());
        } else if let Some(offset) = weather.details.utc_offset {
            let minutes = offset.abs() / 60;
            let sign = if offset < 0 { '−' } else { '+' };
            context.push_str(&format!(
                " · UTC{sign}{:02}:{:02}",
                minutes / 60,
                minutes % 60
            ));
        }
        c.color(WHITE, 1.);
        c.text(&report.city, 87., 54., 149., 14., true);
        c.color(if stale { AMBER } else { DIM }, 1.);
        c.label(&context, (238., 54., 187.), 11., false, 2);
    }

    fn weather_hourly(&self, c: &Canvas, report: &Report, hours: &[Hour]) {
        let w = &self.tools.hub.weather;
        self.forecast_header(c, report, &format!("{}  {}/4", tr("逐小时"), w.page));
        let (min, max) = hours
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| {
                (lo.min(h.temp), hi.max(h.temp))
            });
        let mut curve = [(0., 0.); 6];
        for (i, h) in hours.iter().enumerate() {
            let x = 111. + 58. * i as f64;
            c.color(DIM, 1.);
            c.centered(&h.time, x, 76., 54., 11., false);
            c.sky_icon(h.code, h.day, (x, 95.), 18.);
            c.color(WHITE, 1.);
            c.centered(&w.temp(h.temp), x, 116., 55., 14., true);
            let y = 136. - (h.temp - (min + max) * 0.5) / (max - min).max(3.) * 12.;
            curve[i] = (x, y);
            c.rain_chance(x - 1., 158., h.rain);
        }
        c.gradient(
            (0., 142.),
            (0., 130.),
            &[(0., SKY, 0.9), (0.5, MOON, 0.9), (1., SUN, 0.9)],
        );
        unsafe {
            cairo_set_line_width(c.0, 1.5);
        }
        c.stroke(&curve);
        for (x, y) in curve {
            c.pill(x - 2.5, y - 2.5, 5., 5.);
        }
    }

    fn weather_details(&self, c: &Canvas, report: &Report) {
        let h = &self.tools.hub;
        let d = &h.weather.details;
        self.forecast_header(c, report, tr("详情"));
        let sun = d.sunrise.is_some() || d.sunset.is_some();
        if sun {
            let end = if d.aqi.is_some() { 261. } else { 399. };
            let start = 113.;
            let base = 110.;
            c.color(WHITE, 0.18);
            c.pill(start - 17., base, end - start + 34., 1.);
            if d.sunrise.is_some() && d.sunset.is_some() {
                let path = |u: f64| (start + (end - start) * u, base - (PI * u).sin() * 31.);
                let curve: [(f64, f64); 31] = std::array::from_fn(|i| path(i as f64 / 30.));
                c.gradient(
                    (start, 0.),
                    (end, 0.),
                    &[(0., SUN, 0.95), (1., AMBER, 0.55)],
                );
                unsafe {
                    cairo_set_line_width(c.0, 1.6);
                }
                c.stroke(&curve);
                let phase = if report.day {
                    daylight(d, h.at.max(report.fetched))
                } else {
                    0.5
                };
                let (x, y) = path(phase);
                c.glow(x, y, 35., if report.day { SUN } else { MOON }, 0.25);
                c.sky_icon(0, report.day, (x, y), 20.);
            }
            for (x, key, time, col) in [
                (start, tr("日出"), &d.sunrise, SUN),
                (end, tr("日落"), &d.sunset, AMBER),
            ] {
                c.color(col, 1.);
                c.pill(x - 2.5, base - 2.5, 5., 5.);
                c.color(DIM, 1.);
                c.centered(key, x, 126., 67., 11., false);
                c.color(WHITE, 1.);
                c.centered(time.as_deref().unwrap_or("—"), x, 144., 68., 15., true);
            }
        }
        if let Some(air) = d.aqi {
            let x = if sun { 365. } else { CX };
            if sun {
                c.color(WHITE, 0.11);
                c.pill(296., 73., 1., 75.);
            }
            c.glow(x, 104., 65., SKY, 0.13);
            c.color(SKY, 1.);
            c.centered("US AQI", x, 91., 102., 12., true);
            c.color(WHITE, 1.);
            c.centered(&air.to_string(), x, 120., 112., 28., true);
            c.color(DIM, 0.95);
            c.centered("CAMS ENSEMBLE · Open-Meteo", CX, 164., 328., 10., false);
        }
    }

    // Anchor particles to elapsed time so the slow glow timer needs no
    // per-particle storage or extra animation callbacks.
    fn weather_motion(&self, c: &Canvas, r: &Report) {
        let t = self.time * self.tools.hub.style.speed;
        let cold = matches!(r.code, 71..=77 | 85 | 86);
        let wet = matches!(r.code, 51..=67 | 80..=82 | 95..=99);
        let hue = if wet || cold {
            SKY
        } else if r.day {
            SUN
        } else {
            MOON
        };
        let u = (t * 0.85).sin();
        c.glow(113. + u * 18., 90., 83., hue, 0.19 + 0.035 * u);
        unsafe {
            cairo_save(c.0);
            c.round(82., 43., 139., 88., 15.);
            cairo_clip(c.0);
        }
        if wet || cold {
            unsafe {
                cairo_set_line_width(c.0, 1.15);
                cairo_set_line_cap(c.0, 1);
            }
            for i in 0..19 {
                let phase = (t * if cold { 0.19 } else { 0.62 } + i as f64 * 0.618).fract();
                let mut x = 89. + (i * 37 % 135) as f64;
                let y = 43. + phase * 88.;
                let opacity = (PI * phase).sin() * 0.31;
                if cold {
                    x += 5. * (t + i as f64).cos();
                    c.color(WHITE, opacity);
                    c.pill(x - 1., y - 1., 2., 2.);
                } else {
                    x -= phase * 12.;
                    c.color(SKY, opacity);
                    c.stroke(&[(x, y), (x - 1., y + 6.)]);
                }
            }
        } else if !r.day {
            for i in 0..10 {
                c.color(WHITE, 0.22 + 0.18 * (1.5 * t + i as f64).sin());
                c.pill(
                    93. + (i * 39 % 119) as f64,
                    54. + (i * 29 % 62) as f64,
                    1.8,
                    1.8,
                );
            }
        }
        unsafe {
            cairo_restore(c.0);
        }
    }
}

fn daylight(d: &Forecast, now: u64) -> f64 {
    let minute = |s: &Option<String>| {
        let (h, m) = s.as_deref()?.split_once(':')?;
        Some(h.parse::<f64>().ok()? * 60. + m.parse::<f64>().ok()?)
    };
    let (Some(a), Some(b), Some(offset)) = (minute(&d.sunrise), minute(&d.sunset), d.utc_offset)
    else {
        return 0.5;
    };
    let local = ((now % 86400) as i64 + i64::from(offset)).rem_euclid(86400) as f64 / 60.;
    let duration = (b - a).rem_euclid(1440.);
    let elapsed = (local - a).rem_euclid(1440.);
    if duration > 0. && elapsed <= duration {
        elapsed / duration
    } else {
        0.5
    }
}

// All offline previews share this fixture. No location access or network calls.
pub(super) fn demo(h: &mut crate::hub::Hub, stale: bool) {
    h.weather.configure(true, false);
    h.weather.status = if stale { Status::Stale } else { Status::Ok };
    h.weather.report = Some(Report {
        city: tr("上海").into(),
        fetched: if stale {
            h.at.saturating_sub(2700)
        } else {
            h.at.max(3 * 3600 + 8 * 60) // The sample desktop clock shows 11:08 UTC+8.
        },
        temp: 23.,
        feels: 25.,
        humidity: 64.,
        wind: 12.,
        code: 2,
        day: !stale,
        days: [(2, 17., 25., 20.), (61, 16., 21., 85.), (0, 18., 27., 5.)].map(
            |(code, low, high, rain)| Day {
                code,
                low,
                high,
                rain,
            },
        ),
    });
    h.weather.motion = true;
    h.weather.page = 0;
    h.weather.details = Forecast {
        utc_offset: Some(8 * 3600),
        sunrise: Some("05:38".into()),
        sunset: Some("18:21".into()),
        aqi: Some(46),
        hours: (0..24)
            .map(|i| {
                let hour = (12 + i) % 24;
                Hour {
                    time: format!("{hour:02}:00"),
                    temp: 21. + 4. * ((hour as f64 - 14.) * PI / 12.).cos(),
                    code: [2, 1, 0, 2, 3, 61, 80, 61, 3, 2, 1, 0][i % 12],
                    day: (6..=18).contains(&hour),
                    rain: Some([15., 10., 5., 20., 40., 75., 85., 65., 25., 10., 5., 0.][i % 12]),
                }
            })
            .collect(),
    };
}
