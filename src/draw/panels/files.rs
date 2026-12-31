//! Shelf artwork only uses the metadata and thumbnails cached when files arrive.
use super::*;
use crate::draw::material::{INK, LAVENDER};
use crate::tools::FileLayout;

#[derive(Clone, Copy, PartialEq, Eq)]
enum FileKind {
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
    fn of(path: &Path, folder: bool) -> Self {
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

    fn label(self) -> &'static str {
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

fn size_label(bytes: u64) -> String {
    let mut size = bytes as f64;
    for unit in ["B", "KB", "MB", "GB", "TB", "PB", "EB"] {
        if size < 999.5 {
            return if size >= 100. || size.fract() < 0.05 {
                format!("{size:.0} {unit}")
            } else {
                format!("{size:.1} {unit}")
            };
        }
        size /= 1000.;
    }
    unreachable!()
}

impl Canvas {
    fn file_border(&self, bounds: (f64, f64, f64, f64), radius: f64, line: f64) {
        let (x, y, w, h) = bounds;
        self.round(x, y, w, h, radius);
        unsafe {
            cairo_set_line_width(self.0, line);
            cairo_stroke(self.0);
        }
    }

    fn file_check(&self, x: f64, y: f64, fill: Rgb, ink: Rgb) {
        self.color(fill, 1.);
        self.pill(x - 7., y - 7., 14., 14.);
        self.color(ink, 1.);
        unsafe {
            cairo_set_line_cap(self.0, 1);
            cairo_set_line_width(self.0, 1.65);
        }
        self.stroke(&[(x - 3.1, y), (x - 0.8, y + 2.3), (x + 3.6, y - 2.5)]);
    }

    fn document(&self, kind: FileKind, path: &Path) {
        let extension = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_uppercase();
        let label = match extension.as_str() {
            "XLSX" => "XLS",
            "DOCX" => "DOC",
            other => other,
        };
        let (tag, color) = match kind {
            FileKind::Pdf => ("PDF", (0.89, 0.24, 0.26)),
            FileKind::Sheet => (label, (0.10, 0.55, 0.40)),
            FileKind::Audio => ("♪", (0.74, 0.27, 0.59)),
            FileKind::Video => ("▶", (0.44, 0.29, 0.82)),
            FileKind::Document => (label, (0.15, 0.41, 0.83)),
            _ => ("", (0.39, 0.45, 0.59)),
        };
        self.color(INK, 0.17);
        self.fill_box(-14., -18., 30., 40., 3.5);
        self.color(WHITE, 1.);
        self.fill_box(-15., -20., 30., 40., 3.);
        self.color(color, 1.);
        self.fill_box(-15., -20., 30., 9., 3.);
        self.fill_box(-15., -16., 30., 5., 0.);
        if kind == FileKind::Sheet {
            for row in 0..3 {
                for col in 0..4 {
                    self.color(color, if row == 0 { 0.45 } else { 0.22 });
                    self.fill_box(
                        -11. + col as f64 * 5.8,
                        -7. + row as f64 * 5.,
                        4.85,
                        4.,
                        0.7,
                    );
                }
            }
        } else {
            for (i, width) in [15., 21., 18., 21., 14.].into_iter().enumerate() {
                self.color(
                    if i == 0 { color } else { INK },
                    if i == 0 { 0.4 } else { 0.22 },
                );
                self.pill(
                    -10.5,
                    -6.5 + i as f64 * 4.,
                    width,
                    if i == 0 { 2. } else { 1.25 },
                );
            }
        }
        if !tag.is_empty() {
            self.color(color, 1.);
            self.fill_box(-20., 5., 28., 12.5, 2.3);
            self.color(WHITE, 1.);
            self.centered(tag, -6., 11.5, 27., 7.8, true);
        }
    }

    fn folder_icon(&self, archive: bool) {
        let (top, base) = if archive {
            ((1., 0.86, 0.54), (0.91, 0.51, 0.11))
        } else {
            ((0.54, 0.84, 1.), (0.12, 0.48, 0.87))
        };
        self.color(top, 1.);
        if !archive {
            self.fill_box(-20., -17., 18., 12., 3.);
        }
        self.fill_box(-20., if archive { -16. } else { -13. }, 40., 28., 4.);
        self.gradient((0., -5.), (0., 16.), &[(0., top, 1.), (1., base, 1.)]);
        self.fill_box(-20., -7., 40., 23., 4.);
        if archive {
            self.color((0.39, 0.23, 0.12), 0.82);
            self.fill_box(-3.6, -16., 7.2, 19., 0.);
            self.color(WHITE, 0.87);
            for i in 0..7 {
                self.pill(
                    -2.9 + (i % 2) as f64 * 2.4,
                    -15. + i as f64 * 2.25,
                    3.5,
                    1.5,
                );
            }
            self.fill_box(-4.4, 1., 8.8, 8.5, 2.);
            self.color((0.42, 0.27, 0.16), 1.);
            self.fill_box(-3.5, 2., 7., 6.5, 1.5);
        }
    }

    fn photo_icon(&self, thumb: Option<&Art>) {
        unsafe {
            cairo_save(self.0);
            cairo_rotate(self.0, 0.10);
            self.color(WHITE, 0.72);
            self.fill_box(-22., -18., 44., 36., 5.);
            cairo_restore(self.0);
        }
        self.color(WHITE, 1.);
        self.fill_box(-23., -17., 46., 34., 5.);
        if let Some(art) = thumb {
            self.cover(art, (-21.3, -15.3, 42.6, 30.6), 3.4, 0.5);
        } else {
            self.gradient(
                (0., -15.),
                (0., 15.),
                &[(0., (0.28, 0.48, 0.86), 1.), (1., LAVENDER, 1.)],
            );
            self.fill_box(-21., -15., 42., 30., 3.);
            self.color(WHITE, 0.92);
            self.pill(7., -11., 7., 7.);
            self.polygon(&[(-18., 11.), (-5., -5.), (3., 5.), (9., 0.), (18., 11.)]);
        }
    }
}

impl View<'_> {
    pub(super) fn file_ink(&self, layout: FileLayout) -> (Rgb, Rgb, Rgb) {
        if layout == FileLayout::Grid {
            let color = if matches!(self.shape.layout, Layout::Pair(_)) {
                LAVENDER
            } else {
                player::JADE
            };
            (WHITE, DIM, color)
        } else {
            self.panel_ink(CYAN)
        }
    }

    fn file_kind(&self, path: &Path) -> FileKind {
        FileKind::of(path, self.tools.shelf.sizes.get(path) == Some(&None))
    }

    pub(super) fn file_icon(&self, c: &Canvas, path: &Path, x: f64, y: f64, scale: f64) {
        unsafe {
            cairo_save(c.0);
            cairo_translate(c.0, x, y);
            cairo_scale(c.0, scale, scale);
        }
        match self.file_kind(path) {
            FileKind::Archive => c.folder_icon(true),
            FileKind::Folder => c.folder_icon(false),
            FileKind::Image => c.photo_icon(self.tools.hub.thumb.get(path)),
            other => c.document(other, path),
        }
        unsafe {
            cairo_restore(c.0);
        }
    }

    pub(super) fn file_collection(&self, c: &Canvas, layout: FileLayout) {
        let s = &self.tools.shelf;
        let hub = &self.tools.hub;
        let (text, dim, accent) = self.file_ink(layout);
        let list = layout == FileLayout::List;
        let paired = matches!(self.shape.layout, Layout::Pair(_));
        if list {
            c.color(WHITE, 0.56);
            c.fill_box(76., 43., 360., 108., 15.);
            c.color(WHITE, 0.82);
            c.file_border((76., 43., 360., 108.), 15., 0.8);
        }
        for (slot, path) in s.paths.iter().skip(s.page * PAGE).take(PAGE).enumerate() {
            let index = s.page * PAGE + slot;
            let selected = s.selected.contains(path);
            let pinned = s.pinned.contains(path);
            let remove = self.hot == Some(Hit::Tool(Action::Remove(index)));
            let hot = remove || self.hot == Some(Hit::Tool(Action::Tile(index)));
            let keyboard = hub.keyboard && hub.cursor == slot;
            let bounds = layout.bounds(slot);
            let (x, y, w, h) = bounds;
            let cy = y + h / 2.;
            let name = path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy();
            unsafe {
                cairo_save(c.0);
            }
            if self.motion_enabled() && hub.style.added > 0. && index + 1 == s.paths.len() {
                let t = ((self.time - hub.style.added) / 0.24).clamp(0., 1.);
                let scale = 1. - if list { 0.06 } else { 0.28 } * (1. - t).powi(3);
                unsafe {
                    cairo_translate(c.0, x + w / 2., cy);
                    cairo_scale(c.0, scale, scale);
                    cairo_translate(c.0, -x - w / 2., -cy);
                }
            }
            if list {
                if selected || hot || keyboard {
                    c.color(accent, if selected { 0.15 } else { 0.07 });
                    c.fill_box(x, y, w, h, 8.);
                }
                if keyboard || hot {
                    c.color(accent, 0.45);
                    c.file_border(bounds, 8., 1.);
                }
                if selected {
                    c.file_check(x + 12., cy, accent, WHITE);
                } else {
                    c.color(dim, 0.58);
                    c.ring(x + 12., cy, 6.1, 1., 1.);
                }
                self.file_icon(c, path, x + 37., cy, 0.49);
                c.color(text, 1.);
                c.text(&name, x + 56., cy, 114., 11.3, true);
                c.color(dim, 1.);
                c.text(self.file_kind(path).label(), x + 176., cy, 85., 10.3, false);
                let size = s.sizes.get(path).copied().flatten().map(size_label);
                c.label(
                    size.as_deref().unwrap_or("—"),
                    (x + 262., cy, 61.),
                    10.3,
                    false,
                    2,
                );
            } else {
                c.color(
                    if selected { accent } else { WHITE },
                    if selected {
                        if paired { 0.20 } else { 0.14 }
                    } else if hot || keyboard {
                        0.14
                    } else {
                        0.08
                    },
                );
                c.fill_box(x, y, w, h, 13.);
                if selected || keyboard || hot {
                    c.color(accent, if selected || keyboard { 0.95 } else { 0.51 });
                    c.file_border(bounds, 13., if selected { 1.15 } else { 0.85 });
                }
                self.file_icon(c, path, x + w / 2., y + 37., 1.03);
                if selected {
                    c.file_check(x + w - 11.5, y + 12., accent, INK);
                }
                c.color(text, 1.);
                let long = name.is_ascii() && name.len() > 12;
                let stem = ((paired || long)
                    && !matches!(self.file_kind(path), FileKind::Folder | FileKind::Other))
                .then(|| path.file_stem())
                .flatten()
                .map(|v| v.to_string_lossy());
                c.centered(
                    stem.as_deref().unwrap_or(&name),
                    x + w / 2.,
                    y + 76.,
                    w - 7.,
                    if long { 10.2 } else { 10.6 },
                    selected,
                );
            }
            let (cx, cy) = layout.remove_center(slot);
            if hot || keyboard {
                c.color(
                    if remove { (0.83, 0.18, 0.24) } else { dim },
                    if remove { 1. } else { 0.85 },
                );
                c.pill(cx - 7., cy - 7., 14., 14.);
                c.color(if remove || list { WHITE } else { INK }, 1.);
                unsafe {
                    cairo_set_line_width(c.0, 1.35);
                }
                c.stroke(&[(cx - 2.6, cy - 2.6), (cx + 2.6, cy + 2.6)]);
                c.stroke(&[(cx + 2.6, cy - 2.6), (cx - 2.6, cy + 2.6)]);
            } else if pinned {
                c.color(accent, 1.);
                c.centered("★", cx, cy, 18., 12., true);
            }
            unsafe {
                cairo_restore(c.0);
            }
        }
        if s.dragging {
            c.color(accent, 0.85);
            c.file_border((76., 43., 360., 108.), 16., 1.2);
        }
        self.file_footer(c, layout);
    }

    fn file_footer(&self, c: &Canvas, layout: FileLayout) {
        let s = &self.tools.shelf;
        let (text, dim, accent) = self.file_ink(layout);
        let cy = layout.footer();
        let clear = layout.clear_center(s);
        c.color(text, 1.);
        if s.feedback.is_empty() {
            let count = if s.selected.is_empty() {
                format!("{} {}", s.paths.len(), tr("项"))
            } else {
                format!("{} {} {}", tr("已选"), s.selected.len(), tr("项"))
            };
            let count_width = if s.selected.is_empty() {
                55.
            } else if count.is_ascii() {
                108.
            } else {
                68.
            };
            c.text(&count, 86., cy, count_width, 11.2, true);
            let size = s.total_bytes().map(size_label);
            if let Some(size) = size {
                c.color(dim, 1.);
                c.text(
                    &size,
                    92. + count_width,
                    cy,
                    (clear - count_width - 122.).min(65.),
                    10.5,
                    false,
                );
            }
        } else {
            c.text(&s.feedback, 86., cy, clear - 120., 11.2, false);
        }
        c.color(
            if self.hot == Some(Hit::Tool(Action::Clear)) {
                text
            } else {
                dim
            },
            1.,
        );
        c.centered(tr("清空"), clear, cy, 59., 11.4, false);
        if s.pages() > 1 {
            c.centered(
                &format!("{}/{}", s.page + 1, s.pages()),
                CX + 116.,
                cy,
                41.,
                11.,
                false,
            );
            for (action, x, enabled, label) in [
                (Action::Prev, CX + 79., s.page > 0, "‹"),
                (Action::Next, CX + 153., s.page + 1 < s.pages(), "›"),
            ] {
                c.color(
                    if self.hot == Some(Hit::Tool(action)) {
                        accent
                    } else {
                        text
                    },
                    if enabled { 1. } else { 0.32 },
                );
                c.centered(label, x, cy - 1., 24., 18., true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_file_labels_use_cached_metadata_and_decimal_sizes() {
        for (bytes, expected) in [
            (0, "0 B"),
            (250_000, "250 KB"),
            (1_200_000, "1.2 MB"),
            (4_800_000, "4.8 MB"),
            (54_000_000, "54 MB"),
            (u64::MAX, "18.4 EB"),
        ] {
            assert_eq!(size_label(bytes), expected);
        }
        assert!(FileKind::of(Path::new("Folder.pdf"), true) == FileKind::Folder);
        assert!(FileKind::of(Path::new("preview.PnG"), false) == FileKind::Image);
        assert!(FileKind::of(Path::new("budget.csv"), false) == FileKind::Sheet);
        assert!(FileKind::of(Path::new("archive.tar.gz"), false) == FileKind::Archive);
    }
}
