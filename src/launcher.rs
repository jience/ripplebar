//! Launcher entries come from the verified GNOME Shell channel. Shell owns
//! application lookup, activation and persistence. Rust owns layout and drag state.
use crate::{art::Art, model::CX, native::Ptr};

const CAPACITY: usize = 6;
pub const TILE_WIDTH: f64 = 112.;
pub const TILE_HEIGHT: f64 = 70.;

pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub icon: Option<Art>,
}

#[derive(Default)]
pub struct Launcher {
    pub entries: Vec<AppEntry>,
    pub drag: Option<(usize, f64, f64)>,
}

fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && !matches!(s, "." | "..")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
}

fn valid_id(id: &str) -> bool {
    id.len() <= 255
        && id.strip_suffix(".desktop").is_some_and(valid_name)
        && id.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
}

impl Launcher {
    pub fn clear(&mut self) {
        self.drag = None;
        self.entries.clear();
    }

    pub fn add(&mut self, display: Ptr, id: &str, data: &str) {
        if self.entries.len() >= CAPACITY
            || !valid_id(id)
            || self.entries.iter().any(|entry| entry.id == id)
        {
            return;
        }
        let Some((name, image)) = data.split_once('\n') else {
            return;
        };
        let name = name.trim();
        if name.is_empty()
            || name.chars().count() > 64
            || data.chars().any(|c| c != '\n' && c.is_control())
            || image.contains('\n')
        {
            return;
        }
        // Theme names and native FileIcon paths only. Do not resolve URLs.
        let icon = if !display.is_null() && (valid_name(image) || image.starts_with('/')) {
            Art::icon(display, image)
        } else {
            None
        };
        self.entries.push(AppEntry {
            id: id.into(),
            name: name.into(),
            icon,
        });
    }

    /// Centers in the same 512-unit panel coordinates used by the renderer.
    pub fn center(&self, index: usize) -> (f64, f64) {
        let columns = self.entries.len().min(3) as f64;
        let x = CX + ((index % 3) as f64 - (columns - 1.) / 2.) * 120.;
        let y = if self.entries.len() <= 3 {
            116.
        } else {
            80. + (index / 3) as f64 * 77.
        };
        (x, y)
    }

    pub fn hit(&self, x: f64, y: f64) -> Option<usize> {
        (0..self.entries.len()).find(|&i| {
            let (cx, cy) = self.center(i);
            (x - cx).abs() < TILE_WIDTH / 2. && (y - cy).abs() < TILE_HEIGHT / 2.
        })
    }

    pub fn reorder(&mut self, from: usize, to: usize) -> Option<String> {
        self.drag = None;
        if from == to || from >= self.entries.len() || to >= self.entries.len() {
            return None;
        }
        let moving = self.entries.remove(from);
        self.entries.insert(to, moving);
        Some(
            self.entries
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>()
                .join(","),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::NIL;

    #[test]
    fn launcher_rejects_invalid_entries_and_caps_the_grid() {
        let mut launcher = Launcher::default();
        for id in [
            "",
            "file:///x.desktop",
            "foo",
            "org.example;bar.desktop",
            ".desktop",
        ] {
            launcher.add(NIL, id, "Example\ntest");
        }
        launcher.add(NIL, "app.desktop", "\ntest");
        launcher.add(NIL, "app.desktop", "Example\na\nb");
        assert!(launcher.entries.is_empty());
        for i in 0..8 {
            let id = format!("org.example.App{i}.desktop");
            launcher.add(NIL, &id, "示例\nexample");
            launcher.add(NIL, &id, "Duplicate\n");
        }
        assert_eq!(launcher.entries.len(), 6);
        assert_eq!(launcher.entries[0].name, "示例");
        assert_eq!(launcher.hit(196., 80.), None);
        assert_eq!(launcher.hit(136., 118.), None);
        assert_eq!(launcher.hit(376., 157.), Some(5));
        assert_eq!(launcher.hit(376., 25.), None);
    }

    #[test]
    fn launcher_drop_inserts_at_target_and_cancel_preserves_order() {
        let mut l = Launcher::default();
        for id in ["a.desktop", "b.desktop", "c.desktop"] {
            l.add(NIL, id, "Name\n");
        }
        assert_eq!(l.hit(CX, 116.), Some(1));
        l.drag = Some((0, 376., 116.));
        assert_eq!(
            l.reorder(0, 2).as_deref(),
            Some("b.desktop,c.desktop,a.desktop")
        );
        assert!(l.drag.is_none());
        assert_eq!(l.reorder(3, 0), None);
        assert_eq!(l.reorder(1, 1), None);
        assert_eq!(l.entries[0].id, "b.desktop");
        l.drag = Some((1, CX, 116.));
        l.clear();
        assert!(l.entries.is_empty() && l.drag.is_none());
    }

    #[test]
    fn launcher_hit_maps_into_dual_islands_after_display_scaling() {
        use crate::model::{Hit, Mode, Ui};
        use crate::tools::{Action, Panel, Tools};
        let mut tools = Tools::default();
        assert_eq!(tools.hit(Panel::Launcher, CX, 148.), Some(Action::Settings));
        for i in 0..6 {
            tools
                .launcher
                .add(NIL, &format!("test{i}.desktop"), "Name\n");
        }
        let mut ui = Ui {
            allowed: true,
            panel: Some(Panel::Launcher),
            ..Ui::default()
        };
        ui.prefs.scale = 1.6;
        tools.hub.focus.started = true;
        let mode = ui.update_view(1., false, Some(&tools.hub)).0;
        assert_eq!(mode, Mode::Panel(Panel::Launcher));
        let p = ui.prefs.surface().project(ui.motion.shape);
        let at = |x, y| {
            let (local_x, local_y) = p.coords(p.x(x), y * p.scale);
            ui.surface_hit(&tools, mode, 1., local_x, local_y)
        };
        for index in 0..6 {
            let (x, y) = tools.launcher.center(index);
            // The main card starts at x=0 and y=8 in the paired layout.
            assert_eq!(at(x - 60., y + 8.), Some(Hit::Tool(Action::Launch(index))));
        }
        assert_eq!(at(398., 88.), None);
    }
}
