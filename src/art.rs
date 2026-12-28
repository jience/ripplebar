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
    // Keep the premultiplied Cairo pixels for the current cover. Rebuilding them
    // for every animation frame is especially expensive for full-width photos.
    pub fn surface(&self) -> Ptr {
        *self.surface.get_or_init(|| unsafe {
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
        })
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
            if name.contains('/') {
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
                let mut uri = String::new();
                if !file.is_null() {
                    let raw = g_file_get_uri(file);
                    uri = text(raw);
                    g_free(raw.cast());
                }
                g_object_unref(icon);
                uri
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
        assert!(bytes("http://invalid", true).is_none());
        assert!(bytes("https://example.invalid", false).is_none());
    }
}
