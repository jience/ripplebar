use crate::hub::{Hub, Theme};
use crate::i18n::tr;
use crate::model::CX;
use crate::monitor::Monitor;
use crate::usage::OverviewItem;
use std::{collections::BTreeMap, path::PathBuf};

#[cfg(test)]
mod files_tests;

pub const PAGE: usize = 4;
const CAP: usize = 40;
pub(crate) const PANEL_HEADER_Y: std::ops::Range<f64> = 4. ..42.;
pub(crate) const PANEL_PIN_X: f64 = 388.;
pub(crate) const PANEL_SETTINGS_X: f64 = 420.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Files,
    Monitor,
    Usage,
    Detail(usize),
    Focus,
    Clipboard,
    Inbox,
    Devices,
    Agenda,
    Transfers,
    Music,
    Launcher,
    Weather,
    Dashboard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Select(Panel),
    More,
    Settings,
    Close,
    Remove(usize),
    Clear,
    Prev,
    Next,
    Button(usize),
    Row(usize),
    Star(usize),
    Tile(usize),
    Undo,
    Pin,
    Preview,
    CopyPath,
    History,
    Launch(usize),
    Hold,
    Shuffle,
    Repeat,
    ToggleFocus,
    ShowPlayer,
    Source(isize),
    Later(u32, u8),
    Inbox(crate::inbox::Command),
}
#[derive(Default)]
pub struct Shelf {
    pub paths: Vec<PathBuf>,
    // Metadata captured during admission. A directory has no single file size.
    pub sizes: BTreeMap<PathBuf, Option<u64>>,
    pub page: usize,
    pub feedback: String,
    pub dragging: bool,
    pub selected: Vec<PathBuf>,
    pub pinned: Vec<PathBuf>,
    pub undo: Vec<PathBuf>,
    pub preview: Option<usize>,
    pub preview_lines: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileLayout {
    Classic,
    Grid,
    List,
}

impl FileLayout {
    // Drawing, hit testing and the drag source all use logical panel coordinates.
    pub fn bounds(self, slot: usize) -> (f64, f64, f64, f64) {
        let i = slot as f64;
        match self {
            Self::Classic => (CX - 167. + i * 86., 54., 76., 77.),
            Self::Grid => (82. + i * 89., 47., 81., 97.),
            Self::List => (82., 46. + i * 26., 348., 24.),
        }
    }

    pub fn remove_center(self, slot: usize) -> (f64, f64) {
        let (x, y, w, _) = self.bounds(slot);
        // Keep the grid check at the top right a selection target.
        (
            if self == Self::Grid {
                x + 11.5
            } else {
                x + w - 11.5
            },
            y + 12.,
        )
    }

    pub fn footer(self) -> f64 {
        if self == Self::Classic { 151. } else { 161. }
    }

    pub fn clear_center(self, shelf: &Shelf) -> f64 {
        if self != Self::Classic && shelf.pages() > 1 {
            277.
        } else {
            shelf.clear_center()
        }
    }

    fn item(self, shelf: &Shelf, x: f64, y: f64) -> Option<Action> {
        for slot in 0..PAGE {
            let (left, top, w, h) = self.bounds(slot);
            if (left..left + w).contains(&x) && (top..top + h).contains(&y) {
                let index = shelf.page * PAGE + slot;
                shelf.paths.get(index)?;
                let (cx, cy) = self.remove_center(slot);
                return Some(
                    if (x - cx).abs() <= 11.5 && (cy - 12. ..cy + 12.).contains(&y) {
                        Action::Remove(index)
                    } else {
                        Action::Tile(index)
                    },
                );
            }
        }
        None
    }
}

impl Shelf {
    pub fn clear_center(&self) -> f64 {
        if self.pages() == 1 {
            CX + 141.
        } else {
            CX - 25.
        }
    }
    pub fn show_preview(&mut self, index: Option<usize>) {
        self.preview = index;
        self.preview_lines.clear();
        let Some(path) = index.and_then(|i| self.paths.get(i)) else {
            return;
        };
        let suffix = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_lowercase();
        if !matches!(
            suffix.as_str(),
            "txt" | "md" | "csv" | "log" | "json" | "toml" | "rs" | "ini"
        ) || !path.symlink_metadata().is_ok_and(|m| m.is_file())
        {
            return;
        }
        use std::io::Read;
        let Ok(file) = std::fs::File::open(path) else {
            return;
        };
        let mut bytes = Vec::new();
        if file.take(8192).read_to_end(&mut bytes).is_ok() && !bytes.contains(&0) {
            self.preview_lines = String::from_utf8_lossy(&bytes)
                .lines()
                .take(6)
                .map(|s| s.chars().filter(|ch| !ch.is_control()).take(90).collect())
                .collect();
        }
    }
    pub fn pages(&self) -> usize {
        self.paths.len().div_ceil(PAGE).max(1)
    }
    pub fn total_bytes(&self) -> Option<u64> {
        let paths = if self.selected.is_empty() {
            &self.paths
        } else {
            &self.selected
        };
        paths.iter().try_fold(0u64, |sum, path| {
            sum.checked_add(self.sizes.get(path).copied().flatten()?)
        })
    }
    pub fn add(&mut self, paths: Vec<PathBuf>) -> bool {
        let before = self.paths.len();
        let mut ignored = 0;
        for path in paths {
            if self.paths.len() >= CAP || !path.is_absolute() || self.paths.contains(&path) {
                ignored += 1;
                continue;
            }
            let Some(meta) = path.metadata().ok().filter(|m| m.is_file() || m.is_dir()) else {
                ignored += 1;
                continue;
            };
            self.sizes
                .insert(path.clone(), meta.is_file().then_some(meta.len()));
            self.paths.push(path);
        }
        let added = self.paths.len() - before;
        if added > 0 {
            self.page = self.pages() - 1;
        }
        self.feedback = if ignored > 0 && self.paths.len() == CAP {
            tr("已达 40 项上限").into()
        } else if ignored > 0 {
            format!("+{added} · {} {ignored}", tr("忽略"))
        } else if added > 0 {
            String::new()
        } else {
            tr("仅支持本地文件和文件夹").into()
        };
        added > 0
    }
    pub fn change(&mut self, action: Action) {
        self.feedback.clear();
        self.show_preview(None);
        match action {
            Action::Remove(i) if i < self.paths.len() => {
                self.undo = vec![self.paths.remove(i)];
                self.pinned.retain(|p| self.paths.contains(p));
            }
            Action::Clear => {
                self.undo = self
                    .paths
                    .iter()
                    .filter(|p| !self.pinned.contains(p))
                    .cloned()
                    .collect();
                self.paths.retain(|p| self.pinned.contains(p));
            }
            Action::Undo if !self.undo.is_empty() => {
                let paths = std::mem::take(&mut self.undo);
                self.add(paths);
            }
            Action::Tile(i) if i < self.paths.len() => {
                let path = &self.paths[i];
                if self.selected.contains(path) {
                    self.selected.retain(|p| p != path);
                } else {
                    self.selected.push(path.clone());
                }
            }
            Action::Pin => {
                let unpin = self.selected.iter().all(|p| self.pinned.contains(p));
                for path in &self.selected {
                    if unpin {
                        self.pinned.retain(|p| p != path);
                    } else if !self.pinned.contains(path) {
                        self.pinned.push(path.clone());
                    }
                }
            }
            Action::Preview => {
                let index = self
                    .selected
                    .last()
                    .and_then(|path| self.paths.iter().position(|p| p == path));
                self.show_preview(index);
            }
            Action::Prev => self.page = self.page.saturating_sub(1),
            Action::Next => self.page += 1,
            _ => (),
        }
        self.page = self.page.min(self.pages() - 1);
        self.selected.retain(|p| self.paths.contains(p));
        if self.sizes.len() != self.paths.len() {
            self.sizes.retain(|path, _| self.paths.contains(path));
        }
    }
}

#[derive(Default)]
pub struct Tools {
    pub hub: Hub,
    pub shelf: Shelf,
    pub monitor: Monitor,
    pub usage: crate::usage::Usage,
    pub launcher: crate::launcher::Launcher,
}
impl OverviewItem {
    pub fn action(self) -> Action {
        match self {
            Self::Provider(i) => Action::Select(Panel::Detail(i)),
            Self::Setup | Self::AddSource => Action::Settings,
        }
    }
}
impl Tools {
    pub(crate) fn file_layout(&self) -> FileLayout {
        match self.hub.style.theme {
            Theme::Adaptive => FileLayout::Grid,
            Theme::Mist => FileLayout::List,
            _ => FileLayout::Classic,
        }
    }

    pub fn normalize_panel(&mut self, p: Panel) {
        let count = match p {
            Panel::Inbox => return self.hub.normalize_inbox(),
            Panel::Files => self
                .shelf
                .paths
                .len()
                .saturating_sub(self.shelf.page * PAGE)
                .clamp(1, PAGE),
            Panel::Music => {
                self.hub.page(p, 0);
                self.hub
                    .media
                    .entries
                    .len()
                    .saturating_sub(self.hub.media.page * 3)
                    .clamp(1, 3)
            }
            Panel::Weather => self.hub.action_count(p),
            Panel::Dashboard => {
                let board = self.dashboard();
                self.hub.dashboard.page = board.page;
                board.count()
            }
            _ => return,
        };
        self.hub.cursor = self.hub.cursor.min(count - 1);
    }

    pub fn hit(&self, panel: Panel, x: f64, y: f64) -> Option<Action> {
        if PANEL_HEADER_Y.contains(&y) {
            if matches!(panel, Panel::Detail(_)) {
                if (407. ..437.).contains(&x) {
                    return Some(Action::Close);
                }
                return (76. ..107.)
                    .contains(&x)
                    .then_some(Action::Select(Panel::Usage));
            }
            for (action, left, width) in self.hub.navigation() {
                if (left..left + width).contains(&x) {
                    return Some(action);
                }
            }
            return ((x - PANEL_SETTINGS_X).abs() <= 16.).then_some(Action::Settings);
        }
        if self.hub.more_cursor.is_some() {
            return self
                .hub
                .menu_items(panel)
                .find_map(|(p, left, top, height)| {
                    ((left..left + 172.).contains(&x) && (top..top + height).contains(&y))
                        .then_some(Action::Select(p))
                });
        }
        if panel == Panel::Dashboard {
            return self.dashboard().hit(x, y);
        }
        if let Panel::Detail(i) = panel {
            return (self.usage.valid(i).is_some()
                && (80. ..432.).contains(&x)
                && (147. ..208.).contains(&y))
            .then_some(Action::History);
        }
        if panel == Panel::Launcher {
            if self.launcher.entries.is_empty() {
                return ((CX - 68. ..CX + 68.).contains(&x) && (132. ..164.).contains(&y))
                    .then_some(Action::Settings);
            }
            return self.launcher.hit(x, y).map(Action::Launch);
        }
        if panel == Panel::Usage {
            return self
                .usage
                .overview_items()
                .enumerate()
                .find_map(|(slot, item)| {
                    let (left, top, w, h) = self.usage.rect(slot, item);
                    ((left..left + w).contains(&x) && (top..top + h).contains(&y))
                        .then_some(item.action())
                });
        }
        if panel != Panel::Files {
            return self.hub.hit(panel, x, y);
        }
        if self.shelf.preview.is_some() {
            return Some(Action::Button(9));
        }
        let layout = self.file_layout();
        if let Some(action) = layout.item(&self.shelf, x, y) {
            return Some(action);
        }
        if (174. ..214.).contains(&y) && (82. ..430.).contains(&x) {
            if self.shelf.selected.is_empty() {
                return (!self.shelf.undo.is_empty() && (CX - 60. ..CX + 60.).contains(&x))
                    .then_some(Action::Undo);
            }
            let action = [Action::Pin, Action::Preview, Action::CopyPath, Action::Undo]
                [((x - 82.) / 87.) as usize];
            return (action != Action::Undo || !self.shelf.undo.is_empty()).then_some(action);
        }
        let footer = if layout == FileLayout::Classic {
            137. ..168.
        } else {
            148. ..174.
        };
        if footer.contains(&y) {
            if (x - layout.clear_center(&self.shelf)).abs() < 31. && !self.shelf.paths.is_empty() {
                return Some(Action::Clear);
            }
            if (CX + 64. ..CX + 94.).contains(&x) && self.shelf.page > 0 {
                return Some(Action::Prev);
            }
            if (CX + 135. ..CX + 171.).contains(&x) && self.shelf.page + 1 < self.shelf.pages() {
                return Some(Action::Next);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn files_are_references_and_page_hit_is_precise() {
        let root = std::env::temp_dir().join(format!("island-test-files-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let paths: Vec<_> = (0..42)
            .map(|i| {
                let p = root.join(format!("中文 {i} #.txt"));
                std::fs::write(&p, "intact").unwrap();
                p
            })
            .collect();
        let mut s = Shelf::default();
        assert!(s.add(vec![
            paths[0].clone(),
            paths[0].clone(),
            root.join("absent")
        ]));
        assert_eq!(s.paths.len(), 1);
        s.add(paths.clone());
        assert_eq!((s.pages(), s.page, s.paths.len()), (10, 9, 40));
        let layout = FileLayout::Classic;
        assert_eq!(layout.item(&s, CX - 135., 90.), Some(Action::Tile(36)));
        assert_eq!(layout.item(&s, CX - 102., 65.), Some(Action::Remove(36)));
        assert_eq!(layout.item(&s, CX - 88., 90.), None);
        s.change(Action::Remove(36));
        s.change(Action::Clear);
        assert!(s.paths.is_empty() && s.page == 0);
        assert_eq!(std::fs::read_to_string(&paths[36]).unwrap(), "intact");
        std::fs::remove_dir_all(root).unwrap();
    }
}
