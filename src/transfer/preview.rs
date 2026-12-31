//! A small drag surface rendered once, exclusively from shelf metadata and
//! already decoded thumbnails. No filenames or user-provided text are drawn.
use super::*;
use crate::{
    art::{Art, Rgb},
    hub::Theme,
    tools::FileKind,
};
use std::f64::consts::FRAC_PI_2;

const W: i32 = 100;
const H: i32 = 88;
const PAPER: Rgb = (0.98, 0.99, 1.);
const INK: Rgb = (0.09, 0.10, 0.18);

struct Preview<'a> {
    kind: FileKind,
    thumb: Option<&'a Art>,
    count: usize,
    light: bool,
}

impl<'a> Preview<'a> {
    fn for_item(tools: &'a Tools, index: usize, count: usize) -> Option<Self> {
        let path = tools.shelf.paths.get(index)?;
        let light = tools.hub.style.theme == Theme::Mist;
        if private(tools) {
            return Some(Self {
                kind: FileKind::Other,
                thumb: None,
                count: 1,
                light,
            });
        }
        let kind = FileKind::of(path, tools.shelf.sizes.get(path) == Some(&None));
        Some(Self {
            kind,
            thumb: tools.hub.thumb.get(path),
            count,
            light,
        })
    }

    fn paint(&self, cr: Ptr) {
        let accent = if self.light {
            (0.35, 0.27, 0.76)
        } else {
            (0.44, 0.94, 0.81)
        };
        let ink = if self.light { PAPER } else { INK };
        let face = if self.light {
            PAPER
        } else {
            (0.09, 0.10, 0.14)
        };
        let layers = self.count.min(3);
        for i in (0..layers).rev() {
            let i = i as f64;
            let (x, y) = (9. + 5. * i, 21. - 5. * i);
            rect(cr, (x, y + 2., 68., 58.), 12., INK, 0.23);
            rect(
                cr,
                (x, y, 68., 58.),
                12.,
                if i == 0. { face } else { accent },
                0.98,
            );
            if i > 0. {
                rect(cr, (x, y, 68., 58.), 12., face, i * 0.26);
            }
        }
        if let Some(art) = self.thumb {
            unsafe {
                let width = gdk_pixbuf_get_width(art.pixbuf) as f64;
                let height = gdk_pixbuf_get_height(art.pixbuf) as f64;
                let scale = (64. / width).max(54. / height);
                cairo_save(cr);
                rounded(cr, (11., 23., 64., 54.), 10.);
                cairo_clip(cr);
                cairo_translate(cr, 43. - width * scale / 2., 50. - height * scale / 2.);
                cairo_scale(cr, scale, scale);
                cairo_set_source_surface(cr, art.surface(), 0., 0.);
                cairo_paint_with_alpha(cr, 1.);
                cairo_restore(cr);
            }
        } else {
            file(cr, self.kind);
        }
        if self.count > 1 {
            rect(cr, (62., 3., 33., 27.), 13.5, face, 1.);
            rect(cr, (64., 5., 29., 23.), 11.5, accent, 1.);
            text(cr, &self.count.to_string(), (78.5, 16.5), 13., ink);
        }
    }
}

fn rounded(cr: Ptr, (x, y, w, h): (f64, f64, f64, f64), radius: f64) {
    unsafe {
        cairo_new_path(cr);
        for (i, (cx, cy)) in [
            (x + w - radius, y + radius),
            (x + w - radius, y + h - radius),
            (x + radius, y + h - radius),
            (x + radius, y + radius),
        ]
        .into_iter()
        .enumerate()
        {
            let end = i as f64 * FRAC_PI_2;
            cairo_arc(cr, cx, cy, radius, end - FRAC_PI_2, end);
        }
        cairo_close_path(cr);
    }
}

fn rect(cr: Ptr, bounds: (f64, f64, f64, f64), r: f64, color: Rgb, alpha: f64) {
    rounded(cr, bounds, r);
    unsafe {
        cairo_set_source_rgba(cr, color.0, color.1, color.2, alpha);
        cairo_fill(cr);
    }
}

fn text(cr: Ptr, value: &str, (x, y): (f64, f64), size: f64, color: Rgb) {
    unsafe {
        let layout = pango_cairo_create_layout(cr);
        let desc = pango_font_description_from_string(c"Sans Bold".as_ptr());
        pango_font_description_set_absolute_size(desc, size * 1024.);
        pango_layout_set_font_description(layout, desc);
        pango_font_description_free(desc);
        pango_layout_set_text(layout, string(value).as_ptr(), -1);
        let (mut width, mut height) = (0, 0);
        pango_layout_get_pixel_size(layout, &mut width, &mut height);
        cairo_move_to(
            cr,
            (x - width as f64 / 2.).round(),
            (y - height as f64 / 2.).round(),
        );
        cairo_set_source_rgba(cr, color.0, color.1, color.2, 1.);
        pango_cairo_show_layout(cr, layout);
        g_object_unref(layout);
    }
}

fn file(cr: Ptr, kind: FileKind) {
    let (label, color) = match kind {
        FileKind::Folder => {
            let blue = (0.19, 0.53, 0.95);
            rect(cr, (22., 34., 19., 14.), 3., blue, 1.);
            rect(cr, (22., 38., 42., 27.), 4., blue, 1.);
            rect(cr, (22., 43., 42., 22.), 4., (0.40, 0.75, 1.), 1.);
            return;
        }
        FileKind::Pdf => ("PDF", (0.85, 0.21, 0.24)),
        FileKind::Sheet => ("XLS", (0.08, 0.52, 0.39)),
        FileKind::Archive => ("ZIP", (0.78, 0.39, 0.07)),
        FileKind::Image => ("IMG", (0.13, 0.45, 0.76)),
        FileKind::Audio => ("♪", (0.74, 0.24, 0.56)),
        FileKind::Video => ("▶", (0.44, 0.29, 0.82)),
        FileKind::Document => ("DOC", (0.15, 0.40, 0.82)),
        FileKind::Other => ("", (0.38, 0.42, 0.57)),
    };
    rect(cr, (28., 31., 30., 40.), 4., INK, 0.14);
    rect(cr, (28., 30., 30., 40.), 4., PAPER, 1.);
    rect(cr, (28., 30., 30., 9.), 3., color, 1.);
    for (i, width) in [14., 21., 17.].into_iter().enumerate() {
        rect(cr, (32., 43. + i as f64 * 4., width, 1.7), 0.8, INK, 0.27);
    }
    if !label.is_empty() {
        rect(cr, (23., 54., 30., 13.), 2.5, color, 1.);
        text(cr, label, (38., 60.5), 9., PAPER);
    }
}

pub(super) fn set_icon(source: Ptr, tools: &Tools, index: usize, count: usize) {
    let Some(preview) = Preview::for_item(tools, index, count) else {
        return;
    };
    unsafe {
        let surface = cairo_image_surface_create(0, W, H);
        let cr = cairo_create(surface);
        preview.paint(cr);
        cairo_destroy(cr);
        let pixbuf = gdk_pixbuf_get_from_surface(surface, 0, 0, W, H);
        cairo_surface_destroy(surface);
        if pixbuf.is_null() {
            return;
        }
        let texture = gdk_texture_new_for_pixbuf(pixbuf);
        g_object_unref(pixbuf);
        if !texture.is_null() {
            gtk_drag_source_set_icon(source, texture, 4, 5);
            g_object_unref(texture);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(preview: &Preview) -> Vec<u8> {
        unsafe {
            let surface = cairo_image_surface_create(0, W, H);
            let cr = cairo_create(surface);
            preview.paint(cr);
            cairo_destroy(cr);
            let image = gdk_pixbuf_get_from_surface(surface, 0, 0, W, H);
            cairo_surface_destroy(surface);
            assert!(!image.is_null());
            let len =
                gdk_pixbuf_get_rowstride(image) * (H - 1) + W * gdk_pixbuf_get_n_channels(image);
            let bytes =
                std::slice::from_raw_parts(gdk_pixbuf_read_pixels(image), len as usize).to_vec();
            g_object_unref(image);
            bytes
        }
    }

    #[test]
    fn drag_image_uses_only_existing_thumbnails_and_an_exact_badge() {
        let mut tools = Tools::default();
        tools.shelf.paths = ["sample.png", "folder.zip", "document.pdf"]
            .map(PathBuf::from)
            .to_vec();
        tools.shelf.sizes.insert("folder.zip".into(), None);
        let image = Preview::for_item(&tools, 0, 1).unwrap();
        assert!(image.thumb.is_none());
        let fallback = render(&image);
        let folder = Preview::for_item(&tools, 1, 1).unwrap();
        assert_eq!(folder.kind, FileKind::Folder);
        assert_ne!(render(&folder), fallback);
        let pdf = Preview::for_item(&tools, 2, 2).unwrap();
        assert_eq!(pdf.kind, FileKind::Pdf);
        assert_ne!(render(&pdf), fallback);
        tools
            .hub
            .thumb
            .insert("sample.png".into(), Art::demo().unwrap());
        let single = Preview::for_item(&tools, 0, 1).unwrap();
        assert!(single.thumb.is_some());
        let picture = render(&single);
        assert_ne!(picture, fallback);
        let group = Preview::for_item(&tools, 0, 40).unwrap();
        assert_eq!(group.count, 40);
        let stack = render(&group);
        assert_ne!(stack, picture);
        assert_ne!(stack, render(&Preview::for_item(&tools, 0, 39).unwrap()));
        tools.hub.sharing = true;
        let hidden = Preview::for_item(&tools, 0, 40).unwrap();
        assert_eq!(hidden.kind, FileKind::Other);
        assert_eq!(hidden.count, 1);
        assert!(hidden.thumb.is_none());
        let masked = render(&hidden);
        assert_ne!(masked, picture);
        tools.hub.sharing = false;
        tools.hub.privacy = true;
        assert_eq!(render(&Preview::for_item(&tools, 2, 1).unwrap()), masked);
        assert!(Preview::for_item(&tools, 42, 1).is_none());
    }
}
