use crate::i18n::tr;
use crate::model::CX;
use crate::monitor::Monitor;
use std::path::PathBuf;

pub const PAGE: usize = 4;
const CAP: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Files,
    Monitor,
    Usage,
    Detail(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Select(Panel),
    Settings,
    Close,
    Remove(usize),
    Clear,
    Prev,
    Next,
}
#[derive(Default)]
pub struct Shelf {
    pub paths: Vec<PathBuf>,
    pub page: usize,
    pub feedback: String,
    pub dragging: bool,
}

impl Shelf {
    pub fn pages(&self) -> usize {
        self.paths.len().div_ceil(PAGE).max(1)
    }
    pub fn add(&mut self, paths: Vec<PathBuf>) -> bool {
        let before = self.paths.len();
        let mut ignored = 0;
        for path in paths {
            if self.paths.len() >= CAP
                || !path.is_absolute()
                || self.paths.contains(&path)
                || !path.metadata().is_ok_and(|m| m.is_file() || m.is_dir())
            {
                ignored += 1;
                continue;
            }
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
        match action {
            Action::Remove(i) if i < self.paths.len() => {
                self.paths.remove(i);
            }
            Action::Clear => self.paths.clear(),
            Action::Prev => self.page = self.page.saturating_sub(1),
            Action::Next => self.page += 1,
            _ => (),
        }
        self.page = self.page.min(self.pages() - 1);
    }
    pub fn tile(&self, x: f64, y: f64) -> Option<usize> {
        if !(54. ..131.).contains(&y) || x < CX - 167. {
            return None;
        }
        let dx = x - (CX - 167.);
        let col = (dx / 86.) as usize;
        if col >= PAGE || dx % 86. >= 76. {
            return None;
        }
        let index = self.page * PAGE + col;
        (index < self.paths.len()).then_some(index)
    }
    pub fn remove_hit(&self, x: f64, y: f64) -> Option<usize> {
        self.tile(x, y)
            .filter(|_| (x - (CX - 167.)) % 86. >= 53. && y < 78.)
    }
}

#[derive(Default)]
pub struct Tools {
    pub shelf: Shelf,
    pub monitor: Monitor,
    pub usage: crate::usage::Usage,
}
impl Tools {
    pub fn hit(&self, panel: Panel, x: f64, y: f64) -> Option<Action> {
        if (4. ..42.).contains(&y) {
            if (407. ..437.).contains(&x) {
                return Some(Action::Close);
            }
            if matches!(panel, Panel::Detail(_)) {
                return (76. ..107.)
                    .contains(&x)
                    .then_some(Action::Select(Panel::Usage));
            }
            if (78. ..161.).contains(&x) {
                return Some(Action::Select(Panel::Files));
            }
            if (161. ..245.).contains(&x) {
                return Some(Action::Select(Panel::Monitor));
            }
            if (245. ..331.).contains(&x) {
                return Some(Action::Select(Panel::Usage));
            }
            if (333. ..406.).contains(&x) {
                return Some(Action::Settings);
            }
        }
        if panel == Panel::Usage {
            return self.usage.visible().enumerate().find_map(|(slot, i)| {
                let (left, top, w, h) = self.usage.rect(slot);
                ((left..left + w).contains(&x) && (top..top + h).contains(&y))
                    .then_some(Action::Select(Panel::Detail(i)))
            });
        }
        if panel != Panel::Files {
            return None;
        }
        if let Some(i) = self.shelf.remove_hit(x, y) {
            return Some(Action::Remove(i));
        }
        if (137. ..168.).contains(&y) {
            if (CX - 56. ..CX + 6.).contains(&x) && !self.shelf.paths.is_empty() {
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
        assert_eq!(s.tile(CX - 135., 90.), Some(36));
        assert_eq!(s.remove_hit(CX - 102., 65.), Some(36));
        assert_eq!(s.tile(CX - 88., 90.), None);
        s.change(Action::Remove(36));
        s.change(Action::Clear);
        assert!(s.paths.is_empty() && s.page == 0);
        assert_eq!(std::fs::read_to_string(&paths[36]).unwrap(), "intact");
        std::fs::remove_dir_all(root).unwrap();
    }
}
