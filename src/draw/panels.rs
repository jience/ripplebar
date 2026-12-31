use super::*;
use crate::monitor::rate;
use crate::tools::{Action, PAGE};
mod files;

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
        if !self.mist() && self.tools.hub.style.theme != crate::hub::Theme::Adaptive {
            c.glow(
                CX - 105.,
                -7.,
                160.,
                if panel == Panel::Files { CYAN } else { LILAC },
                self.glow * 0.25,
            );
        }
        self.navigation(c, panel);
        if self.tools.hub.more_cursor.is_some() {
            self.more_menu(c, panel);
            return;
        }
        let style = &self.tools.hub.style;
        let elapsed = (self.time - style.changed) * style.speed;
        if let Some(old) = style.previous_panel.filter(|old| {
            self.motion_enabled()
                && !self.tools.hub.sharing
                && (0. ..0.23).contains(&elapsed)
                && !matches!(old, Panel::Detail(_))
                && *old != panel
        }) {
            let u = elapsed / 0.23;
            let t = u * u * (3. - 2. * u);
            for (page, offset, alpha) in [(old, -t, 1. - t), (panel, 1. - t, t)] {
                unsafe {
                    cairo_save(c.0);
                    cairo_rectangle(c.0, 63., 42., 386., 184.);
                    cairo_clip(c.0);
                    cairo_push_group(c.0);
                    cairo_translate(c.0, style.direction * 28. * offset, 0.);
                    self.panel_content(c, page);
                    cairo_pop_group_to_source(c.0);
                    cairo_paint_with_alpha(c.0, alpha);
                    cairo_restore(c.0);
                }
            }
        } else {
            self.panel_content(c, panel);
        }
    }
    fn panel_content(&self, c: &Canvas, panel: Panel) {
        match panel {
            Panel::Files => self.files(&Canvas(c.0, false)),
            Panel::Monitor => self.monitor(c),
            Panel::Usage => self.usage_overview(c),
            Panel::Launcher => self.launcher(c),
            Panel::Dashboard => self.dashboard_panel(&Canvas(c.0, false)),
            Panel::Inbox => self.inbox_panel(c),
            Panel::Music => self.music_sources(c),
            _ => self.workspace(c, panel),
        }
    }

    fn files(&self, c: &Canvas) {
        let s = &self.tools.shelf;
        let layout = self.tools.file_layout();
        let (text, dim, accent) = self.file_ink(layout);
        if let Some(path) = s.preview.and_then(|i| s.paths.get(i)) {
            if let Some(pic) = self.tools.hub.thumb.get(path) {
                c.picture(Some(pic), CX - 68., 44., 136., Picture::Music);
            } else if !s.preview_lines.is_empty() {
                c.color(text, 0.075);
                c.round(80., 46., 352., 131., 12.);
                c.fill();
                c.color(text, 0.9);
                for (i, line) in s.preview_lines.iter().enumerate() {
                    c.text(line, 92., 62. + 19. * i as f64, 328., 12., false);
                }
            } else if layout != crate::tools::FileLayout::Classic {
                self.file_icon(c, path, CX, 111., 2.25);
            } else {
                c.color(accent, 1.);
                c.centered(
                    path.extension().and_then(|v| v.to_str()).unwrap_or("…"),
                    CX,
                    89.,
                    306.,
                    26.,
                    true,
                );
            }
            c.color(text, 1.);
            c.centered(&path.to_string_lossy(), CX, 199., 338., 12., false);
            return;
        }
        if s.paths.is_empty() {
            if !s.undo.is_empty() {
                self.actions(c, Panel::Files);
            }
            c.color(accent, if s.dragging { 0.19 } else { 0.065 });
            c.round(CX - 166., 51., 332., 104., 19.);
            c.fill();
            c.color(accent, 1.);
            c.pill(CX - 1.3, 63., 2.6, 16.);
            c.polygon(&[(CX - 7., 73.), (CX + 7., 73.), (CX, 81.)]);
            c.pill(CX - 11., 84., 22., 2.);
            c.color(text, 1.);
            c.centered(tr("拖入文件或文件夹"), CX, 105., 300., 15., true);
            c.color(dim, 1.);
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
        if layout != crate::tools::FileLayout::Classic {
            self.file_collection(c, layout);
            self.actions(c, Panel::Files);
            return;
        }
        for (slot, path) in s.paths.iter().skip(s.page * PAGE).take(PAGE).enumerate() {
            let x = CX - 167. + slot as f64 * 86.;
            let selected = s.selected.contains(path);
            unsafe {
                cairo_save(c.0);
            }
            if self.animate
                && self.tools.hub.style.added > 0.
                && !self.tools.hub.style.lite
                && s.page * PAGE + slot + 1 == s.paths.len()
            {
                let t = (self.time - self.tools.hub.style.added) / 0.28;
                if (0. ..1.).contains(&t) {
                    let scale = 1. - 0.48 * (1. - t).powi(3);
                    unsafe {
                        cairo_translate(c.0, x + 38., 92. - 37. * (1. - t).powi(2));
                        cairo_scale(c.0, scale, scale);
                        cairo_translate(c.0, -x - 38., -92.);
                    }
                }
            }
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
            c.color(
                if selected { accent } else { text },
                if selected {
                    0.24
                } else if self.tools.hub.keyboard && self.tools.hub.cursor == slot {
                    0.18
                } else {
                    0.075
                },
            );
            c.round(x, 54., 76., 77., 12.);
            c.fill();
            if let Some(pic) = self.tools.hub.thumb.get(path) {
                c.picture(Some(pic), x + 18., 61., 40., Picture::Music);
            } else {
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
            }
            if self.shape.layout == Layout::Vinyl {
                c.color((0.03, 0.03, 0.035), 1.);
                c.pill(x + 4., 98., 68., 6.);
                c.color(AMBER, 0.76);
                c.pill(x + 9., 102., 58., 1.);
            }
            if s.pinned.contains(path) || selected {
                c.color(accent, 1.);
                c.text(
                    if s.pinned.contains(path) {
                        "★"
                    } else {
                        "✓"
                    },
                    x + 5.,
                    64.,
                    18.,
                    13.,
                    true,
                );
            }
            c.color(text, 0.96);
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
            let index = s.page * PAGE + slot;
            let hot = self.hot == Some(Hit::Tool(Action::Remove(index)));
            if hot
                || self.hot == Some(Hit::Tool(Action::Tile(index)))
                || (self.tools.hub.keyboard && self.tools.hub.cursor == slot)
            {
                c.color(text, if hot { 1. } else { 0.68 });
                c.text("×", x + 59., 64., 16., 14., false);
            }
            unsafe {
                cairo_restore(c.0);
            }
        }
        c.color(dim, 1.);
        let count = if s.selected.is_empty() {
            format!("{} {}", s.paths.len(), tr("项"))
        } else {
            format!("✓ {} / {}", s.selected.len(), s.paths.len())
        };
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
                text
            } else {
                dim
            },
            1.,
        );
        c.centered(tr("清空"), s.clear_center(), 151., 60., 12., false);
        if s.pages() > 1 {
            c.color(text, if s.page > 0 { 1. } else { 0.35 });
            c.text("‹", CX + 75., 149., 18., 20., false);
            c.color(dim, 1.);
            c.text(
                &format!("{}/{}", s.page + 1, s.pages()),
                CX + 100.,
                151.,
                42.,
                12.,
                false,
            );
            c.color(text, if s.page + 1 < s.pages() { 1. } else { 0.35 });
            c.text("›", CX + 145., 149., 18., 20., false);
        }
        self.actions(c, Panel::Files);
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
