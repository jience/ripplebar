//! Linux desktop counters. Sampled only while a monitor view is visible.
use std::{collections::VecDeque, fs};

#[derive(Default, Clone, Copy)]
struct Counters {
    cpu: Option<(u64, u64)>,
    net: Option<(u64, u64)>,
    at: f64,
}

#[derive(Default, Clone, Copy)]
pub struct Sample {
    pub cpu: Option<f64>,
    pub memory: Option<(f64, f64)>,
    pub rates: Option<(f64, f64)>,
}

#[derive(Default)]
pub struct Monitor {
    previous: Option<Counters>,
    pub history: VecDeque<Sample>,
}

fn cpu(input: &str) -> Option<(u64, u64)> {
    let mut parts = input.lines().next()?.split_whitespace();
    if parts.next()? != "cpu" {
        return None;
    }
    // guest and guest_nice are already included in user and nice.
    let values = parts
        .take(8)
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    Some((
        values.iter().sum(),
        values.get(3)? + values.get(4).copied().unwrap_or(0),
    ))
}
fn memory(input: &str) -> Option<(f64, f64)> {
    let field = |label: &str| {
        input
            .lines()
            .find_map(|line| line.strip_prefix(label))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()
    };
    let total = field("MemTotal:")?;
    let used = total.checked_sub(field("MemAvailable:")?)?;
    (total > 0).then_some((used as f64 / 1048576., total as f64 / 1048576.))
}
fn net(input: &str) -> Option<(u64, u64)> {
    let mut sums = None;
    for line in input.lines() {
        let Some((iface, data)) = line.split_once(':') else {
            continue;
        };
        let name = iface.trim();
        if name == "lo"
            || name.starts_with("veth")
            || name.starts_with("docker")
            || name.starts_with("br-")
        {
            continue;
        }
        let mut fields = data.split_whitespace();
        let rx = fields.next()?.parse::<u64>().ok()?;
        let tx = fields.nth(7)?.parse::<u64>().ok()?;
        let (r, t) = sums.get_or_insert((0, 0));
        *r += rx;
        *t += tx;
    }
    sums
}

impl Monitor {
    pub fn sample(&mut self, now: f64) {
        let read = |name| fs::read_to_string(name).unwrap_or_default();
        self.record(
            Counters {
                cpu: cpu(&read("/proc/stat")),
                net: net(&read("/proc/net/dev")),
                at: now,
            },
            memory(&read("/proc/meminfo")),
        );
    }

    fn record(&mut self, value: Counters, memory: Option<(f64, f64)>) {
        let old = self.previous.replace(value);
        let cpu = old.and_then(|v| {
            let (prev, pi) = v.cpu?;
            let (total, idle) = value.cpu?;
            let dt = total.checked_sub(prev)?;
            let busy = dt.checked_sub(idle.checked_sub(pi)?)?;
            (dt > 0).then(|| busy as f64 / dt as f64)
        });
        let rates = old.and_then(|v| {
            let (rx, tx) = value.net?;
            let (pr, pt) = v.net?;
            let dt = value.at - v.at;
            if dt <= 0. {
                return None;
            }
            Some((
                rx.checked_sub(pr)? as f64 / dt,
                tx.checked_sub(pt)? as f64 / dt,
            ))
        });
        if self.history.len() >= 40 {
            self.history.pop_front();
        }
        self.history.push_back(Sample { cpu, memory, rates });
    }
    pub fn last(&self) -> Sample {
        self.history.back().copied().unwrap_or_default()
    }
    pub fn pause(&mut self) {
        self.previous = None;
        self.history.clear();
    }
}
pub fn rate(v: Option<f64>) -> String {
    match v {
        Some(x) if x >= 1048576. => format!("{:.1} MB/s", x / 1048576.),
        Some(x) if x >= 1024. => format!("{:.0} KB/s", x / 1024.),
        Some(x) => format!("{:.0} B/s", x),
        None => "—".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counters_and_reset() {
        assert_eq!(cpu("cpu 10 10 10 45 5 10 5 5 12 23"), Some((100, 50)));
        assert_eq!(
            memory("MemTotal: 2097152 kB\nMemAvailable: 524288 kB"),
            Some((1.5, 2.))
        );
        assert_eq!(
            net("lo: 88 0 0 0 0 0 0 0 88\n eth0: 20 0 0 0 0 0 0 0 3"),
            Some((20, 3))
        );
        let mut m = Monitor::default();
        let v = Counters {
            at: 3.,
            cpu: Some((100, 50)),
            net: Some((500, 100)),
        };
        m.record(v, None);
        assert!(m.last().cpu.is_none() && m.last().rates.is_none());
        m.record(
            Counters {
                at: 5.,
                cpu: Some((200, 75)),
                net: Some((800, 160)),
            },
            None,
        );
        assert_eq!(m.last().cpu, Some(0.75));
        assert_eq!(m.last().rates, Some((150., 30.)));
        m.record(v, None);
        assert!(m.last().rates.is_none() && m.last().cpu.is_none());
        m.pause();
        assert!(m.history.is_empty());
    }
    #[test]
    fn linux_proc_sample() {
        let mut m = Monitor::default();
        m.sample(1.);
        assert!(m.last().memory.is_some());
        assert!(m.previous.unwrap().cpu.is_some());
        assert!(net("no devices").is_none());
        assert_eq!(rate(Some(2097152.)), "2.0 MB/s");
    }
}
