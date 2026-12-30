//! Weather is fetched by the Shell integration. Only a compact forecast crosses
//! the private desktop channel, never coordinates or a network URL.
use crate::i18n::tr;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Off,
    NoCity,
    NotFound,
    Loading,
    Error,
    Ok,
    Stale,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Day {
    pub code: u8,
    pub low: f64,
    pub high: f64,
    pub rain: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub city: String,
    pub fetched: u64,
    pub temp: f64,
    pub feels: f64,
    pub humidity: f64,
    pub wind: f64,
    pub code: u8,
    pub day: bool,
    pub days: [Day; 3],
}

impl Report {
    fn parse(payload: &str) -> Option<Self> {
        if payload.len() > 1024 {
            return None;
        }
        let mut fields = payload.split('\t');
        let city = fields.next()?.trim();
        if city.is_empty() || city.chars().count() > 80 || city.chars().any(char::is_control) {
            return None;
        }
        let number = |s: &str, min, max| s.parse::<f64>().ok().filter(|n| (min..=max).contains(n));
        let temperature = |s: &str| number(s, -120., 120.);
        let code = |s: &str| s.parse::<u8>().ok().filter(|n| *n <= 99);
        let mut report = Self {
            city: city.into(),
            fetched: fields.next()?.parse().ok()?,
            temp: temperature(fields.next()?)?,
            feels: temperature(fields.next()?)?,
            humidity: number(fields.next()?, 0., 100.)?,
            wind: number(fields.next()?, 0., 500.)?,
            code: code(fields.next()?)?,
            day: match fields.next()? {
                "0" => false,
                "1" => true,
                _ => return None,
            },
            days: [Day::default(); 3],
        };
        for day in &mut report.days {
            day.code = code(fields.next()?)?;
            day.low = temperature(fields.next()?)?;
            day.high = temperature(fields.next()?)?;
            day.rain = number(fields.next()?, 0., 100.)?;
            if day.low > day.high {
                return None;
            }
        }
        fields.next().is_none().then_some(report)
    }
}

#[derive(Default)]
pub struct Weather {
    enabled: bool,
    pub status: Status,
    pub report: Option<Report>,
    pub fahrenheit: bool,
}

impl Weather {
    pub fn configure(&mut self, enabled: bool, fahrenheit: bool) {
        self.fahrenheit = fahrenheit;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.clear();
        }
    }

    pub fn clear(&mut self) {
        self.report = None;
        self.status = if self.enabled {
            Status::Loading
        } else {
            Status::Off
        };
    }

    pub fn update(&mut self, status: &str, data: &str, now: u64) {
        if !self.enabled {
            return;
        }
        self.report = None;
        self.status = match status {
            "off" => Status::Off,
            "no-city" => Status::NoCity,
            "not-found" => Status::NotFound,
            "loading" => Status::Loading,
            "ok" | "stale" => {
                self.report = Report::parse(data).filter(|r| r.fetched <= now.saturating_add(60));
                if self.report.is_none() {
                    Status::Error
                } else if status == "stale" {
                    Status::Stale
                } else {
                    Status::Ok
                }
            }
            _ => Status::Error,
        };
        self.expire(now);
    }

    pub fn expire(&mut self, now: u64) -> bool {
        if self
            .report
            .as_ref()
            .is_some_and(|r| now.saturating_sub(r.fetched) >= 6 * 3600)
        {
            self.report = None;
            self.status = Status::Error;
            return true;
        }
        false
    }

    pub fn unit(&self) -> &'static str {
        if self.fahrenheit { "°F" } else { "°C" }
    }

    pub fn temp(&self, c: f64) -> String {
        let degrees = if self.fahrenheit { c * 1.8 + 32. } else { c };
        format!("{}°", degrees.round() as i32)
    }

    pub fn message(&self) -> &'static str {
        tr(match self.status {
            Status::Off => "请在设置中开启天气",
            Status::NoCity => "请在设置中选择城市",
            Status::NotFound => "未找到城市，请检查城市名",
            Status::Loading => "正在获取天气",
            Status::Error => "天气暂不可用",
            Status::Stale => "上次数据",
            Status::Ok => "",
        })
    }

    pub fn needs_setup(&self) -> bool {
        matches!(self.status, Status::Off | Status::NoCity | Status::NotFound)
    }

    pub fn compact(&self) -> Option<String> {
        let r = self.report.as_ref()?;
        let icon = match r.code {
            0 if !r.day => "clear-night",
            0 => "clear",
            1 | 2 if !r.day => "few-clouds-night",
            1 | 2 => "few-clouds",
            45 | 48 => "fog",
            51..=67 | 80..=82 => "showers",
            71..=77 | 85 | 86 => "snow",
            95.. => "storm",
            _ => "overcast",
        };
        let stale = if self.status == Status::Stale {
            "~"
        } else {
            ""
        };
        Some(format!("{icon}|{stale}{}", self.temp(r.temp)))
    }

    pub fn summary(&self) -> String {
        match &self.report {
            Some(r) => {
                let mut text = format!("{} {} {}", r.city, self.temp(r.temp), condition(r.code));
                if self.status == Status::Stale {
                    text.push_str(" · ");
                    text.push_str(self.message());
                }
                text
            }
            None => self.message().to_owned(),
        }
    }
}

pub fn condition(code: u8) -> &'static str {
    tr(match code {
        0 => "晴",
        1 => "晴间多云",
        2 => "多云",
        3 => "阴",
        45 | 48 => "雾",
        51 | 53 | 55 => "毛毛雨",
        56 | 57 | 66 | 67 => "冻雨",
        61 => "小雨",
        63 => "中雨",
        65 => "大雨",
        71 | 77 => "小雪",
        73 => "中雪",
        75 => "大雪",
        80..=82 => "阵雨",
        85 | 86 => "阵雪",
        95 | 97 => "雷雨",
        96 | 99 => "雷雨伴冰雹",
        _ => "未知天气",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Same signed temperatures, percentages and field order as tests/weather.js.
    const REPORT: &str =
        "北京\t1800000000\t-1.2\t-7.4\t80\t14.6\t71\t0\t71\t-5\t2\t80\t3\t-3\t4\t20\t0\t1\t7\t0";
    const NOW: u64 = 1_800_000_000;

    #[test]
    fn local_units_and_clock_do_not_require_a_second_request() {
        let mut w = Weather::default();
        w.update("ok", REPORT, NOW);
        assert!(w.needs_setup() && w.report.is_none());
        w.configure(true, false);
        w.update("ok", REPORT, NOW);
        let r = w.report.as_ref().unwrap();
        assert_eq!(r.city, "北京");
        assert!(!r.day);
        assert_eq!(r.days[1].low, -3.);
        assert_eq!(r.days[2].rain, 0.);
        assert_eq!(w.compact().as_deref(), Some("snow|-1°"));
        assert_eq!(w.temp(-0.3), "0°");
        w.configure(true, true);
        assert_eq!(w.compact().as_deref(), Some("snow|30°"));
        assert_eq!(w.temp(-40.), "-40°");
        assert!(w.summary().contains("北京"));
        w.configure(false, false);
        assert!(w.report.is_none() && w.compact().is_none());
    }

    #[test]
    fn cached_weather_is_marked_and_expires_even_while_idle() {
        let mut w = Weather::default();
        w.configure(true, false);
        w.update("stale", REPORT, NOW + 3600);
        assert_eq!(w.compact().as_deref(), Some("snow|~-1°"));
        assert!(!w.expire(NOW + 21599));
        assert!(w.expire(NOW + 21600));
        assert_eq!(w.status, Status::Error);
        assert!(w.report.is_none());
        w.update("ok", REPORT, NOW);
        w.update("no-city", "", NOW);
        assert!(w.needs_setup() && w.report.is_none());
        w.update("ok", REPORT, NOW);
        w.clear();
        assert!(w.report.is_none());
    }

    #[test]
    fn incomplete_and_invalid_forecasts_never_reach_the_canvas() {
        let mut w = Weather::default();
        w.configure(true, false);
        for invalid in [
            REPORT.replace("北京", "a\nb"),
            REPORT.replace("1800000000", "2000000000"),
            REPORT.replace("-1.2", "NaN"),
            REPORT.replace("14.6", "-2"),
            REPORT.replace("71\t-5", "71\t9"),
            REPORT.replace("\t80\t", "\t103\t"),
            REPORT[..REPORT.len() - 2].into(),
            format!("{REPORT}\t0"),
        ] {
            w.update("ok", &invalid, NOW);
            assert_eq!(w.status, Status::Error);
            assert!(w.report.is_none());
        }
    }
}
