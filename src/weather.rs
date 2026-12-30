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

#[derive(Clone, Debug)]
pub struct Hour {
    pub time: String,
    pub temp: f64,
    pub code: u8,
    pub rain: Option<f64>,
    pub day: bool,
}

#[derive(Default)]
pub struct Forecast {
    pub utc_offset: Option<i32>,
    pub sunrise: Option<String>,
    pub sunset: Option<String>,
    pub aqi: Option<u16>,
    pub hours: Vec<Hour>,
}

fn time_of_day(value: &str) -> Option<String> {
    let [
        h1 @ b'0'..=b'2',
        h2 @ b'0'..=b'9',
        b':',
        b'0'..=b'5',
        b'0'..=b'9',
    ] = *value.as_bytes()
    else {
        return None;
    };
    (h1 != b'2' || h2 < b'4').then(|| value.to_owned())
}

fn number(s: &str, min: f64, max: f64) -> Option<f64> {
    s.parse::<f64>().ok().filter(|n| (min..=max).contains(n))
}

fn daytime(s: &str) -> Option<bool> {
    match s {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

fn code(s: &str) -> Option<u8> {
    s.parse::<u8>().ok().filter(|n| *n <= 99)
}

impl Forecast {
    fn parse(data: &str) -> Option<Self> {
        // Local times come from the provider. Keeping them as clock labels
        // preserves skipped/repeated hours on daylight saving transitions.
        if data.len() > 4096 {
            return None;
        }
        let mut fields = data.split('\t');
        let mut result = Self {
            utc_offset: fields
                .next()?
                .parse::<i32>()
                .ok()
                .filter(|s| (-43200..=50400).contains(s)),
            sunrise: time_of_day(fields.next()?),
            sunset: time_of_day(fields.next()?),
            aqi: fields.next()?.parse::<u16>().ok().filter(|i| *i <= 500),
            hours: Vec::new(),
        };
        if fields.clone().next().is_some() {
            for _ in 0..24 {
                result.hours.push(Hour {
                    time: time_of_day(fields.next()?)?,
                    temp: number(fields.next()?, -120., 120.)?,
                    code: code(fields.next()?)?,
                    rain: number(fields.next()?, 0., 100.),
                    day: daytime(fields.next()?)?,
                });
            }
        }
        fields.next().is_none().then_some(result)
    }

    fn has_details(&self) -> bool {
        self.sunrise.is_some() || self.sunset.is_some() || self.aqi.is_some()
    }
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
        let temperature = |s: &str| number(s, -120., 120.);
        let mut report = Self {
            city: city.into(),
            fetched: fields.next()?.parse().ok()?,
            temp: temperature(fields.next()?)?,
            feels: temperature(fields.next()?)?,
            humidity: number(fields.next()?, 0., 100.)?,
            wind: number(fields.next()?, 0., 500.)?,
            code: code(fields.next()?)?,
            day: daytime(fields.next()?)?,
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
    pub details: Forecast,
    pub page: usize,
    pub motion: bool,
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
        self.clear_forecast();
        self.status = if self.enabled {
            Status::Loading
        } else {
            Status::Off
        };
    }

    fn clear_forecast(&mut self) {
        self.details = Forecast::default();
        self.page = 0;
    }

    pub fn forecast(&mut self, id: &str, payload: &str) {
        let Some(report) = self.report.as_ref() else {
            return;
        };
        if id.parse::<u64>() != Ok(report.fetched) {
            return;
        }
        if let Some(details) = Forecast::parse(payload) {
            self.details = details;
            if (self.page == 5 && !self.details.has_details())
                || ((1..=4).contains(&self.page) && self.hours().is_none())
            {
                self.page = 0;
            }
        }
    }

    pub fn hours(&self) -> Option<&[Hour]> {
        if !(1..=4).contains(&self.page) {
            return None;
        }
        let start = (self.page - 1) * 6;
        self.details.hours.get(start..start + 6)
    }

    pub fn has_forecast(&self) -> bool {
        self.report.is_some() && (!self.details.hours.is_empty() || self.details.has_details())
    }

    fn following_page(&self) -> usize {
        if self.report.is_some() {
            if self.page < 4 && self.details.hours.len() == 24 {
                return self.page + 1;
            }
            if self.page < 5 && self.details.has_details() {
                return 5;
            }
        }
        0
    }

    pub fn next_page(&mut self) {
        self.page = self.following_page();
    }

    pub fn previous_page(&mut self) {
        self.page = match self.page {
            0 if self.details.has_details() => 5,
            0 | 5 if self.details.hours.len() == 24 => 4,
            2..=4 => self.page - 1,
            _ => 0,
        };
    }

    pub fn page_label(&self) -> &'static str {
        tr(match self.following_page() {
            1 => "逐小时",
            2..=4 => "下 6 小时",
            5 => "详情",
            _ => "三天",
        })
    }

    pub fn needs_animation(&self) -> bool {
        self.motion && self.status == Status::Ok && self.page == 0 && self.report.is_some()
    }

    pub fn update(&mut self, status: &str, data: &str, now: u64) {
        if !self.enabled {
            return;
        }
        let previous = self.report.take();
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
        if !matches!((&previous, &self.report), (Some(old), Some(new)) if old.city == new.city && old.fetched == new.fetched)
        {
            self.clear_forecast();
        }
        self.expire(now);
    }

    pub fn expire(&mut self, now: u64) -> bool {
        if self
            .report
            .as_ref()
            .is_some_and(|r| now.saturating_sub(r.fetched) >= 6 * 3600)
        {
            self.report = None;
            self.clear_forecast();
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
                if let Some(hours) = self.hours() {
                    for hour in hours {
                        text.push_str(&format!(
                            " · {} {} {}",
                            hour.time,
                            self.temp(hour.temp),
                            condition(hour.code)
                        ));
                        if let Some(rain) = hour.rain {
                            text.push_str(&format!(" {} {rain:.0}%", tr("降水概率")));
                        }
                    }
                } else if self.page == 5 {
                    for (name, time) in [
                        (tr("日出"), &self.details.sunrise),
                        (tr("日落"), &self.details.sunset),
                    ] {
                        if let Some(time) = time {
                            text.push_str(&format!(" · {name} {time}"));
                        }
                    }
                    if let Some(aqi) = self.details.aqi {
                        text.push_str(&format!(" · US AQI {aqi}"));
                    }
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

    fn hourly(air: &str) -> String {
        let mut data = format!("20700\t06:23\t18:02\t{air}");
        for i in 0..24 {
            let hour = (21 + i) % 24;
            let rain = if i == 0 { "-" } else { "13" };
            let day = u8::from((7..=18).contains(&hour));
            data.push_str(&format!("\t{hour:02}:00\t-1.5\t2\t{rain}\t{day}"));
        }
        data
    }

    #[test]
    fn weather_actions_match_each_available_combination() {
        use crate::tools::{Action, Panel, Tools};
        let mut t = Tools::default();
        let p = Panel::Weather;
        t.hub.weather.configure(true, false);
        t.hub.weather.update("ok", REPORT, NOW);
        for (details, cities, count) in [(false, 1, 2), (false, 2, 3), (true, 1, 3), (true, 2, 4)] {
            t.hub.weather_cities = cities;
            if details {
                t.hub.weather.forecast(&NOW.to_string(), &hourly("49"));
            }
            assert_eq!(t.hub.action_count(p), count);
            assert_eq!(t.hit(p, 250., 86.), details.then_some(Action::Button(2)));
            for i in 0..count {
                let x = 82. + (i as f64 + 0.5) * 348. / count as f64;
                assert_eq!(t.hit(p, x, 194.), Some(Action::Button(i)));
            }
            if cities > 1 {
                assert_eq!(t.hub.labels(p)[count - 1], tr("切换城市"));
            }
            if details {
                assert_eq!(t.hub.labels(p)[2], tr("逐小时"));
            }
        }
        t.hub.cursor = 3;
        t.hub.weather_cities = 1;
        t.hub.weather.clear();
        t.normalize_panel(p);
        assert_eq!(t.hub.cursor, 1);
        assert_eq!(t.hit(p, 250., 86.), None);
    }

    #[test]
    fn forecast_pages_follow_the_local_clock_and_ignore_late_updates() {
        let mut w = Weather::default();
        let stamp = NOW.to_string();
        w.configure(true, false);
        w.motion = true;
        w.update("ok", REPORT, NOW);
        assert!(w.needs_animation());
        assert!(!w.has_forecast());
        w.forecast("1799999999", &hourly("49"));
        assert!(!w.has_forecast());
        w.forecast(&stamp, &hourly("-"));
        assert!(w.has_forecast());
        assert_eq!(w.details.utc_offset, Some(20700));
        assert_eq!(w.page_label(), tr("逐小时"));
        w.next_page();
        assert!(!w.needs_animation());
        assert_eq!(w.hours().unwrap()[0].rain, None);
        assert_eq!(w.hours().unwrap()[3].time, "00:00");
        assert!(!w.hours().unwrap()[3].day);
        w.forecast(&stamp, &hourly("49"));
        assert_eq!(w.page, 1);
        assert_eq!(w.details.aqi, Some(49));
        for first in ["03:00", "09:00", "15:00"] {
            w.next_page();
            assert_eq!(w.hours().unwrap()[0].time, first);
            assert!(w.summary().contains(first));
        }
        w.next_page();
        assert_eq!(w.page, 5);
        assert!(w.summary().contains("06:23"));
        assert!(w.summary().contains("US AQI 49"));
        w.next_page();
        assert_eq!(w.page, 0);
        for page in (0..=5).rev() {
            w.previous_page();
            assert_eq!(w.page, page);
        }
        w.update("stale", REPORT, NOW + 30);
        assert!(!w.needs_animation());
        assert!(w.has_forecast());
        w.update("loading", "", NOW + 60);
        w.forecast(&stamp, &hourly("30"));
        assert!(!w.has_forecast());
        assert!(w.details.hours.is_empty());
    }

    #[test]
    fn optional_data_never_displaces_the_three_day_report() {
        let mut w = Weather::default();
        w.configure(true, false);
        w.update("ok", REPORT, NOW);
        let stamp = NOW.to_string();
        for data in [
            hourly("50").replace("21:00", "24:10"),
            hourly("50").replace("-1.5", "nan"),
            hourly("50").replace("\t13\t1", "\t13\t3"),
            hourly("50").strip_suffix("\t0").unwrap().to_string(),
            format!("{}\tbogus", hourly("50")),
            "-\t06:75\tA1:59\t501".into(),
        ] {
            w.forecast(&stamp, &data);
            assert!(!w.has_forecast());
            assert!(w.report.is_some());
        }
        w.forecast(&stamp, "-\t-\t-\t0");
        w.previous_page();
        assert_eq!(w.page, 5);
        assert_eq!(w.details.aqi, Some(0));
        w.previous_page();
        assert_eq!(w.page, 0);
        w.next_page();
        w.forecast(&stamp, "-\t-\t-\t-");
        assert_eq!(w.page, 0);
        assert!(!w.has_forecast());
        w.forecast(&stamp, &hourly("-").replace("06:23\t18:02", "-\t-"));
        w.previous_page();
        assert_eq!(w.page, 4);
        w.next_page();
        for _ in 0..5 {
            w.next_page();
        }
        assert_eq!(w.page, 0);
        w.next_page();
        assert!(w.expire(NOW + 21600));
        assert_eq!(w.page, 0);
        assert!(w.details.hours.is_empty());
        w.configure(false, false);
        w.forecast(&stamp, &hourly("83"));
        assert!(!w.has_forecast());
    }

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
