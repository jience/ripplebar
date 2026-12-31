//! Only cover images are loaded. Player-controlled strings never reach a shell.
use crate::native::*;
use std::io::Read;
use std::path::Path;
use std::process::Command;

pub type Rgb = (f64, f64, f64);
pub const AMBER: Rgb = (1., 0.43, 0.09);
pub const BLUE: Rgb = (0.04, 0.57, 0.98);
const LIMIT: usize = 4 * 1024 * 1024;

fn read_path(path: &Path) -> Option<Vec<u8>> {
    let meta = path.metadata().ok()?;
    if !meta.is_file() || meta.len() > LIMIT as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= LIMIT).then_some(bytes)
}

pub fn bytes(uri: &str, online: bool) -> Option<Vec<u8>> {
    if uri.starts_with("https://") && online {
        let response = Command::new("curl")
            .args([
                "-q",
                "--globoff",
                "--silent",
                "--fail",
                "--location",
                "--proto",
                "=https",
                "--max-redirs",
                "3",
                "--max-time",
                "6",
                "--max-filesize",
                "4194304",
                "--",
                uri,
            ])
            .output()
            .ok()?;
        return (response.status.success() && response.stdout.len() <= LIMIT)
            .then_some(response.stdout);
    }
    if uri.starts_with('/') {
        return read_path(Path::new(uri));
    }
    if !uri.starts_with("file:///") {
        return None;
    }
    unsafe {
        let file = g_file_new_for_uri(string(uri).as_ptr());
        let raw = g_file_get_path(file);
        let path = text(raw);
        g_free(raw.cast());
        g_object_unref(file);
        read_path(Path::new(&path))
    }
}

pub struct Art {
    pub pixbuf: Ptr,
    surface: std::cell::OnceCell<Ptr>,
    pub color: Rgb,
    pub secondary: Rgb,
}

// gtk_icon_paintable_get_file transfers a GFile reference to the caller.
unsafe fn take_icon_uri(file: Ptr) -> Option<String> {
    if file.is_null() {
        return None;
    }
    unsafe {
        let raw = g_file_get_uri(file);
        g_object_unref(file);
        let uri = text(raw);
        g_free(raw.cast());
        Some(uri)
    }
}

impl Drop for Art {
    fn drop(&mut self) {
        if let Some(surface) = self.surface.take() {
            unsafe {
                cairo_surface_destroy(surface);
            }
        }
        unsafe { g_object_unref(self.pixbuf) }
    }
}

impl Art {
    // The original pixbuf stays in its native channel order for pixel readers.
    // Only Cairo paints from this cached, premultiplied surface.
    pub fn surface(&self) -> Ptr {
        *self
            .surface
            .get_or_init(|| self.gdk_surface().unwrap_or_else(|| self.copy_surface()))
    }

    fn gdk_surface(&self) -> Option<Ptr> {
        unsafe {
            // GDK already converts the pixbuf into a Cairo source. A tiny
            // target gives us the context without a second full-size bitmap.
            let scratch = cairo_image_surface_create(0, 1, 1);
            let ctx = cairo_create(scratch);
            cairo_surface_destroy(scratch);
            gdk_cairo_set_source_pixbuf(ctx, self.pixbuf, 0., 0.);
            let cached = self.retain_source(ctx);
            cairo_destroy(ctx);
            cached
        }
    }

    unsafe fn retain_source(&self, ctx: Ptr) -> Option<Ptr> {
        unsafe {
            let pattern = cairo_get_source(ctx);
            let mut src = NIL;
            if cairo_pattern_get_surface(pattern, &mut src) != 0
                || src.is_null()
                || cairo_surface_get_type(src) != 0 // CAIRO_SURFACE_TYPE_IMAGE
                || cairo_image_surface_get_width(src) != gdk_pixbuf_get_width(self.pixbuf)
                || cairo_image_surface_get_height(src) != gdk_pixbuf_get_height(self.pixbuf)
            {
                return None;
            }
            // RGB24 has implicit opaque alpha. Never use it for a pixbuf
            // with transparency, or discard a pattern's scaling or offset.
            let mut matrix = [0.; 6];
            cairo_pattern_get_matrix(pattern, &mut matrix);
            let format = cairo_image_surface_get_format(src);
            if matrix != [1., 0., 0., 1., 0., 0.]
                || !(format == 0 || format == 1 && gdk_pixbuf_get_n_channels(self.pixbuf) == 3)
            {
                return None;
            }
            // The pattern owns src. Art::drop releases this extra reference.
            Some(cairo_surface_reference(src))
        }
    }

    // Other GDK backends may supply a different pattern or image format.
    fn copy_surface(&self) -> Ptr {
        unsafe {
            let surface = cairo_image_surface_create(
                0,
                gdk_pixbuf_get_width(self.pixbuf),
                gdk_pixbuf_get_height(self.pixbuf),
            );
            let ctx = cairo_create(surface);
            gdk_cairo_set_source_pixbuf(ctx, self.pixbuf, 0., 0.);
            cairo_paint_with_alpha(ctx, 1.);
            cairo_destroy(ctx);
            surface
        }
    }
    pub fn decode(data: &[u8]) -> Option<Self> {
        Self::decode_scaled(data, 192, 192)
    }
    pub fn album(data: &[u8]) -> Option<Self> {
        Self::decode_scaled(data, 1060, 720)
    }
    pub fn demo() -> Option<Self> {
        Self::album(include_bytes!("sunset.jpg"))
    }
    fn decode_scaled(data: &[u8], width: i32, height: i32) -> Option<Self> {
        if data.is_empty() || data.len() > LIMIT {
            return None;
        }
        unsafe {
            // The stream borrows data only for this synchronous decode.
            let stream =
                g_memory_input_stream_new_from_data(data.as_ptr(), data.len() as isize, NIL);
            let pixbuf = gdk_pixbuf_new_from_stream_at_scale(stream, width, height, 1, NIL, NIL);
            g_object_unref(stream);
            if pixbuf.is_null() {
                return None;
            }
            let w = gdk_pixbuf_get_width(pixbuf);
            let h = gdk_pixbuf_get_height(pixbuf);
            let stride = gdk_pixbuf_get_rowstride(pixbuf);
            let channels = gdk_pixbuf_get_n_channels(pixbuf);
            let pixels = gdk_pixbuf_read_pixels(pixbuf);
            let mut palette = Palette::default();
            let step = (w.max(h) as usize / 96).max(2);
            for y in (0..h).step_by(step) {
                for x in (0..w).step_by(step) {
                    let p = pixels.add((y * stride + x * channels) as usize);
                    if channels == 4 && *p.add(3) < 128 {
                        continue;
                    }
                    palette.sample(*p, *p.add(1), *p.add(2));
                }
            }
            let (color, secondary) = palette.colors();
            Some(Self {
                pixbuf,
                surface: Default::default(),
                color,
                secondary,
            })
        }
    }

    pub fn icon(display: Ptr, name: &str) -> Option<Self> {
        if name.is_empty() || name.len() > 2048 || name == "demo" {
            return None;
        }
        let uri = if name.starts_with("file:///") || name.starts_with('/') {
            name.to_owned()
        } else {
            if display.is_null() || name.contains('/') {
                return None;
            }
            unsafe {
                let theme = gtk_icon_theme_get_for_display(display);
                let icon =
                    gtk_icon_theme_lookup_icon(theme, string(name).as_ptr(), NIL, 48, 2, 0, 0);
                if icon.is_null() {
                    return None;
                }
                let file = gtk_icon_paintable_get_file(icon);
                g_object_unref(icon);
                take_icon_uri(file)?
            }
        };
        Self::decode(&bytes(&uri, false)?)
    }
}

// Vote by hue and saturation, so dark backgrounds do not wash out small accents.
#[derive(Default)]
struct Palette {
    bins: [[f64; 4]; 12],
}
impl Palette {
    fn sample(&mut self, r: u8, g: u8, b: u8) {
        let (r, g, b) = (r as f64 / 255., g as f64 / 255., b as f64 / 255.);
        let hi = r.max(g).max(b);
        let d = hi - r.min(g).min(b);
        if hi < 0.1 || d < 0.065 {
            return;
        }
        let hue = if hi == r {
            (g - b) / d
        } else if hi == g {
            (b - r) / d + 2.
        } else {
            (r - g) / d + 4.
        };
        let bin = &mut self.bins[(hue.rem_euclid(6.) * 2.).floor() as usize % 12];
        let weight = d * hi.sqrt();
        for (sum, v) in bin.iter_mut().zip([r / hi, g / hi, b / hi, 1.]) {
            *sum += v * weight;
        }
    }
    fn colors(&self) -> (Rgb, Rgb) {
        let mut sorted = self.bins;
        sorted.sort_by(|a, b| b[3].total_cmp(&a[3]));
        let rgb = |[r, g, b, n]: [f64; 4]| (r / n, g / n, b / n);
        if sorted[0][3] == 0. {
            return ((0.75, 0.78, 0.86), (0.3, 0.4, 0.55));
        }
        let first = rgb(sorted[0]);
        for bin in &sorted[1..] {
            if bin[3] < sorted[0][3] * 0.015 {
                break;
            }
            let c = rgb(*bin);
            if (c.0 - first.0).abs() + (c.1 - first.1).abs() + (c.2 - first.2).abs() > 0.85 {
                return (first, c);
            }
        }
        (first, first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compare the entire output, including partially covered edge pixels.
    unsafe fn render(
        surface: Ptr,
        dimensions: (i32, i32),
        zoom: f64,
        angle: f64,
        alpha: f64,
    ) -> Vec<u32> {
        unsafe extern "C" {
            fn cairo_surface_flush(surface: Ptr);
            fn cairo_image_surface_get_data(surface: Ptr) -> *const u32;
        }
        let (w, h) = dimensions;
        let (width, height) = (
            (w as f64 * zoom).ceil() as i32,
            (h as f64 * zoom).ceil() as i32,
        );
        unsafe {
            let dest = cairo_image_surface_create(0, width, height);
            let ctx = cairo_create(dest);
            cairo_translate(ctx, width as f64 * 0.5, height as f64 * 0.5);
            cairo_rotate(ctx, angle);
            cairo_scale(ctx, zoom, zoom);
            cairo_set_source_surface(ctx, surface, w as f64 * -0.5, h as f64 * -0.5);
            cairo_paint_with_alpha(ctx, alpha);
            cairo_destroy(ctx);
            cairo_surface_flush(dest);
            let pixels = cairo_image_surface_get_data(dest);
            assert!(!pixels.is_null());
            let data = std::slice::from_raw_parts(pixels, (width * height) as usize).to_vec();
            cairo_surface_destroy(dest);
            data
        }
    }

    #[test]
    fn retained_covers_match_full_argb_output_and_keep_pixbuf_channels() {
        let inputs: [(&[u8], i32); 2] = [
            (include_bytes!("sunset.jpg"), 3),
            (include_bytes!("draw/demo/files.svg"), 4),
        ];
        for (input, channels) in inputs {
            let art = Art::album(input).unwrap();
            unsafe {
                let w = gdk_pixbuf_get_width(art.pixbuf);
                let h = gdk_pixbuf_get_height(art.pixbuf);
                let original = || {
                    assert_eq!(gdk_pixbuf_get_n_channels(art.pixbuf), channels);
                    let len = (h - 1) * gdk_pixbuf_get_rowstride(art.pixbuf) + w * channels;
                    std::slice::from_raw_parts(gdk_pixbuf_read_pixels(art.pixbuf), len as usize)
                        .to_vec()
                };
                let before = original();
                let expected = art.copy_surface();
                let shared = art.gdk_surface().expect("GDK image source");
                for (zoom, angle, opacity) in [
                    (1., 0., 1.),
                    (36. / h as f64, 0., 1.),
                    (108. * 1.25 / h as f64, -0.065, 0.65),
                    (118. * 1.6 / h as f64, 0., 0.34),
                    (0.85, 0.12, 1.),
                ] {
                    assert!(
                        render(expected, (w, h), zoom, angle, opacity)
                            == render(shared, (w, h), zoom, angle, opacity),
                        "different output for {channels} channels at {zoom}x, angle {angle}, opacity {opacity}"
                    );
                }
                cairo_surface_destroy(shared);
                cairo_surface_destroy(expected);
                assert_eq!(art.surface(), art.surface());
                assert!(before == original());
            }
        }
    }

    #[test]
    fn incompatible_patterns_require_the_copy_path() {
        let art = Art::decode(include_bytes!("draw/demo/files.svg")).unwrap();
        unsafe {
            let target = cairo_image_surface_create(0, 1, 1);
            let ctx = cairo_create(target);
            assert!(art.retain_source(ctx).is_none());
            gdk_cairo_set_source_pixbuf(ctx, art.pixbuf, 1., 0.);
            assert!(art.retain_source(ctx).is_none());
            let w = gdk_pixbuf_get_width(art.pixbuf);
            let h = gdk_pixbuf_get_height(art.pixbuf);
            for (fmt, width) in [(0, w - 1), (1, w)] {
                let incompatible = cairo_image_surface_create(fmt, width, h);
                cairo_set_source_surface(ctx, incompatible, 0., 0.);
                cairo_surface_destroy(incompatible);
                assert!(art.retain_source(ctx).is_none());
            }
            cairo_destroy(ctx);
            cairo_surface_destroy(target);
        }
    }

    #[test]
    fn icon_uri_releases_the_backing_file() {
        use std::sync::atomic::{AtomicBool, Ordering};
        static RELEASED: AtomicBool = AtomicBool::new(false);
        unsafe extern "C" {
            fn gtk_icon_paintable_new_for_file(file: Ptr, size: i32, scale: i32) -> Ptr;
            fn g_object_weak_ref(object: Ptr, notify: unsafe extern "C" fn(Ptr, Ptr), data: Ptr);
        }
        unsafe extern "C" fn released(_: Ptr, _: Ptr) {
            RELEASED.store(true, Ordering::Relaxed);
        }
        let path = string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/sunset.jpg"));
        unsafe {
            assert!(take_icon_uri(NIL).is_none());
            let file = g_file_new_for_path(path.as_ptr());
            let icon = gtk_icon_paintable_new_for_file(file, 48, 2);
            g_object_unref(file);
            // GTK may return a different GFile than the one used at construction.
            let owned = gtk_icon_paintable_get_file(icon);
            assert!(!owned.is_null());
            g_object_weak_ref(owned, released, NIL);
            g_object_unref(icon);
            let uri = take_icon_uri(owned).unwrap();
            assert!(uri.ends_with("/src/sunset.jpg"));
            assert!(
                RELEASED.load(Ordering::Relaxed),
                "icon left a GFile reference alive"
            );
        }
    }

    #[test]
    fn hue_selection() {
        let mut p = Palette::default();
        for _ in 0..100 {
            p.sample(10, 10, 10);
        }
        p.sample(255, 100, 0);
        p.sample(0, 80, 160);
        let (a, b) = p.colors();
        assert_eq!(a.0, 1.);
        assert_eq!(b.2, 1.);
    }
    #[test]
    fn invalid_art() {
        assert!(Art::decode(b"broken").is_none());
        assert!(Art::icon(NIL, "folder").is_none());
        assert!(bytes("http://invalid", true).is_none());
        assert!(bytes("https://example.invalid", false).is_none());
    }
}
