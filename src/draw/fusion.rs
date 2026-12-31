//! Join the inner edges only. The outer corners keep their exact Cairo arcs.
use super::*;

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

    pub(super) fn card_path(&self, c: &Canvas, pair: Pair, index: usize, card: Card) {
        let Card { x, y, w, h, r, .. } = card;
        let s = self.shape;
        let shift = s.card_shift(index);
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
            for i in 0..=steps {
                let dy = if index == 0 { i } else { steps - i } as f64 / 4.;
                // Card::span uses half-open bounds. Sample inside the bottom edge.
                let spans = s.pair_spans(pair, y + dy.min(h - 1e-6));
                if let Some((l, r)) = spans[index] {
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
                    cairo_line_to(cr, edge - shift, y + dy.min(h));
                }
            }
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
                for i in 0..=(s.h * 4.).ceil() as usize {
                    let y = (i as f64 / 4.).min(s.h);
                    let (l, r) = s.closing_gap_at(y).unwrap_or((mid, mid));
                    cairo_line_to(cr, if left { l } else { r }, y);
                }
                cairo_line_to(cr, outside, s.h);
                cairo_close_path(cr);
            }
            cairo_clip(cr);
        }
    }
}
