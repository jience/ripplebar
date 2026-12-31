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

    /// Coordinates include inward card translation but precede the outer scale.
    pub(crate) fn pair_spans(self, pair: Pair, y: f64) -> [Option<(f64, f64)>; 3] {
        let cards = pair.cards(self.radius);
        let mut spans = std::array::from_fn(|i| {
            let (l, r) = cards[i]?.span(y)?;
            let shift = self.card_shift(i);
            Some((l + shift, r + shift))
        });
        if !self.fluid || self.split >= 1. {
            return spans;
        }
        if let ([Some(a), Some(b), _], [Some((_, l)), Some((r, _)), _]) = (cards, &mut spans) {
            let top = a.y.max(b.y);
            let bottom = (a.y + a.h).min(b.y + b.h);
            let mut fill = 1. - gap_fraction(self.split, y - top, bottom - top);
            // When only the companion ends here, taper into the continuing card.
            if a.y + a.h != b.y + b.h {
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
