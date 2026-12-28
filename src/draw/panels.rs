use super::*;
use crate::monitor::rate;
use crate::tools::{Action, PAGE};

const CYAN: Rgb = (0.45, 0.85, 1.);
const LILAC: Rgb = (0.76, 0.65, 1.);
const GREEN: Rgb = (0.39, 0.9, 0.68);

fn percent(ratio: Option<f64>) -> String {
    ratio.map_or("—".into(), |v| format!("{:.0}%", v * 100.))
}

impl View<'_> {
    pub(super) fn panel(&self, c: &Canvas, panel: Panel) {
        if let Panel::Detail(i) = panel {
            self.usage_detail(c, i);
            return;
        }
        c.glow(
            CX - 105.,
            -7.,
            160.,
            if panel == Panel::Files { CYAN } else { LILAC },
            self.glow * 0.25,
        );
        for (x, tab, label) in [
            (79., Panel::Files, "文件暂存"),
            (162., Panel::Monitor, "系统监控"),
            (247., Panel::Usage, "AI 用量"),
        ] {
            let selected = panel == tab;
            c.color(
                WHITE,
                if selected {
                    0.16
                } else if self.hot == Some(Hit::Tool(Action::Select(tab))) {
                    0.09
                } else {
                    0.
                },
            );
            c.pill(x, 8., 80., 27.);
            c.color(if selected { WHITE } else { DIM }, 1.);
            c.centered(tr(label), x + 40., 21., 78., 12.6, selected);
        }
        for (x, w, action, label) in [
            (336., 66., Action::Settings, "设置"),
            (408., 26., Action::Close, "×"),
        ] {
            let hot = self.hot == Some(Hit::Tool(action));
            c.color(WHITE, if hot { 0.2 } else { 0.075 });
            c.pill(x, 8., w, 26.);
            c.color(if hot { WHITE } else { DIM }, 1.);
            c.centered(
                tr(label),
                x + w / 2.,
                20.,
                w,
                if label == "设置" { 12. } else { 18. },
                false,
            );
        }
        match panel {
            Panel::Files => self.files(c),
            Panel::Monitor => self.monitor(c),
            Panel::Usage => self.usage_overview(c),
            Panel::Detail(_) => unreachable!(),
        }
    }

    fn files(&self, c: &Canvas) {
        let s = &self.tools.shelf;
        if s.paths.is_empty() {
            c.color(CYAN, 0.065);
            c.round(CX - 166., 51., 332., 104., 19.);
            c.fill();
            c.color(CYAN, 1.);
            c.pill(CX - 1.3, 63., 2.6, 16.);
            c.polygon(&[(CX - 7., 73.), (CX + 7., 73.), (CX, 81.)]);
            c.pill(CX - 11., 84., 22., 2.);
            c.color(WHITE, 1.);
            c.centered(tr("拖入文件或文件夹"), CX, 105., 300., 15., true);
            c.color(DIM, 1.);
            if s.feedback.is_empty() {
                c.centered(
                    tr("拖到其他窗口即可复制，原文件保留"),
                    CX,
                    130.,
                    310.,
                    12.,
                    false,
                );
            } else {
                c.centered(&s.feedback, CX, 130., 310., 12., false);
            }
            return;
        }
        for (slot, path) in s.paths.iter().skip(s.page * PAGE).take(PAGE).enumerate() {
            let x = CX - 167. + slot as f64 * 86.;
            let ext = path
                .extension()
                .and_then(|v| v.to_str())
                .unwrap_or("")
                .to_uppercase();
            let (label, col) = match ext.as_str() {
                "PNG" | "JPG" | "JPEG" | "WEBP" | "GIF" => (ext.as_str(), LILAC),
                "PDF" => ("PDF", (1., 0.53, 0.45)),
                "DOCX" | "DOC" | "TXT" | "MD" => (ext.as_str(), CYAN),
                "XLS" | "XLSX" | "CSV" => (ext.as_str(), GREEN),
                "" => ("· · ·", AMBER),
                _ => (ext.as_str(), (0.98, 0.76, 0.4)),
            };
            c.color(WHITE, 0.075);
            c.round(x, 54., 76., 77., 12.);
            c.fill();
            c.color(col, 0.17);
            c.round(x + 16., 66., 44., 32., 7.);
            c.fill();
            c.color(col, 1.);
            c.text(
                label,
                x + 38. - (label.len().min(5) as f64 * 3.4),
                82.,
                39.,
                10.,
                true,
            );
            c.color(WHITE, 0.96);
            c.text(
                &path
                    .file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy(),
                x + 5.,
                114.,
                66.,
                11.,
                false,
            );
            let hot = self.hot == Some(Hit::Tool(Action::Remove(s.page * PAGE + slot)));
            c.color(WHITE, if hot { 1. } else { 0.68 });
            c.text("×", x + 59., 64., 16., 14., false);
        }
        c.color(DIM, 1.);
        let count = format!("{} {}", s.paths.len(), tr("项"));
        c.text(
            if s.feedback.is_empty() {
                &count
            } else {
                &s.feedback
            },
            CX - 158.,
            151.,
            105.,
            11.,
            false,
        );
        c.color(
            if self.hot == Some(Hit::Tool(Action::Clear)) {
                WHITE
            } else {
                DIM
            },
            1.,
        );
        c.text(tr("清空"), CX - 42., 151., 42., 12., false);
        c.color(WHITE, if s.page > 0 { 1. } else { 0.35 });
        c.text("‹", CX + 75., 149., 18., 20., false);
        c.color(DIM, 1.);
        c.text(
            &format!("{}/{}", s.page + 1, s.pages()),
            CX + 100.,
            151.,
            42.,
            12.,
            false,
        );
        c.color(WHITE, if s.page + 1 < s.pages() { 1. } else { 0.35 });
        c.text("›", CX + 145., 149., 18., 20., false);
    }

    fn monitor(&self, c: &Canvas) {
        let m = &self.tools.monitor;
        let sample = m.last();
        let memory = sample.memory.map(|(used, total)| used / total);
        for (x, title, color, ratio) in [
            (CX - 167., "CPU", CYAN, sample.cpu),
            (CX + 5., "内存", LILAC, memory),
        ] {
            c.color(WHITE, 0.065);
            c.round(x, 48., 162., 76., 14.);
            c.fill();
            c.color(color, 1.);
            c.text(tr(title), x + 12., 64., 76., 12., true);
            c.color(WHITE, 1.);
            c.text(&percent(ratio), x + 91., 65., 65., 17., true);
            if title == "CPU" {
                for i in 0..40 {
                    let p = m.history.iter().rev().nth(i).and_then(|s| s.cpu);
                    let h = p.unwrap_or_default().clamp(0., 1.) * 30. + 2.;
                    c.color(color, if p.is_some() { 0.93 } else { 0.2 });
                    c.pill(x + 147. - 3.45 * i as f64, 113. - h, 2.1, h);
                }
            } else {
                c.color(DIM, 1.);
                let amount = sample.memory.map_or(tr("不可用").into(), |(u, t)| {
                    format!("{u:.1} / {t:.1} GiB")
                });
                c.text(&amount, x + 12., 89., 139., 11., false);
                c.color(WHITE, 0.15);
                c.pill(x + 12., 106., 137., 5.);
                c.color(color, 1.);
                c.pill(x + 12., 106., 137. * ratio.unwrap_or_default(), 5.);
            }
        }
        for (x, key, col, v) in [
            (CX - 156., "↓ 下载", GREEN, sample.rates.map(|n| n.0)),
            (CX + 16., "↑ 上传", CYAN, sample.rates.map(|n| n.1)),
        ] {
            c.color(col, 1.);
            c.text(tr(key), x, 148., 51., 12., true);
            c.color(WHITE, 1.);
            c.text(&rate(v), x + 52., 148., 98., 12., false);
        }
    }

    pub(super) fn summary(&self, c: &Canvas) {
        let s = self.tools.monitor.last();
        c.glow(CX - 112., 14., 80., CYAN, self.glow * 0.25);
        for (x, col, label) in [
            (CX - 131., CYAN, format!("CPU {}", percent(s.cpu))),
            (
                CX - 44.,
                LILAC,
                format!("{} {}", tr("内存"), percent(s.memory.map(|(u, t)| u / t))),
            ),
            (CX + 41., GREEN, format!("↓ {}", rate(s.rates.map(|r| r.0)))),
        ] {
            c.color(col, 1.);
            c.text(&label, x, 19., if x > CX { 98. } else { 84. }, 12., true);
        }
    }
}
