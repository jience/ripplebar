//! The hit region is a union of integer rectangles. Coalesce identical spans
//! vertically and only ask GTK to replace the region when the pixels change.
use super::*;

#[derive(Default)]
pub(super) struct InputRegion {
    signature: Option<(Layout, bool, [f64; 8])>,
    last: Vec<Rect>,
    pending: Vec<Rect>,
    dirty: bool,
    force: bool,
    blur: Option<(i32, i32, i32, i32)>,
}

impl InputRegion {
    pub fn invalidate(&mut self) {
        self.signature = None;
        self.force = true;
    }

    pub fn update(&mut self, shape: Shape, projection: Projection, glass: bool) -> Option<String> {
        let scale = projection.scale;
        let height = if shape.opacity < 0.05 {
            0
        } else {
            (shape.h * scale).round() as i32
        };
        let blur = (glass && height > 0).then(|| {
            (
                (shape.w * scale).round() as i32,
                height,
                (shape.radius * scale).ceil() as i32,
                // One extra pixel covers fractional centering and size rounding.
                (shape.glass_inset() * scale).ceil() as i32 + 1,
            )
        });
        let change = (blur != self.blur || self.force && glass).then(|| {
            self.blur = blur;
            // Older Shell sessions still use the third field as the corner radius.
            blur.map_or_else(String::new, |(w, h, r, pad)| format!("{w},{h},{r},{pad}"))
        });
        let key = (
            shape.layout,
            shape.fluid,
            [
                shape.w,
                shape.h,
                shape.radius,
                shape.split,
                shape.seam.0,
                shape.seam.1,
                projection.center,
                if height == 0 { 0. } else { scale },
            ],
        );
        if self.signature == Some(key) {
            return change;
        }
        self.signature = Some(key);
        self.pending.clear();
        let mut tail: [Option<usize>; 3] = [None; 3];
        for y in 0..height {
            for (i, span) in shape
                .spans((y as f64 + 0.5) / scale)
                .into_iter()
                .enumerate()
            {
                let Some((l, r)) = span else { continue };
                let x = projection.x(l).round() as i32;
                let width = projection.x(r).round() as i32 - x;
                if width <= 0 {
                    continue;
                }
                if let Some(k) = tail[i] {
                    let rect = &mut self.pending[k];
                    if rect.x == x && rect.width == width && rect.y + rect.height == y {
                        rect.height += 1;
                        continue;
                    }
                }
                tail[i] = Some(self.pending.len());
                self.pending.push(Rect {
                    x,
                    y,
                    width,
                    height: 1,
                });
            }
        }
        if self.force || self.pending != self.last {
            std::mem::swap(&mut self.last, &mut self.pending);
            self.dirty = true;
        }
        self.force = false;
        change
    }

    pub fn apply(&mut self, surface: Ptr) {
        if !self.dirty {
            return;
        }
        unsafe {
            let region = cairo_region_create_rectangles(self.last.as_ptr(), self.last.len() as i32);
            gdk_surface_set_input_region(surface, region);
            cairo_region_destroy(region);
        }
        self.dirty = false;
    }
}

#[test]
fn glass_blur_fits_the_bottom_curve_without_full_radius_side_gutters() {
    for mode in [Mode::AiSummary, Mode::Panel(Panel::Usage), Mode::Expanded] {
        for scale in [0.85, 1., 1.25, 1.6] {
            for radius in [8., 28., 40.] {
                let mut shape = Shape::for_mode(mode);
                shape.scale = scale;
                shape.radius = radius;
                let p = Surface::MAX.project(shape);
                let mut region = InputRegion::default();
                let packet = region.update(shape, p, true).unwrap();
                let dims: Vec<i32> = packet.split(',').map(|n| n.parse().unwrap()).collect();
                assert_eq!(dims.len(), 4);
                let (w, h, inset) = (dims[0], dims[1], dims[3]);
                let r = radius.min(shape.h * 0.45) * p.scale;
                assert!(f64::from(inset) < r / 2. + 1.);
                let bottom = f64::from(h - inset) / p.scale;
                let half_width = (f64::from(w) / 2. - f64::from(inset) + 0.5) / p.scale;
                assert!(half_width <= shape.half_width(bottom));
                assert_eq!(region.update(shape, p, true), None);
                assert_eq!(region.update(shape, p, false), Some(String::new()));
            }
        }
    }
}

#[test]
fn regions_match_each_original_scanline() {
    let mut cache = InputRegion::default();
    cache.invalidate();
    let mode = Mode::Panel(Panel::Usage);
    for layout in [
        Layout::Standard,
        Layout::Pair(Pair::Spectrum),
        Layout::Pair(Pair::Tools(Panel::Usage, Side::Focus)),
        Layout::Pair(Pair::Triple),
    ] {
        for scale in [0.85, 1.25, 1.6] {
            let mut shape = Shape::presented(mode, layout);
            shape.scale = scale;
            let p = Surface::MAX.project(shape);
            cache.update(shape, p, false);
            let mut count = 0;
            for y in 0..(shape.h * scale).round() as i32 {
                let expected: Vec<_> = shape
                    .spans((y as f64 + 0.5) / scale)
                    .into_iter()
                    .flatten()
                    .map(|(l, r)| (p.x(l).round() as i32, p.x(r).round() as i32))
                    .filter(|(l, r)| l < r)
                    .collect();
                count += expected.len();
                let mut actual: Vec<_> = cache
                    .last
                    .iter()
                    .filter(|r| r.y <= y && y < r.y + r.height)
                    .map(|r| (r.x, r.x + r.width))
                    .collect();
                actual.sort_unstable();
                assert_eq!(actual, expected);
            }
            println!("{layout:?} {scale}: {count} -> {}", cache.last.len());
            assert!(cache.last.len() < count);
            cache.dirty = false;
            shape.opacity = 0.9;
            cache.update(shape, p, false);
            assert!(!cache.dirty);
        }
    }
    cache.update(
        Shape::for_mode(Mode::Hidden),
        Surface::MAX.project(Shape::for_mode(Mode::Hidden)),
        false,
    );
    assert!(cache.last.is_empty());
}
