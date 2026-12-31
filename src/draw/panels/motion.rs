//! Enter the destination once. The frame clock stores panel identities and
//! card positions, never text, thumbnails or an image of the outgoing view.
use super::*;
use crate::hub::{CardPosition, PanelScene};

type Bounds = (f64, f64, f64, f64);

// Profile durations follow the outer spring. Short profiles also travel less
// so quick keyboard changes stay legible.
fn timing(profile: MotionProfile) -> (f64, f64) {
    match profile {
        MotionProfile::Soft => (0.28, 0.84),
        MotionProfile::Balanced => (0.22, 1.),
        MotionProfile::Snappy => (0.16, 0.68),
    }
}

impl Tools {
    /// Called after page normalization and drag dwell. A true return requests
    /// another frame from the existing GTK clock, not a persistent timer.
    pub(crate) fn update_panel_motion(&mut self, mode: Mode, at: f64, enabled: bool) -> bool {
        let h = &self.hub;
        let active = enabled && !h.style.lite && !h.sharing && !h.privacy && h.style.speed > 0.;
        let panel = match mode {
            Mode::Panel(panel) if active && !matches!(panel, Panel::Detail(_)) => panel,
            _ => {
                self.hub.style.panel_motion = Default::default();
                return false;
            }
        };
        let mut scene = PanelScene {
            panel,
            menu: h.more_cursor.is_some(),
            page: 0,
            cards: [None; 7],
        };
        if panel == Panel::Dashboard && !scene.menu {
            let board = self.dashboard();
            scene.page = board.page;
            for (i, &widget) in board.visible().iter().enumerate() {
                scene.cards[i] = Some(CardPosition {
                    panel: widget,
                    bounds: board.rect(i),
                });
            }
        }
        let style = &mut self.hub.style;
        let state = &mut style.panel_motion;
        if state.current.as_ref() != Some(&scene) {
            state.previous = state.current.replace(scene);
            state.started = at;
        }
        let (duration, _) = timing(style.profile);
        if !(0. ..duration).contains(&((at - state.started) * style.speed)) {
            state.previous = None;
        }
        state.previous.is_some()
    }
}

/// A short-lived Cairo group for this paint only. The destination clip stays
/// fixed before translating so content never enters a neighbouring hit area.
pub(in crate::draw) struct Pass {
    cr: Ptr,
    alpha: f64,
}

impl Pass {
    fn start(c: &Canvas, (x, y, w, h): Bounds, dx: f64, dy: f64, alpha: f64) -> Self {
        unsafe {
            cairo_save(c.0);
            cairo_new_path(c.0);
            cairo_rectangle(c.0, x, y, w, h);
            cairo_clip(c.0);
            cairo_push_group(c.0);
            cairo_translate(c.0, dx, dy);
        }
        Self { cr: c.0, alpha }
    }
}

impl Drop for Pass {
    fn drop(&mut self) {
        unsafe {
            cairo_pop_group_to_source(self.cr);
            cairo_paint_with_alpha(self.cr, self.alpha);
            cairo_restore(self.cr);
        }
    }
}

fn ease(u: f64) -> f64 {
    1. - (1. - u).powi(3)
}

struct Transition<'a> {
    old: &'a PanelScene,
    new: &'a PanelScene,
    u: f64,
    travel: f64,
}

impl Transition<'_> {
    fn inside_dashboard(&self) -> bool {
        self.old.panel == Panel::Dashboard
            && self.new.panel == Panel::Dashboard
            && !self.old.menu
            && !self.new.menu
    }

    fn card_offset(&self, slot: usize, panel: Panel, bounds: Bounds) -> Option<(f64, f64, f64)> {
        let current = self.new.cards.get(slot).copied().flatten()?;
        // A second input can arrive between the GTK tick and paint.
        if !self.inside_dashboard() || current.panel != panel || current.bounds != bounds {
            return None;
        }
        let (x, y, w, h) = bounds;
        let (dx, dy) = if self.old.page != self.new.page {
            (
                if self.new.page > self.old.page {
                    14.
                } else {
                    -14.
                },
                0.,
            )
        } else if let Some(previous) = self
            .old
            .cards
            .iter()
            .flatten()
            .find(|card| card.panel == panel)
        {
            if *previous == current {
                return None;
            }
            let (px, py, pw, ph) = previous.bounds;
            (
                (px - x + (pw - w) * 0.5).clamp(-16., 16.),
                (py - y + (ph - h) * 0.5).clamp(-10., 10.),
            )
        } else {
            (0., 7.)
        };
        // A brief stagger with a common finish for the final row.
        let delay = slot as f64 * 0.026;
        let u = ((self.u - delay) / (1. - delay)).clamp(0., 1.);
        let remaining = 1. - ease(u);
        Some((
            dx * remaining * self.travel,
            dy.clamp(-h * 0.14, h * 0.14) * remaining * self.travel,
            1. - 0.64 * remaining,
        ))
    }
}

impl View<'_> {
    fn panel_transition(&self, panel: Panel) -> Option<Transition<'_>> {
        let h = &self.tools.hub;
        if !self.motion_enabled() || h.privacy || h.sharing || self.mode != Mode::Panel(panel) {
            return None;
        }
        let state = &h.style.panel_motion;
        let old = state.previous.as_ref()?;
        let new = state.current.as_ref()?;
        let (duration, travel) = timing(h.style.profile);
        let u = (self.time - state.started) * h.style.speed / duration;
        if new.panel != panel || new.menu != h.more_cursor.is_some() || !(0. ..1.).contains(&u) {
            return None;
        }
        Some(Transition {
            old,
            new,
            u,
            travel,
        })
    }

    pub(super) fn panel_pass(&self, c: &Canvas, panel: Panel) -> Option<Pass> {
        let t = self.panel_transition(panel)?;
        if t.inside_dashboard() {
            return None;
        }
        let h = &self.tools.hub;
        let anchor = |scene: &PanelScene| {
            let action = if scene.menu || h.overflow().contains(&scene.panel) {
                Action::More
            } else {
                Action::Select(scene.panel)
            };
            h.navigation()
                .find_map(|(target, x, w)| (target == action).then_some(x + w * 0.5))
        };
        let progress = ease(t.u);
        if let (Some(from), Some(to)) = (anchor(t.old), anchor(t.new)) {
            if from != to {
                let x = from + (to - from) * progress;
                let pulse = (PI * t.u).sin();
                let width = 10. + 22. * pulse;
                let tint = if self.mist() {
                    material::PURPLE
                } else {
                    player::JADE
                };
                c.color(tint, 0.76 * pulse);
                c.pill(x - width * 0.5, 37.5, width, 2.);
            }
        }
        let over_body = h
            .style
            .light_point
            .is_some_and(|(x, y)| !self.shape.panel_header_contains(x, y));
        let (dx, dy) = if panel == Panel::Dashboard && !t.new.menu || over_body {
            (0., 0.)
        } else if t.new.menu || t.old.menu {
            (0., if t.new.menu { -6. } else { 6. })
        } else {
            (h.style.direction * 14., 0.)
        };
        let remaining = 1. - progress;
        Some(Pass::start(
            c,
            (63., 42., 386., 184.),
            dx * remaining * t.travel,
            dy * remaining * t.travel,
            1. - 0.72 * remaining,
        ))
    }

    pub(in crate::draw) fn card_pass(
        &self,
        c: &Canvas,
        slot: usize,
        panel: Panel,
        bounds: Bounds,
    ) -> Option<Pass> {
        let t = self.panel_transition(Panel::Dashboard)?;
        if self.tools.arrange.drag.is_some()
            || self.hot == Some(Hit::Tool(Action::Select(panel)))
            || panel == Panel::Focus && self.hot == Some(Hit::Tool(Action::ToggleFocus))
        {
            return None;
        }
        let (dx, dy, alpha) = t.card_offset(slot, panel, bounds)?;
        Some(Pass::start(c, bounds, dx, dy, alpha))
    }

    pub(in crate::draw) fn page_weight(&self, dot: usize, page: usize) -> f64 {
        let selected = if dot == page { 1. } else { 0. };
        let Some(t) = self.panel_transition(Panel::Dashboard) else {
            return selected;
        };
        if !t.inside_dashboard() || t.new.page != page || t.old.page == page {
            return selected;
        }
        if t.old.page == dot {
            1. - ease(t.u)
        } else {
            ease(t.u)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" {
        fn cairo_surface_flush(surface: Ptr);
        fn cairo_image_surface_get_data(surface: Ptr) -> *const u32;
        fn cairo_status(cr: Ptr) -> i32;
    }

    fn view(tools: &Tools, panel: Panel, time: f64) -> View<'_> {
        let mode = Mode::Panel(panel);
        View {
            tools,
            mode,
            time,
            shape: Shape::presented(mode, tools.hub.layout(mode, false)),
            animate: true,
            pulse: None,
            opacity: 1.,
            track: None,
            cover: None,
            notice: None,
            chat_badge: None,
            indicator: None,
            icon: None,
            drag: None,
            volume_drag: None,
            glow: 0.,
            hot: None,
        }
    }

    #[test]
    fn menu_and_tabs_use_the_frame_clock_and_obey_speed_and_profile() {
        for (profile, duration) in [
            (MotionProfile::Balanced, 0.22),
            (MotionProfile::Snappy, 0.16),
            (MotionProfile::Soft, 0.28),
        ] {
            let mut t = Tools::default();
            t.hub.style.profile = profile;
            t.hub.style.speed = 2.;
            let mode = Mode::Panel(Panel::Focus);
            assert!(!t.update_panel_motion(Mode::Panel(Panel::Files), 1., true));
            assert!(t.update_panel_motion(mode, 2., true));
            assert!(t.update_panel_motion(mode, 2. + duration * 0.49, true));
            assert!(!t.update_panel_motion(mode, 2. + duration * 0.51, true));
            t.hub.toggle_more(Panel::Focus);
            assert!(t.update_panel_motion(mode, 3., true));
            t.hub.more_cursor = Some(2);
            assert!(!t.update_panel_motion(mode, 3.5, true));
            t.hub.toggle_more(Panel::Focus);
            assert!(t.update_panel_motion(mode, 4., true));
            assert!(!t.update_panel_motion(mode, 5., true));
        }
    }

    #[test]
    fn disabled_or_private_transitions_never_resume() {
        for reason in 0..5 {
            let mut t = Tools::default();
            let mode = Mode::Panel(Panel::Focus);
            t.update_panel_motion(Mode::Panel(Panel::Files), 1., true);
            assert!(t.update_panel_motion(mode, 2., true));
            t.hub.style.lite = reason == 0;
            t.hub.privacy = reason == 1;
            t.hub.sharing = reason == 2;
            let next = if reason == 3 { Mode::Hidden } else { mode };
            assert!(!t.update_panel_motion(next, 2.01, reason != 4));
            let state = &t.hub.style.panel_motion;
            assert!(state.current.is_none() && state.previous.is_none());
            t.hub.style.lite = false;
            t.hub.privacy = false;
            t.hub.sharing = false;
            assert!(!t.update_panel_motion(mode, 2.02, true));
        }
    }

    #[test]
    fn a_moving_card_cannot_paint_into_the_next_target() {
        // Paint an oversized swatch through the same translation and opacity
        // scope as the moving cards. It must stay within the final click area.
        unsafe {
            let surface = cairo_image_surface_create(0, 80, 40);
            let cr = cairo_create(surface);
            let c = Canvas(cr, false);
            {
                let _card = Pass::start(&c, (10., 10., 40., 20.), 12., 4., 0.6);
                c.color(WHITE, 1.);
                cairo_rectangle(cr, -40., -40., 160., 120.);
                c.fill();
            }
            c.color(WHITE, 1.);
            cairo_rectangle(cr, 0., 0., 2., 2.);
            c.fill();
            cairo_surface_flush(surface);
            let pixels = cairo_image_surface_get_data(surface);
            let alpha = |x: usize, y: usize| *pixels.add(y * 80 + x) >> 24;
            assert_eq!(cairo_status(cr), 0);
            assert_eq!(alpha(1, 1), 255);
            assert_eq!(alpha(9, 15), 0);
            assert!((152..=154).contains(&alpha(24, 15)));
            assert_eq!(alpha(50, 15), 0);
            assert_eq!(alpha(24, 30), 0);
            cairo_destroy(cr);
            cairo_surface_destroy(surface);
        }
    }

    #[test]
    fn entering_panel_is_independent_of_the_previous_panels_text() {
        // Measure only the total painted area in the content region. No
        // reference images, display server or real file data are required.
        let coverage = |tools: &Tools, panel: Panel, time| unsafe {
            let surface = cairo_image_surface_create(0, 512, 226);
            let cr = cairo_create(surface);
            view(tools, panel, time).panel(&Canvas(cr, false), panel);
            cairo_surface_flush(surface);
            let pixels = cairo_image_surface_get_data(surface);
            let body = std::slice::from_raw_parts(pixels.add(512 * 42), 512 * 184);
            let amount: u64 = body.iter().map(|p| u64::from(p >> 24)).sum();
            assert_eq!(cairo_status(cr), 0);
            cairo_destroy(cr);
            cairo_surface_destroy(surface);
            amount
        };
        let mut t = Tools::default();
        t.update_panel_motion(Mode::Panel(Panel::Files), 1., true);
        let files = coverage(&t, Panel::Files, 1.);
        t.update_panel_motion(Mode::Panel(Panel::Focus), 2., true);
        let entering = coverage(&t, Panel::Focus, 2.05);
        t.shelf.feedback = "Sample".into();
        assert_ne!(coverage(&t, Panel::Files, 2.05), files);
        assert_eq!(coverage(&t, Panel::Focus, 2.05), entering);
        let finished = coverage(&t, Panel::Focus, 2.5);
        assert!(entering > 0 && entering < finished);
        t.hub.privacy = true;
        assert_eq!(coverage(&t, Panel::Focus, 2.05), finished);
    }

    #[test]
    fn reordering_moves_only_changed_cells_and_does_not_change_their_targets() {
        let mut t = Tools::default();
        dashboard::demo(&mut t);
        t.hub.style.duet = false;
        t.hub.dashboard.set_layout("grid", "auto");
        t.hub.dashboard.configure(false, |_, rank| rank);
        let p = Panel::Dashboard;
        let mode = Mode::Panel(p);
        assert!(!t.update_panel_motion(mode, 1., true));
        t.hub.focus.seconds -= 1;
        assert!(!t.update_panel_motion(mode, 2., true));
        t.hub
            .dashboard
            .configure(false, |_, rank| if rank <= 2. { 3. - rank } else { rank });
        assert!(t.update_panel_motion(mode, 3., true));
        let b = t.dashboard();
        let v = view(&t, p, 3.04);
        let transition = v.panel_transition(p).unwrap();
        for (i, &card) in b.visible().iter().enumerate() {
            let bounds @ (x, y, w, h) = b.rect(i);
            let offset = transition.card_offset(i, card, bounds);
            assert_eq!(offset.is_some(), i < 2);
            assert_eq!(b.hit(x + w / 2., y + h / 2.), Some(Action::Select(card)));
        }
        assert!(
            transition
                .card_offset(0, Panel::Weather, b.rect(0))
                .is_none()
        );
        t.hub.dashboard.page = 1;
        assert!(t.update_panel_motion(mode, 3.05, true));
        let v = view(&t, p, 3.1);
        let weight = v.page_weight(1, 1);
        assert!(weight > 0. && weight < 1.);
        assert_eq!(weight + v.page_weight(0, 1), 1.);
        assert!(!t.update_panel_motion(mode, 4., true));
    }
}
