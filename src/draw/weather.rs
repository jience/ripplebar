//! One weather glyph at three sizes, from the compact island to the forecast.
use super::*;
use crate::weather::{Day, Report, Status, condition};

pub(super) const SKY: Rgb = (0.48, 0.83, 1.);
const SUN: Rgb = (1., 0.78, 0.29);

impl Canvas {
    pub(super) fn sky_icon(&self, code: u8, day: bool, (x, y): (f64, f64), size: f64) {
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
                    self.color((0.82, 0.83, 1.), 1.);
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
            c.color(SKY, 0.95);
            c.polygon(&[(391., y - 4.), (388., y + 1.), (394., y + 1.)]);
            c.pill(388., y - 1.7, 6., 6.);
            c.label(&format!("{:.0}%", day.rain), (396., y, 31.), 10.5, false, 2);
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
            h.at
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
}
