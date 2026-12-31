//! Join the inner edges only. The outer corners keep their exact Cairo arcs.
use super::*;

// Samples run in one vertical direction. Keep the endpoints of an exactly
// straight run and send every point of the curved parts to Cairo unchanged.
fn trace(cr: Ptr, points: impl Iterator<Item = (f64, f64)>) {
    let mut previous = f64::NAN;
    let mut pending = None;
    for (x, y) in points {
        if previous == x {
            pending = Some(y);
            continue;
        }
        unsafe {
            if let Some(y) = pending.take() {
                cairo_line_to(cr, previous, y);
            }
            cairo_line_to(cr, x, y);
        }
        previous = x;
    }
    if let Some(y) = pending {
        unsafe { cairo_line_to(cr, previous, y) }
    }
}

impl View<'_> {
    /// Always paint the current model. In particular, a dismissed notification
    /// is never retained for a crossfade, even during a reversal.
    pub(super) fn content_reveal(&self) -> f64 {
        if !self.motion_enabled() || self.tools.hub.sharing {
            return 1.;
        }
        let progress = if self.mode == Mode::Notice {
            self.shape.note
        } else {
            1. - self.shape.note
        };
        (0.25 + progress).clamp(0., 1.)
    }

    pub(super) fn card_path(
        &self,
        c: &Canvas,
        geometry: &PairGeometry,
        index: usize,
        card: Card,
        companion: &mut Vec<f64>,
    ) {
        let Card { x, y, w, h, r, .. } = card;
        let shift = geometry.shifts[index];
        let cr = c.0;
        let steps = (h * 4.).ceil() as usize;
        unsafe {
            cairo_new_path(cr);
            if index == 0 {
                cairo_arc(cr, x + r, y + h - r, r, FRAC_PI_2, PI);
                cairo_arc(cr, x + r, y + r, r, PI, PI + FRAC_PI_2);
            } else {
                cairo_arc(cr, x + w - r, y + r, r, -FRAC_PI_2, 0.);
                cairo_arc(cr, x + w - r, y + h - r, r, 0., FRAC_PI_2);
            }
            if index == 0 {
                // The two cards start at the same y. Keep just the matching
                // inner x coordinates for the reverse pass (at most 929 f64s).
                companion.reserve(steps + 1);
            }
            trace(
                cr,
                (0..=steps).filter_map(|i| {
                    let row = if index == 0 { i } else { steps - i };
                    let dy = row as f64 / 4.;
                    if index == 1 {
                        if let Some(&edge) = companion.get(row) {
                            return Some((edge - shift, y + dy.min(h)));
                        }
                    }
                    // A shorter companion's bottom is outside its half-open
                    // span on the first pass. Sample just inside that edge.
                    let spans = geometry.spans(y + dy.min(h - 1e-6));
                    if index == 0 {
                        if let Some((edge, _)) = spans[1] {
                            companion.push(edge);
                        }
                    }
                    let (l, r) = spans[index]?;
                    // Overlap the two antialiased edges only where there is no gap.
                    let edge = if index == 0 {
                        r + if spans[1].is_some_and(|b| b.0 - r < 1e-6) {
                            0.8
                        } else {
                            0.
                        }
                    } else {
                        l
                    };
                    Some((edge - shift, y + dy.min(h)))
                }),
            );
            cairo_close_path(cr);
        }
    }

    pub(super) fn clip_merge(&self, cr: Ptr) {
        let s = self.shape;
        if s.split <= 0. || s.seam.1 <= 0. {
            return;
        }
        let mid = CX + s.seam.0 * s.w;
        unsafe {
            cairo_new_path(cr);
            for left in [true, false] {
                let outside = if left { -32. } else { WIDTH as f64 + 32. };
                cairo_move_to(cr, outside, 0.);
                trace(
                    cr,
                    (0..=(s.h * 4.).ceil() as usize).map(|i| {
                        let y = (i as f64 / 4.).min(s.h);
                        let (l, r) = s.closing_gap_at(y).unwrap_or((mid, mid));
                        (if left { l } else { r }, y)
                    }),
                );
                cairo_line_to(cr, outside, s.h);
                cairo_close_path(cr);
            }
            cairo_clip(cr);
        }
    }
}
