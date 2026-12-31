//! Shelf filters project cached entries onto the original path indices.
//! Browsing or removing references never inspects or modifies files on disk.
use super::{PAGE, Shelf, tr};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileKind {
    Folder,
    Pdf,
    Sheet,
    Archive,
    Image,
    Audio,
    Video,
    Document,
    Other,
}

impl FileKind {
    pub fn of(path: &Path, folder: bool) -> Self {
        if folder {
            return Self::Folder;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        match ext.to_ascii_lowercase().as_str() {
            "pdf" => Self::Pdf,
            "xls" | "xlsx" | "ods" | "csv" | "tsv" => Self::Sheet,
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "zst" => Self::Archive,
            "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "avif" | "heic" => {
                Self::Image
            }
            "mp3" | "ogg" | "flac" | "aac" | "wav" | "m4a" => Self::Audio,
            "mp4" | "mkv" | "webm" | "avi" | "mov" => Self::Video,
            "doc" | "docx" | "odt" | "txt" | "md" | "rtf" => Self::Document,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        tr(match self {
            Self::Folder => "文件夹",
            Self::Pdf => "PDF 文档",
            Self::Sheet => "电子表格",
            Self::Archive => "压缩包",
            Self::Image => "图片",
            Self::Audio => "音乐",
            Self::Video => "视频",
            Self::Document => "文档",
            Self::Other => "文件",
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Filter {
    #[default]
    All,
    Image,
    Document,
    Archive,
    Media,
    Folder,
    Other,
}

impl Filter {
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::Image,
        Self::Document,
        Self::Archive,
        Self::Media,
        Self::Folder,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        tr(match self {
            Self::All => "全部",
            Self::Image => "图片",
            Self::Document => "文档",
            Self::Archive => "压缩包",
            Self::Media => "音视频",
            Self::Folder => "文件夹",
            Self::Other => "其他",
        })
    }

    fn accepts(self, kind: FileKind) -> bool {
        match self {
            Self::All => true,
            Self::Image => kind == FileKind::Image,
            Self::Document => matches!(kind, FileKind::Document | FileKind::Pdf | FileKind::Sheet),
            Self::Archive => kind == FileKind::Archive,
            Self::Media => matches!(kind, FileKind::Audio | FileKind::Video),
            Self::Folder => kind == FileKind::Folder,
            Self::Other => kind == FileKind::Other,
        }
    }
}

impl Shelf {
    fn matching(&self, filter: Filter) -> impl Iterator<Item = usize> + '_ {
        self.paths.iter().enumerate().filter_map(move |(i, path)| {
            (filter == Filter::All
                || filter.accepts(FileKind::of(path, self.sizes.get(path) == Some(&None))))
            .then_some(i)
        })
    }

    pub fn visible(&self) -> Vec<usize> {
        self.matching(self.filter).collect()
    }

    pub fn file_index(&self, slot: usize) -> Option<usize> {
        if slot >= PAGE {
            return None;
        }
        let index = self.page.checked_mul(PAGE)?.checked_add(slot)?;
        self.matching(self.filter).nth(index)
    }

    pub fn filter_count(&self, filter: Filter) -> usize {
        if filter == Filter::All {
            self.paths.len()
        } else {
            self.matching(filter).count()
        }
    }

    pub fn set_filter(&mut self, filter: Filter) {
        self.filter = filter;
        self.filter_menu = false;
        self.filter_cursor = filter as usize;
        self.page = 0;
        self.show_preview(None);
        self.feedback.clear();
        let visible = self.visible();
        self.selected
            .retain(|path| visible.iter().any(|&i| &self.paths[i] == path));
    }

    pub fn all_visible_selected(&self) -> bool {
        let mut indices = self.matching(self.filter).peekable();
        indices.peek().is_some() && indices.all(|i| self.selected.contains(&self.paths[i]))
    }

    pub fn toggle_all(&mut self) {
        self.show_preview(None);
        self.feedback.clear();
        if self.all_visible_selected() {
            self.selected.clear();
        } else {
            self.selected = self
                .matching(self.filter)
                .map(|i| self.paths[i].clone())
                .collect();
        }
    }

    pub fn remove_selected(&mut self) -> bool {
        self.remove_visible(true)
    }

    pub fn clear_visible(&mut self) -> bool {
        self.remove_visible(false)
    }

    fn remove_visible(&mut self, selected_only: bool) -> bool {
        let slots: Vec<_> = self
            .matching(self.filter)
            .filter(|&i| {
                let path = &self.paths[i];
                !self.pinned.contains(path) && (!selected_only || self.selected.contains(path))
            })
            .collect();
        if slots.is_empty() {
            // A selection consisting entirely of pins must not consume Undo.
            return false;
        }
        self.undo_slots = slots;
        self.undo.clear();
        // Remove from the end so every slot still refers to its original path.
        // Undo re-inserts the paths in ascending order.
        for &index in self.undo_slots.iter().rev() {
            let path = self.paths.remove(index);
            self.sizes.remove(&path);
            self.undo.push(path);
        }
        self.undo.reverse();
        self.selected.retain(|p| self.paths.contains(p));
        self.show_preview(None);
        self.feedback.clear();
        self.page = self.page.min(self.pages() - 1);
        true
    }
}

#[cfg(test)]
mod tests;
