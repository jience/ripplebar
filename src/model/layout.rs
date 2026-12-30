//! One set of logical coordinates for Cairo, GTK input regions and pointer routing.
//! Expanded tools keep their 512-wide coordinate space, even when they move into a card.
use super::{CX, Hit, Mode, Shape, Track};
use crate::{
    hub::{Hub, Theme},
    tools::{Action, PANEL_HEADER_Y, PANEL_PIN_X, Panel},
};

pub const MIN_SCALE: f64 = 0.85;
pub const MAX_SCALE: f64 = 1.6;
pub const CANVAS_WIDTH: f64 = 520.;
pub const CANVAS_HEIGHT: f64 = 240.;
pub const SURFACE_WIDTH: i32 = (CANVAS_WIDTH * MAX_SCALE) as i32;
pub const HEIGHT: i32 = (CANVAS_HEIGHT * MAX_SCALE) as i32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surface {
    pub width: i32,
    pub height: i32,
}

impl Surface {
    pub const MAX: Self = Self {
        width: SURFACE_WIDTH,
        height: HEIGHT,
    };

    // GTK allocations and GNOME monitor geometry are both in logical pixels.
    // Fit the current outline, not the transparent padding around it.
    pub fn project(self, shape: Shape) -> Projection {
        let width = if matches!(shape.layout, Layout::Pair(_)) {
            shape.w
        } else {
            2. * shape.half_width(0.)
        };
        Projection {
            center: self.width as f64 / 2.,
            scale: shape
                .scale
                .min(self.width as f64 / width.max(1.))
                .min(self.height as f64 / shape.h.max(1.)),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Projection {
    pub center: f64,
    pub scale: f64,
}
impl Projection {
    pub fn x(self, x: f64) -> f64 {
        self.center + (x - CX) * self.scale
    }
    pub fn coords(self, x: f64, y: f64) -> (f64, f64) {
        (CX + (x - self.center) / self.scale, y / self.scale)
    }
}

impl super::Preferences {
    pub fn scale_for(self, mode: Mode) -> f64 {
        match mode {
            Mode::Expanded | Mode::Panel(_) => self.scale,
            Mode::Notice | Mode::Indicator | Mode::Toast(_) | Mode::AiAlert(_) => self.notice_scale,
            Mode::Hidden
            | Mode::Compact
            | Mode::ChatBadge
            | Mode::Summary
            | Mode::Live(_)
            | Mode::AiSummary => self.compact_scale,
        }
    }

    // Reserve the largest configured state once, not on every hover or animation tick.
    pub fn surface(self) -> Surface {
        let scale = self.scale.max(self.notice_scale).max(self.compact_scale);
        Surface {
            width: (2 * (CANVAS_WIDTH * scale / 2.).ceil() as i32).min(self.available.width),
            height: ((CANVAS_HEIGHT * scale).ceil() as i32).min(self.available.height),
        }
    }
}

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Layout {
    #[default]
    Standard,
    Panorama,
    Liquid,
    Spectrum,
    Vinyl,
    Pair(Pair),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Focus,
    Music,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pair {
    Mini,
    Player,
    Spectrum,
    Tools(Panel, Side),
    Notice(Side),
    Triple,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Player,
    Panel,
    Focus,
    Music,
    Notice,
}
#[derive(Clone, Copy, Debug)]
pub struct Card {
    pub part: Part,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub r: f64,
}
impl Card {
    fn new(part: Part, x: f64, y: f64, w: f64, h: f64, radius: f64) -> Self {
        Self {
            part,
            x,
            y,
            w,
            h,
            r: radius.min(w.min(h) / 2.),
        }
    }
    pub fn span(&self, y: f64) -> Option<(f64, f64)> {
        let y = y - self.y;
        if !(0. ..self.h).contains(&y) {
            return None;
        }
        let d = (self.r - y.min(self.h - y)).max(0.);
        let inset = self.r - (self.r * self.r - d * d).max(0.).sqrt();
        Some((self.x + inset, self.x + self.w - inset))
    }
    pub fn contains(&self, x: f64, y: f64) -> bool {
        self.span(y).is_some_and(|(l, r)| (l..r).contains(&x))
    }
    // The old full-width tool layout is drawn at a translation only.
    pub fn panel_coords(&self, x: f64, y: f64) -> (f64, f64) {
        (x - self.x + CX - self.w / 2., y - self.y)
    }
}
impl Pair {
    // Keep the dividing line relative to the changing outline during a merge.
    pub fn seam(self) -> (f64, f64) {
        let [Some(a), Some(b), _] = self.cards(0.) else {
            unreachable!()
        };
        let gap = b.x - (a.x + a.w);
        let w = self.size().0;
        ((b.x - gap / 2. - CX) / w, gap / w)
    }
    pub fn cards(self, radius: f64) -> [Option<Card>; 3] {
        use Part::*;
        let card = |part, x, y, w, h| Some(Card::new(part, x, y, w, h, radius));
        let side = |s| if s == Side::Focus { Focus } else { Music };
        match self {
            Self::Mini | Self::Triple => [
                card(Music, 109., 8., 185., 44.),
                card(Focus, 301., 8., 102., 44.),
                (self == Self::Triple).then(|| Card::new(Notice, 92., 61., 328., 109., radius)),
            ],
            Self::Player => [
                card(Player, 25.5, 12., 296., 172.),
                card(Focus, 332.5, 12., 154., 172.),
                None,
            ],
            Self::Spectrum => [
                card(Player, 0., 6., 392., 232.),
                card(Focus, 404., 6., 108., 232.),
                None,
            ],
            Self::Tools(p, s) => {
                let h = Shape::for_mode(Mode::Panel(p)).h;
                [
                    card(Panel, 0., 8., 392., h),
                    card(side(s), 404., 8., 108., h),
                    None,
                ]
            }
            Self::Notice(s) => [
                card(Notice, 32., 9., 309., 118.),
                card(side(s), 350., 9., 130., 81.),
                None,
            ],
        }
    }
    pub fn size(self) -> (f64, f64) {
        self.cards(0.)
            .into_iter()
            .flatten()
            .fold((0_f64, 0_f64), |(w, h), c| {
                (w.max(2. * (c.x + c.w - CX)), h.max(c.y + c.h))
            })
    }
}

impl Hub {
    pub fn layout(&self, mode: Mode, music: bool) -> Layout {
        let duet = self.style.theme == Theme::Adaptive && self.style.duet && !self.sharing;
        if mode == Mode::Expanded && self.style.spectrum_enabled && !self.sharing {
            return if duet && self.focus.started && music {
                Layout::Pair(Pair::Spectrum)
            } else {
                Layout::Spectrum
            };
        }
        match self.style.theme {
            Theme::Vinyl => return Layout::Vinyl,
            Theme::Liquid if mode == Mode::Expanded => return Layout::Liquid,
            Theme::Adaptive => (),
            _ => return Layout::Standard,
        }
        let solo = if mode == Mode::Expanded {
            Layout::Panorama
        } else {
            Layout::Standard
        };
        if !duet {
            return solo;
        }
        // The dashboard controls its own timer visibility, even when hidden by the user.
        let focus = self.focus.started && mode != Mode::Panel(Panel::Dashboard);
        match mode {
            Mode::Compact if focus && music => Layout::Pair(Pair::Mini),
            Mode::Expanded if focus && music => Layout::Pair(Pair::Player),
            Mode::Panel(p) if focus && p != Panel::Focus => {
                Layout::Pair(Pair::Tools(p, Side::Focus))
            }
            Mode::Panel(p) if music && p != Panel::Music => {
                Layout::Pair(Pair::Tools(p, Side::Music))
            }
            Mode::Notice if music && focus => Layout::Pair(Pair::Triple),
            Mode::Notice if focus => Layout::Pair(Pair::Notice(Side::Focus)),
            Mode::Notice if music => Layout::Pair(Pair::Notice(Side::Music)),
            _ => solo,
        }
    }
}

impl Layout {
    pub fn has_spectrum(self) -> bool {
        matches!(self, Self::Spectrum | Self::Pair(Pair::Spectrum))
    }

    // Player content and controls share the same bounds, including the offset
    // of the left card. The outer split animation is handled by Shape::logical.
    pub fn player_bounds(self) -> (f64, f64, f64, f64) {
        if let Self::Pair(pair) = self {
            if let Some(card) = pair.cards(0.)[0].filter(|c| c.part == Part::Player) {
                return (card.x, card.y, card.w, card.h);
            }
        }
        let s = Shape::presented(Mode::Expanded, self);
        (CX - s.w / 2., 0., s.w, s.h)
    }
}

impl Shape {
    pub fn presented(mode: Mode, layout: Layout) -> Self {
        let mut s = Self::for_mode(mode);
        s.layout = layout;
        if let Layout::Pair(pair) = layout {
            s.split = 1.;
            s.seam = pair.seam();
        }
        (s.w, s.h) = match (layout, mode) {
            (Layout::Pair(pair), _) => pair.size(),
            (Layout::Panorama, Mode::Expanded) => (438., 212.),
            (Layout::Liquid, Mode::Expanded) => (394., 191.),
            (Layout::Spectrum, Mode::Expanded) => (408., 232.),
            (Layout::Vinyl, Mode::Expanded) => (440., 216.),
            (Layout::Vinyl, Mode::Compact) => (259., 56.),
            (Layout::Vinyl, Mode::Notice) => (360., 124.),
            _ => (s.w, s.h),
        };
        s
    }
    pub fn transform(self) -> (f64, f64) {
        match self.layout {
            Layout::Pair(pair) => {
                let (w, h) = pair.size();
                (self.w / w, self.h / h)
            }
            _ => (1., 1.),
        }
    }
    pub fn logical(self, x: f64, y: f64) -> (f64, f64) {
        let (sx, sy) = self.transform();
        let mut lx = CX + (x - CX) / sx.max(0.001);
        let ly = y / sy.max(0.001);
        if let Layout::Pair(pair) = self.layout {
            if self.split < 1. && !(matches!(pair, Pair::Triple) && ly >= 61.) {
                let divider = CX + self.seam.0 * pair.size().0;
                lx -= self.card_shift(usize::from(lx >= divider));
            }
        }
        (lx, ly)
    }
    pub fn card_shift(self, index: usize) -> f64 {
        let Layout::Pair(pair) = self.layout else {
            return 0.;
        };
        if self.split >= 1. || index > 1 {
            return 0.;
        }
        let amount = self.seam.1 * pair.size().0 * 0.5 * (1. - self.split);
        if index == 0 { amount } else { -amount }
    }
    pub fn closing_gap(self) -> Option<(f64, f64)> {
        let width = self.seam.1 * self.w * self.split;
        if width < 0.75 || matches!(self.layout, Layout::Pair(_)) {
            return None;
        }
        let mid = CX + self.seam.0 * self.w;
        Some((mid - width / 2., mid + width / 2.))
    }
    pub fn card_at(self, x: f64, y: f64) -> Option<Card> {
        let Layout::Pair(pair) = self.layout else {
            return None;
        };
        let (x, y) = self.logical(x, y);
        pair.cards(self.radius)
            .into_iter()
            .flatten()
            .find(|c| c.contains(x, y))
    }
    pub fn panel_coords(self, x: f64, y: f64) -> Option<(f64, f64)> {
        if matches!(self.layout, Layout::Pair(_)) {
            let card = self.card_at(x, y).filter(|c| c.part == Part::Panel)?;
            let (x, y) = self.logical(x, y);
            Some(card.panel_coords(x, y))
        } else {
            Some((x, y))
        }
    }
    pub fn panel_header_contains(self, x: f64, y: f64) -> bool {
        self.contains(x, y)
            && self
                .panel_coords(x, y)
                .is_some_and(|(_, ty)| (0. ..PANEL_HEADER_Y.end).contains(&ty))
    }
    pub fn spans(self, y: f64) -> [Option<(f64, f64)>; 3] {
        if let Layout::Pair(pair) = self.layout {
            let (sx, sy) = self.transform();
            let cards = pair.cards(self.radius);
            std::array::from_fn(|i| {
                let shift = self.card_shift(i);
                cards[i]
                    .and_then(|c| c.span(y / sy.max(0.001)))
                    .map(|(l, r)| (CX + (l + shift - CX) * sx, CX + (r + shift - CX) * sx))
            })
        } else {
            let d = self.half_width(y);
            if let Some((l, r)) = self.closing_gap() {
                return [
                    Some((CX - d, l.min(CX + d))),
                    Some((r.max(CX - d), CX + d)),
                    None,
                ];
            }
            [Some((CX - d, CX + d)), None, None]
        }
    }
}

#[derive(Clone, Copy)]
pub struct VolumeBar {
    pub x: f64,
    pub y: f64,
    pub width: f64,
}
impl VolumeBar {
    pub const PANEL: Self = Self {
        x: 268.,
        y: 55.,
        width: 111.,
    };
    pub fn player(layout: Layout) -> Option<Self> {
        let narrow = layout == Layout::Pair(Pair::Player);
        if !narrow && layout != Layout::Panorama {
            return None;
        }
        let (x, _, w, _) = layout.player_bounds();
        let ctl = PlayerControls::new(layout)?;
        Some(Self {
            x: x + w - if narrow { 90. } else { 130. },
            y: ctl.y,
            width: if narrow { 66. } else { 96. },
        })
    }
    fn fraction(self, x: f64) -> f64 {
        ((x - self.x) / self.width).clamp(0., 1.)
    }
    fn hit(self, x: f64, y: f64) -> Option<Hit> {
        ((y - self.y).abs() <= 11. && (self.x - 5. ..=self.x + self.width + 5.).contains(&x))
            .then(|| Hit::Volume(self.fraction(x)))
    }
}

// Positions in logical panel coordinates. The same geometry also drives drag tracking.
#[derive(Clone, Copy)]
pub struct PlayerControls {
    pub center: f64,
    pub gap: f64,
    pub y: f64,
    pub seek_x: f64,
    pub seek_y: f64,
    pub seek_w: f64,
}
impl PlayerControls {
    pub fn new(layout: Layout) -> Option<Self> {
        Some(match layout {
            Layout::Liquid | Layout::Spectrum | Layout::Pair(Pair::Spectrum) => {
                let (x, top, w, _) = layout.player_bounds();
                let center = x + w / 2.;
                let spectrum = layout.has_spectrum();
                Self {
                    center,
                    gap: 68.,
                    y: top + if spectrum { 201. } else { 155. },
                    seek_x: center - 128.,
                    seek_y: top + if spectrum { 158. } else { 108. },
                    seek_w: 256.,
                }
            }
            Layout::Panorama | Layout::Pair(Pair::Player) => {
                let (x, y, w, h) = layout.player_bounds();
                let narrow = w < 350.;
                let inset = if narrow { 58. } else { 72. };
                Self {
                    center: x + if narrow { 77. } else { 91. },
                    gap: if narrow { 44. } else { 52. },
                    y: y + h - if narrow { 62. } else { 68. },
                    seek_x: x + inset,
                    seek_y: y + h - if narrow { 22. } else { 25.5 },
                    seek_w: w - 2. * inset,
                }
            }
            Layout::Vinyl => Self {
                center: CX - 220. + 321.,
                gap: 70.,
                y: 172.,
                seek_x: CX - 220. + 279.,
                seek_y: 122.,
                seek_w: 89.,
            },
            _ => return None,
        })
    }
    pub fn fraction(self, x: f64) -> f64 {
        ((x - self.seek_x) / self.seek_w).clamp(0., 1.)
    }
    pub fn hit(self, t: &Track, x: f64, y: f64) -> Option<Hit> {
        if (y - self.seek_y).abs() <= 12.
            && x >= self.seek_x - 5.
            && x <= self.seek_x + self.seek_w + 5.
            && t.seekable()
        {
            return Some(Hit::Seek(self.fraction(x)));
        }
        if (y - self.y).abs() <= 20. {
            for (pos, active, hit) in [
                (self.center - self.gap, t.can_prev, Hit::Previous),
                (self.center, t.can_pause, Hit::Toggle),
                (self.center + self.gap, t.can_next, Hit::Next),
            ] {
                if active && (x - pos).abs() <= 22. {
                    return Some(hit);
                }
            }
        }
        None
    }
}
impl Shape {
    pub fn volume_fraction(self, mode: Mode, x: f64) -> Option<f64> {
        let (x, _) = self.logical(x, 0.);
        match mode {
            Mode::Panel(Panel::Music) => {
                let x = if let Layout::Pair(pair) = self.layout {
                    let panel = pair.cards(self.radius)[0].filter(|c| c.part == Part::Panel)?;
                    panel.panel_coords(x, 0.).0
                } else {
                    x
                };
                Some(VolumeBar::PANEL.fraction(x))
            }
            Mode::Expanded => VolumeBar::player(self.layout).map(|bar| bar.fraction(x)),
            _ => None,
        }
    }
    pub fn source_switch(self) -> Option<(f64, f64, f64)> {
        if !matches!(self.layout, Layout::Panorama | Layout::Pair(Pair::Player)) {
            return None;
        }
        let (x, y, w, _) = self.layout.player_bounds();
        Some(if w < 350. {
            (x + 20., y + 22., 147.)
        } else {
            (x + 28., y + 25., 218.)
        })
    }
    pub fn transport_options(self) -> Option<(f64, f64, f64)> {
        match self.layout {
            Layout::Panorama => {
                let (x, _, _, _) = self.layout.player_bounds();
                Some((x + 204., x + 246., PlayerControls::new(self.layout)?.y))
            }
            Layout::Standard => Some((CX - 142., CX + 142., super::BUTTON_Y)),
            Layout::Liquid | Layout::Spectrum | Layout::Pair(Pair::Spectrum) => {
                let p = PlayerControls::new(self.layout)?;
                Some((p.center - 151., p.center + 151., p.y))
            }
            _ => None,
        }
    }
    pub fn snooze_buttons(self) -> [(u8, f64, f64, f64); 3] {
        let (x, y, w) = match self.layout {
            Layout::Pair(p) => {
                let Some(n) = p
                    .cards(self.radius)
                    .into_iter()
                    .flatten()
                    .find(|c| c.part == Part::Notice)
                else {
                    return [(0, 0., 0., 0.); 3];
                };
                (n.x, n.y + n.h - 24., n.w)
            }
            Layout::Vinyl => (CX - 180., 98., 360.),
            _ => (CX - 164., 79., 328.),
        };
        let pitch = (w - 32.) / 3.;
        std::array::from_fn(|i| {
            (
                crate::reminders::MINUTES[i],
                x + 16. + pitch * (i as f64 + 0.5),
                y,
                pitch - 6.,
            )
        })
    }
    fn notice_hit(self, n: &super::Notice, x: f64, y: f64) -> Option<Hit> {
        for (minutes, mx, my, width) in self.snooze_buttons() {
            if (x - mx).abs() <= width / 2. && (y - my).abs() <= 13. {
                return Some(Hit::Tool(Action::Later(n.serial, minutes)));
            }
        }
        if y >= self.snooze_buttons()[0].2 - 14. {
            return None;
        }
        Some(Hit::Open(n.serial))
    }
    pub fn pin_center(self) -> (f64, f64) {
        match self.layout {
            Layout::Panorama => (CX + 127., 26.),
            Layout::Pair(Pair::Player) => {
                let (x, y, w, _) = self.layout.player_bounds();
                (x + w - 78., y + 24.)
            }
            Layout::Vinyl => (CX + 108., 25.),
            Layout::Liquid | Layout::Spectrum | Layout::Pair(Pair::Spectrum) => {
                let (x, y, w, _) = self.layout.player_bounds();
                (x + w / 2. + 161., y + 32.)
            }
            _ => (CX + 155., 25.),
        }
    }
    pub fn fraction(self, x: f64) -> f64 {
        let (x, _) = self.logical(x, 0.);
        PlayerControls::new(self.layout).map_or_else(|| super::fraction(x), |p| p.fraction(x))
    }
    pub fn player_hit(self, t: &Track, x: f64, y: f64) -> Option<Hit> {
        let (x, y) = self.logical(x, y);
        let (px, py) = self.pin_center();
        if (x - px).hypot(y - py) <= 16. {
            return Some(Hit::Tool(Action::Hold));
        }
        if let Some((shuffle, repeat, _)) = self
            .transport_options()
            .filter(|(_, _, cy)| (y - *cy).abs() <= 18.)
        {
            if (x - shuffle).abs() < 19. && t.shuffle.is_some() {
                return Some(Hit::Tool(Action::Shuffle));
            }
            if (x - repeat).abs() < 19. && !t.repeat.is_empty() {
                return Some(Hit::Tool(Action::Repeat));
            }
        }
        if t.volume.is_some() {
            if let Some(hit) = VolumeBar::player(self.layout).and_then(|bar| bar.hit(x, y)) {
                return Some(hit);
            }
        }
        if let Some(p) = PlayerControls::new(self.layout) {
            if self.layout == Layout::Liquid || self.layout.has_spectrum() {
                if y < self.layout.player_bounds().1 + 64. {
                    return Some(Hit::Tool(Action::Select(Panel::Music)));
                }
                return p.hit(t, x, y);
            }
            if y < 86. && x > CX + 108.
                || self.layout == Layout::Pair(Pair::Player) && x > 262. && y < 95.
            {
                return Some(Hit::Tool(Action::Select(Panel::Music)));
            }
            return p.hit(t, x, y);
        }
        if y < 73. && x > CX + 109. {
            return Some(Hit::Tool(Action::Select(Panel::Music)));
        }
        super::hit(Mode::Expanded, Some(t), 0, x, y)
    }
}

impl super::Ui {
    // Only use this fallback on a press: empty space shouldn't highlight the pin.
    pub fn edge_panel_at(&self, mode: Mode, x: f64, y: f64) -> bool {
        self.clock.from_edge
            && matches!(mode, Mode::Panel(_))
            && self.motion.shape.contains(x, y)
            && self.motion.shape.panel_coords(x, y).is_some()
    }

    pub fn right_click_closes_panel(&self, mode: Mode, x: f64, y: f64) -> bool {
        // A temporary clock-hover panel is visible without being stored in self.panel.
        self.panel.is_some()
            || self.edge_panel_at(mode, x, y)
            || matches!(mode, Mode::Panel(_)) && self.motion.shape.panel_header_contains(x, y)
    }

    pub fn surface_hit(
        &self,
        tools: &crate::tools::Tools,
        mode: Mode,
        now: f64,
        x: f64,
        y: f64,
    ) -> Option<Hit> {
        if self.notice.is_some() != (mode == Mode::Notice) {
            return None;
        }
        if !self.allowed || !self.motion.shape.contains(x, y) {
            return None;
        }
        if mode == Mode::Expanded && self.motion.shape.detail < 0.85 {
            return None;
        }
        let shape = self.motion.shape;
        if let Some(c) = shape.card_at(x, y) {
            let (lx, ly) = shape.logical(x, y);
            match c.part {
                Part::Focus => return Some(Hit::Companion(Side::Focus)),
                Part::Music => {
                    let t = self.track(now)?;
                    if c.h > 100. && (ly - (c.y + c.h - 28.)).abs() < 18. {
                        let delta = lx - c.x - c.w / 2.;
                        return match delta {
                            d if d < -16. && t.can_prev => Some(Hit::Previous),
                            d if d > 16. && t.can_next => Some(Hit::Next),
                            d if d.abs() <= 16. && t.can_pause => Some(Hit::Toggle),
                            _ => None,
                        };
                    }
                    return Some(Hit::Companion(Side::Music));
                }
                Part::Notice => return shape.notice_hit(self.notice.as_ref()?, lx, ly),
                _ => {}
            }
        }
        if mode == Mode::Notice {
            return shape.notice_hit(self.notice.as_ref()?, x, y);
        }
        if let Mode::Panel(panel) = mode {
            let (tx, ty) = shape.panel_coords(x, y)?;
            if panel == Panel::Music && tools.hub.more_cursor.is_none() {
                let track = self.track(now);
                if track.is_some_and(|t| t.volume.is_some()) {
                    if let Some(hit) = VolumeBar::PANEL.hit(tx, ty) {
                        return Some(hit);
                    }
                }
                if (43. ..68.).contains(&ty)
                    && (82. ..235.).contains(&tx)
                    && tools.hub.manual_source
                {
                    return Some(Hit::Tool(Action::Source(0)));
                }
                if let Some(Action::Button(n)) = tools.hit(panel, tx, ty) {
                    if !track.is_some_and(|t| t.supports(n)) {
                        return None;
                    }
                }
            }
            if self.panel.is_none()
                && !matches!(panel, Panel::Detail(_))
                && (tx - PANEL_PIN_X).abs() <= 14.
                && PANEL_HEADER_Y.contains(&ty)
            {
                return Some(Hit::Tool(Action::Hold));
            }
            if panel == Panel::Focus
                && tools.hub.more_cursor.is_none()
                && shape.layout == Layout::Vinyl
                && (tx - 348.).hypot(ty - 105.) <= 48.
            {
                return Some(Hit::Tool(Action::Button(1)));
            }
            return tools.hit(panel, tx, ty).map(Hit::Tool);
        }
        if mode == Mode::Summary {
            return Some(Hit::Tool(Action::Select(Panel::Monitor)));
        }
        if mode == Mode::AiSummary {
            return Some(Hit::Tool(Action::Select(Panel::Usage)));
        }
        if let Mode::AiAlert(i) = mode {
            return Some(Hit::Tool(Action::Select(Panel::Detail(i))));
        }
        if let Mode::Live(p) | Mode::Toast(p) = mode {
            return Some(Hit::Tool(Action::Select(p)));
        }
        if mode == Mode::Expanded {
            if tools.hub.source_count > 1 {
                if let Some((left, cy, width)) = shape.source_switch() {
                    let (lx, ly) = shape.logical(x, y);
                    if (left - 6. ..left + width).contains(&lx) && (ly - cy).abs() <= 12. {
                        return Some(Hit::Tool(Action::Source(1)));
                    }
                }
            }
            return shape.player_hit(self.track(now)?, x, y);
        }
        super::hit(
            mode,
            self.track(now),
            self.badge()
                .map(crate::chat::Client::serial)
                .unwrap_or_default(),
            x,
            y,
        )
    }
}
