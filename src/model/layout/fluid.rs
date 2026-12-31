//! A shared cross-section for the painted outline and the Wayland input mask.
use super::*;

// The ends peel away first. Keep a narrow waist until the two surfaces part.
fn gap_fraction(split: f64, y: f64, height: f64) -> f64 {
    let z = (2. * y / height - 1.).clamp(-1., 1.);
    let start = 0.62 * (1. - z * z);
    let t = ((split - start) / (1. - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Shape {
    /// Feather the incoming controls around a closing seam so the divider
    /// cannot slice through a label or leave half a button actionable.
    pub(crate) fn merge_fade(self) -> Option<(f64, f64, f64)> {
        if !self.fluid || self.split <= 0.1 || matches!(self.layout, Layout::Pair(_)) {
            return None;
        }
        let reach = (self.w * 0.18).min(80.);
        let t = ((self.split - 0.1) / 0.55).min(1.);
        // Fade in place once the waist closes, so both halves of a button
        // reappear together instead of a narrow stripe wiping over its icon.
        let alpha = 1. - t * t * (3. - 2. * t);
        Some((CX + self.seam.0 * self.w, reach, alpha))
    }

    /// Once the single island owns the layout the former divider still follows
    /// its changing width, until the two sides have fully rejoined.
    pub(crate) fn closing_gap_at(self, y: f64) -> Option<(f64, f64)> {
        if self.split <= 0. || self.h <= 0. || matches!(self.layout, Layout::Pair(_)) {
            return None;
        }
        let mut width = self.seam.1 * self.w * self.split;
        if self.fluid {
            let radius = self.radius.min(self.h * 0.5);
            let d = (radius - y.min(self.h - y)).max(0.);
            let inset = radius - (radius * radius - d * d).max(0.).sqrt();
            width = (width + 2. * inset) * gap_fraction(self.split, y, self.h);
        }
        let mid = CX + self.seam.0 * self.w;
        (width >= 0.5).then_some((mid - width / 2., mid + width / 2.))
    }
}

/// A single frame's logical geometry, before the outer projection. Both
/// outlines and input spans use the same card translations and neck.
pub(crate) struct PairGeometry {
    pub cards: [Option<Card>; 3],
    pub shifts: [f64; 3],
    pub scale: (f64, f64),
    neck: Option<(f64, f64, f64, bool)>,
}

impl PairGeometry {
    #[inline(always)]
    pub fn new(shape: Shape, pair: Pair) -> Self {
        let cards = pair.cards(shape.radius);
        let (w, h) = Pair::card_size(&cards);
        let shift = shape.shift_amount(w);
        let neck = if let [Some(a), Some(b), _] = cards {
            (shape.fluid && shape.split < 1.).then_some((
                shape.split,
                a.y.max(b.y),
                (a.y + a.h).min(b.y + b.h),
                a.y + a.h != b.y + b.h,
            ))
        } else {
            None
        };
        Self {
            cards,
            shifts: [shift, -shift, 0.],
            scale: (shape.w / w, shape.h / h),
            neck,
        }
    }

    #[inline(always)]
    pub fn spans(&self, y: f64) -> [Option<(f64, f64)>; 3] {
        let mut spans = std::array::from_fn(|i| {
            let (l, r) = self.cards[i]?.span(y)?;
            Some((l + self.shifts[i], r + self.shifts[i]))
        });
        if let (Some((split, top, bottom, taper)), [Some((_, l)), Some((r, _)), _]) =
            (self.neck, &mut spans)
        {
            let mut fill = 1. - gap_fraction(split, y - top, bottom - top);
            // When only the companion ends here, taper into the continuing card.
            if taper {
                fill *= ((bottom - y) / 12.).clamp(0., 1.);
            }
            let extension = (*r - *l) * 0.5 * fill;
            *l += extension;
            *r -= extension;
            if *r - *l < 0.5 {
                // A subpixel slit would only leave an antialiased hairline.
                let center = (*l + *r) * 0.5;
                *l = center;
                *r = center;
            }
        }
        spans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_edge_rows_align_with_each_card_and_the_input_transform() {
        for pair in [
            Pair::Mini,
            Pair::Triple,
            Pair::Player,
            Pair::Spectrum,
            Pair::Tools(Panel::Files, Side::Focus),
            Pair::Tools(Panel::Monitor, Side::Music),
            Pair::Notice(Side::Focus),
            Pair::Notice(Side::Music),
        ] {
            let mut shape = Shape::presented(Mode::Expanded, Layout::Pair(pair));
            shape.w *= 0.86;
            shape.h *= 0.94;
            for split in [0., 0.2, 0.62, 0.91, 1.] {
                shape.split = split;
                let frame = PairGeometry::new(shape, pair);
                assert_eq!(frame.scale, shape.transform());
                assert_eq!(frame.shifts, std::array::from_fn(|i| shape.card_shift(i)));
                let [Some(a), Some(b), _] = frame.cards else {
                    unreachable!()
                };
                assert_eq!(a.y, b.y);
                assert!(a.h >= b.h);
                for i in 0..(b.h * 4.) as usize {
                    let spans = frame.spans(a.y + i as f64 / 4.);
                    assert!(spans[0].is_some() && spans[1].is_some());
                }
                assert!(frame.spans(a.y + b.h)[1].is_none());
                assert!(frame.spans(a.y + b.h - 1e-6)[1].is_some());
            }
        }
    }
}
