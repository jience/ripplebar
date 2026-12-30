//! Local, aggregate-only records from island-usage. Never inspect prompts or credentials.
use crate::i18n::tr;
use std::{
    fs,
    io::Read,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub const NAMES: [&str; 4] = ["Claude", "ChatGPT", "Gemini", "DeepSeek"];
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Manual,
    Session,
    Weekly,
    Spend,
    Context,
    Turns,
    BalanceCny,
    BalanceUsd,
    Requests,
    Tokens,
    Cny,
    Usd,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Record {
    pub unit: Unit,
    pub used: f64,
    pub limit: f64,
    pub reset: u64,
    pub updated: u64,
    pub weekly: Option<(f64, u64)>,
    pub history: [Option<f64>; 30],
}
impl Record {
    pub fn manual(value: f64) -> Self {
        Self {
            unit: Unit::Manual,
            used: value.clamp(0., 100.),
            limit: 100.,
            reset: 0,
            updated: 0,
            weekly: None,
            history: [None; 30],
        }
    }
    pub fn expired(self, at: u64) -> bool {
        self.reset > 0 && at >= self.reset
    }
    pub fn balance(self) -> bool {
        matches!(self.unit, Unit::BalanceCny | Unit::BalanceUsd)
    }
    pub fn has_period(self) -> bool {
        !self.balance() && !matches!(self.unit, Unit::Manual | Unit::Context)
    }
    pub fn overview(mut self, remaining: bool) -> Self {
        if remaining && !self.balance() {
            self.used = (self.limit - self.used).max(0.);
            self.weekly = self.weekly.map(|(p, until)| (100. - p, until));
        }
        self
    }
    pub fn percent(self) -> f64 {
        if self.balance() {
            0.
        } else {
            self.used / self.limit * 100.
        }
    }
    pub fn label(self) -> &'static str {
        tr(match self.unit {
            Unit::Manual => "手动记录",
            Unit::Session => "本轮额度",
            Unit::Weekly => "每周额度",
            Unit::Spend => "支出额度",
            Unit::Context => "上下文占用",
            Unit::Turns => "每日对话轮次",
            Unit::BalanceCny | Unit::BalanceUsd => "API 余额",
            Unit::Requests => "每日目标",
            Unit::Tokens => "Token",
            Unit::Cny | Unit::Usd => "API 月预算",
        })
    }
    pub fn amount(self, n: f64) -> String {
        match self.unit {
            Unit::Manual | Unit::Session | Unit::Weekly | Unit::Spend | Unit::Context => {
                format!("{n:.0}%")
            }
            Unit::Cny | Unit::BalanceCny => format!("¥{n:.2}"),
            Unit::Usd | Unit::BalanceUsd => format!("${n:.2}"),
            _ if n >= 1e6 => format!("{:.1}M", n / 1e6),
            _ if n >= 1e4 => format!("{:.1}k", n / 1e3),
            _ => format!("{n:.0}"),
        }
    }
    pub fn caption(self, i: usize) -> String {
        if i == 1 && matches!(self.unit, Unit::Session | Unit::Weekly) {
            format!("Codex · {}", self.label())
        } else {
            self.label().into()
        }
    }
    pub fn numbers(self) -> String {
        if self.balance() {
            self.amount(self.used)
        } else if matches!(
            self.unit,
            Unit::Session | Unit::Weekly | Unit::Manual | Unit::Spend | Unit::Context
        ) {
            format!(
                "{} {}",
                tr("剩余"),
                self.amount((self.limit - self.used).max(0.))
            )
        } else {
            format!("{} / {}", self.amount(self.used), self.amount(self.limit))
        }
    }
    pub fn countdown(self, at: u64) -> String {
        Self::until(self.reset, at)
    }
    pub fn until(reset: u64, at: u64) -> String {
        let m = reset.saturating_sub(at).div_ceil(60);
        if m >= 1440 {
            format!("{}d {}h", m / 1440, (m % 1440) / 60)
        } else {
            format!("{}h {:02}m", m / 60, m % 60)
        }
    }
    fn parse(input: &str, at: u64) -> Option<Self> {
        let mut fields = input.split_whitespace();
        let version = fields.next()?;
        if !matches!(version, "v1" | "v2") {
            return None;
        }
        let unit = match fields.next()? {
            "session" => Unit::Session,
            "weekly" => Unit::Weekly,
            "context" => Unit::Context,
            "spend" => Unit::Spend,
            "turns" => Unit::Turns,
            "balance_cny" => Unit::BalanceCny,
            "balance_usd" => Unit::BalanceUsd,
            "requests" => Unit::Requests,
            "tokens" => Unit::Tokens,
            "cny" => Unit::Cny,
            "usd" => Unit::Usd,
            _ => return None,
        };
        let number = |s: &str| s.parse::<f64>().ok().filter(|n| (0.0..=1e15).contains(n));
        let used = number(fields.next()?)?;
        let limit = number(fields.next()?)?;
        let reset = fields.next()?.parse::<u64>().ok()?;
        let updated = fields.next()?.parse::<u64>().ok()?;
        if limit < 0.000001
            || updated == 0
            || updated > at + 300
            || reset <= updated
            || reset > updated + 32 * 86400
            || (matches!(
                unit,
                Unit::Session | Unit::Weekly | Unit::Context | Unit::Spend
            ) && (limit != 100. || used > 100.))
        {
            return None;
        }
        let weekly = if version == "v2" {
            let percent = number(fields.next()?)?;
            let until = fields.next()?.parse::<u64>().ok()?;
            if unit != Unit::Session
                || percent > 100.
                || until <= updated
                || until > updated + 8 * 86400
            {
                return None;
            }
            (until > at).then_some((percent, until))
        } else {
            None
        };
        let mut history = [None; 30];
        for p in fields {
            let (day, value) = p.split_once('=')?;
            let day = day.parse::<u64>().ok()?;
            let age = (at / 86400).checked_sub(day)?;
            let value = number(value)?;
            if age < 30 {
                history[29 - age as usize] = Some(value);
            }
        }
        Some(Self {
            unit,
            used,
            limit,
            reset,
            updated,
            weekly,
            history,
        })
    }
}
fn load(root: &Path, name: &str, at: u64, auto: bool) -> Option<Record> {
    let path = root
        .join(name)
        .with_extension(if auto { "auto" } else { "usage" });
    let meta = fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > 2048 {
        return None;
    }
    let mut contents = String::new();
    fs::File::open(path)
        .ok()?
        .take(2049)
        .read_to_string(&mut contents)
        .ok()?;
    if contents.len() > 2048 {
        return None;
    }
    let record = Record::parse(&contents, at)?;
    // An old online reading can be stale long before its weekly window resets.
    if auto && matches!(name, "ChatGPT" | "DeepSeek") && at.saturating_sub(record.updated) >= 3600 {
        return None;
    }
    Some(record)
}
#[derive(Clone, Copy)]
pub struct Service {
    pub enabled: bool,
    pub auto: bool,
    pub manual: Option<f64>,
}
impl Default for Service {
    fn default() -> Self {
        Self {
            enabled: true,
            auto: false,
            manual: None,
        }
    }
}
/// Selectable entries on the overview. Provider logos in the setup prompt
/// are decorative, while the add-source card is an actual focus target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverviewItem {
    Setup,
    AddSource,
    Provider(usize),
}

#[derive(Default)]
pub struct Usage {
    pub system_summary: bool,
    pub limits: [f64; 4],
    pub order: [u8; 4],
    pub hide_empty: bool,
    pub reset_events: [bool; 4],
    pub services: [Service; 4],
    pub records: [Option<Record>; 4],
    pub failed: [bool; 4],
    pub list: bool,
    pub summary: bool,
    pub alerts: bool,
    pub threshold: f64,
    pub low_balance: [f64; 2],
    pub at: u64,
    above: [bool; 4],
}
impl Usage {
    pub fn rect(&self, slot: usize, item: OverviewItem) -> (f64, f64, f64, f64) {
        if item == OverviewItem::Setup {
            return (crate::model::CX - 68., 171., 136., 32.);
        }
        let (x, y, w, h) = if self.list {
            (78., 42. + 43. * slot as f64, 356., 43.)
        } else {
            (
                79. + 181. * (slot % 2) as f64,
                44. + 85. * (slot / 2) as f64,
                173.,
                77.,
            )
        };
        if item == OverviewItem::AddSource {
            (x, y + 3., w, h - 6.)
        } else {
            (x, y, w, h)
        }
    }
    pub fn configured(&self) -> bool {
        self.records.iter().any(Option::is_some)
            || self.services.iter().any(|s| s.enabled && s.auto)
    }
    pub fn overview_items(&self) -> impl Iterator<Item = OverviewItem> + '_ {
        let visible = self
            .visible()
            .take(if self.configured() { NAMES.len() } else { 0 });
        let count = visible.clone().count();
        let setup = if count == 0 {
            Some(OverviewItem::Setup)
        } else {
            (count < self.services.iter().filter(|s| s.enabled).count())
                .then_some(OverviewItem::AddSource)
        };
        visible.map(OverviewItem::Provider).chain(setup)
    }
    pub fn visible(&self) -> impl Iterator<Item = usize> + Clone + '_ {
        let mut order = [0, 1, 2, 3];
        order.sort_by_key(|&i| self.order[i]);
        let configured = self.configured();
        order.into_iter().filter(move |&i| {
            self.services[i].enabled
                && (!self.hide_empty
                    || !configured
                    || self.services[i].auto
                    || self.records[i].is_some())
        })
    }
    pub fn missing_label(&self, i: usize) -> &'static str {
        tr(if self.failed[i] {
            "同步失败"
        } else if self.records[i].is_some() {
            "记录已过期"
        } else if self.services[i].auto {
            "等待同步"
        } else {
            "暂无数据"
        })
    }
    pub fn describe(&self, item: OverviewItem, remaining: bool) -> String {
        let i = match item {
            OverviewItem::Setup => return tr("设置").into(),
            OverviewItem::AddSource => return tr("＋ 接入更多服务").into(),
            OverviewItem::Provider(i) => i,
        };
        let name = NAMES[i];
        let Some(record) = self.valid(i) else {
            return format!("{name} · {}", self.missing_label(i));
        };
        let r = record.overview(remaining);
        let value = if r.balance() {
            r.amount(r.used)
        } else {
            format!(
                "{} {:.0}%",
                tr(if remaining { "剩余" } else { "已用" }),
                r.percent().floor()
            )
        };
        let mut text = format!("{name} · {} · {value}", r.caption(i));
        if let Some((percent, _)) = r.weekly {
            text.push_str(&format!(" · {} {percent:.0}%", tr("每周额度")));
        }
        if self.failed[i] {
            text.push_str(&format!(" · {}", tr("上次同步失败")));
        }
        text
    }
    pub fn limit(&self, i: usize) -> f64 {
        if self.limits[i] > 0. {
            self.limits[i]
        } else {
            self.threshold
        }
    }
    pub fn valid(&self, i: usize) -> Option<Record> {
        let record = self.records[i]?;
        if !record.expired(self.at) {
            return Some(record);
        }
        let (used, reset) = record.weekly?;
        (reset > self.at).then_some(Record {
            unit: Unit::Weekly,
            used,
            reset,
            weekly: None,
            history: [None; 30],
            ..record
        })
    }
    pub fn alerting(&self, i: usize) -> bool {
        let Some(record) = self.valid(i) else {
            return false;
        };
        if record.balance() {
            let limit = self.low_balance[usize::from(record.unit == Unit::BalanceUsd)];
            return i == 3 && !self.failed[i] && limit > 0. && record.used <= limit;
        }
        record.percent() >= self.limit(i)
    }
    pub fn refresh(&mut self) -> Option<usize> {
        let root = std::env::var_os("XDG_STATE_HOME")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/state")))
            .map(|p| p.join("island"));
        self.read(root.as_deref(), now())
    }
    fn read(&mut self, root: Option<&Path>, at: u64) -> Option<usize> {
        let last = self.at;
        self.at = at;
        let mut alert = None;
        for (i, name) in NAMES.iter().enumerate() {
            let service = self.services[i];
            let previous = self.records[i];
            self.failed[i] = service.enabled
                && service.auto
                && matches!(i, 1 | 3)
                && root.is_some_and(|p| p.join(name).with_extension("failed").is_file());
            self.records[i] = if !service.enabled {
                None
            } else if let Some(n) = service.manual {
                Some(Record::manual(n))
            } else {
                root.and_then(|path| load(path, name, at, service.auto))
            };
            self.reset_events[i] = service.enabled
                && previous.is_some_and(|r| r.has_period() && !r.expired(last) && r.expired(at));
            let high = self.alerting(i);
            if self.alerts
                && high
                && (!self.above[i] || previous.is_some_and(|r| !r.expired(last) && r.expired(at)))
            {
                alert = Some(i);
            }
            self.above[i] = high;
        }
        alert
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weekly_snapshot_survives_session_reset_without_reusing_the_chart() {
        let s = "v2 session 42 100 1450 1000 67 17000 0=50";
        let r = Record::parse(s, 1200).unwrap();
        assert_eq!(r.weekly, Some((67., 17000)));
        assert_eq!(r.overview(true).weekly, Some((33., 17000)));
        let mut u = Usage {
            at: 1450,
            ..Usage::default()
        };
        u.records[0] = Some(r);
        let w = u.valid(0).unwrap();
        assert_eq!(w.unit, Unit::Weekly);
        assert_eq!(w.used, 67.);
        assert!(w.history.iter().all(Option::is_none));
        u.at = 17000;
        assert!(u.valid(0).is_none());
        assert!(Record::parse("v2 session 2 100 3000 1000 101 4000", 1200).is_none());
    }
    #[test]
    fn balance_alert_rearms_after_recharge_and_uses_only_matching_currency() {
        let path = std::env::temp_dir().join(format!("ripple-balance-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let mut u = Usage {
            alerts: true,
            threshold: 80.,
            low_balance: [20., 3.],
            ..Usage::default()
        };
        u.services[3].auto = true;
        for (unit, amount, want) in [
            ("usd", 5, None),
            ("cny", 5, Some(3)),
            ("cny", 2, None),
            ("cny", 35, None),
            ("cny", 20, Some(3)),
            ("usd", 6, None),
            ("usd", 2, Some(3)),
        ] {
            fs::write(
                path.join("DeepSeek.auto"),
                format!("v1 balance_{unit} {amount} 1 4000 1000"),
            )
            .unwrap();
            assert_eq!(u.read(Some(&path), 1001), want);
        }
        u.low_balance = [0.; 2];
        assert!(!u.alerting(3));
        fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn balances_are_absolute_and_never_raise_percentage_or_reset_alerts() {
        let root = std::env::temp_dir().join(format!("island-auto-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut usage = Usage {
            hide_empty: true,
            alerts: true,
            threshold: 80.,
            ..Usage::default()
        };
        usage.services[3].auto = true;
        fs::write(root.join("DeepSeek.usage"), "v1 tokens 2 100 86400 100").unwrap();
        assert_eq!(usage.read(Some(&root), 100), None);
        assert!(usage.configured());
        assert_eq!(usage.visible().collect::<Vec<_>>(), [3]);
        assert!(usage.valid(3).is_none());
        fs::write(
            root.join("DeepSeek.auto"),
            "v1 balance_cny 122.48 1 3700 100 0=122.48",
        )
        .unwrap();
        assert_eq!(usage.read(Some(&root), 100), None);
        let record = usage.valid(3).unwrap();
        assert_eq!(record.overview(true).numbers(), "¥122.48");
        assert_eq!(record.history[29], Some(122.48));
        assert_eq!(usage.read(Some(&root), 3700), None);
        assert!(!usage.reset_events[3]);
        assert!(usage.valid(3).is_none());
        usage.services[3].auto = false;
        usage.services[1].auto = true;
        fs::write(root.join("ChatGPT.auto"), "v1 weekly 99 100 604800 100").unwrap();
        assert_eq!(usage.read(Some(&root), 3700), None);
        assert!(usage.valid(1).is_none());
        assert_eq!(usage.valid(3).unwrap().unit, Unit::Tokens);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn expires_and_keeps_gaps() {
        let r = Record::parse("v1 cny 24 30 880000 864000 8=5.5 10=2", 864000).unwrap();
        assert_eq!(r.percent(), 80.);
        assert_eq!(
            r.history[23..],
            [None, None, None, None, Some(5.5), None, Some(2.)]
        );
        assert!(r.expired(880000));
        for bad in [
            "",
            "v1 session NaN 100 100 12",
            "v1 usd 2 0 100 20",
            "v1 weekly 130 100 200 50",
            "v1 cny 1 2 200 50 prompt",
        ] {
            assert!(Record::parse(bad, 100).is_none());
        }
    }
    #[test]
    fn monthly_history_honours_limits_and_keeps_service_ids() {
        let r = Record::parse("v1 cny 9 30 4000000 3456000 10=5 11=4 40=1", 3456000).unwrap();
        assert_eq!(r.history[0], Some(4.));
        assert_eq!(r.history[29], Some(1.));
        assert_eq!(r.history.iter().flatten().count(), 2);
        let mut usage = Usage {
            hide_empty: true,
            alerts: true,
            threshold: 90.,
            order: [2, 3, 1, 4],
            limits: [60., 0., 0., 0.],
            ..Usage::default()
        };
        usage.services[0].manual = Some(70.);
        usage.services[2].manual = Some(85.);
        assert_eq!(usage.read(None, 100), Some(0));
        assert_eq!(usage.visible().collect::<Vec<_>>(), [2, 0]);
        assert_eq!(usage.read(None, 101), None);
    }

    #[test]
    fn alerts_only_on_crossing_and_respect_hidden_services() {
        let mut u = Usage {
            threshold: 80.,
            alerts: true,
            ..Usage::default()
        };
        u.services[0].manual = Some(80.);
        assert_eq!(u.read(None, 1), Some(0));
        assert_eq!(u.read(None, 2), None);
        u.services[0].manual = Some(20.);
        assert_eq!(u.read(None, 3), None);
        u.services[0].manual = Some(88.);
        assert_eq!(u.read(None, 4), Some(0));
        u.services[0].enabled = false;
        assert_eq!(u.read(None, 5), None);
        assert!(u.valid(0).is_none());
        assert_eq!(u.visible().collect::<Vec<_>>(), vec![1, 2, 3]);
    }
}
