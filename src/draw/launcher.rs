use super::*;
use crate::{
    launcher::{AppEntry, TILE_HEIGHT, TILE_WIDTH},
    tools::Action,
};

/// Preserve alpha and the full bounds of each application icon, including
/// irregular silhouettes. The monogram covers missing or unsupported artwork.
fn icon(c: &Canvas, app: &AppEntry, x: f64, y: f64, size: f64) {
    if let Some(art) = app.icon.as_ref() {
        unsafe {
            let w = gdk_pixbuf_get_width(art.pixbuf) as f64;
            let h = gdk_pixbuf_get_height(art.pixbuf) as f64;
            let scale = size / w.max(h);
            cairo_save(c.0);
            cairo_translate(c.0, x - w * scale / 2., y - h * scale / 2.);
            cairo_scale(c.0, scale, scale);
            cairo_set_source_surface(c.0, art.surface(), 0., 0.);
            cairo_paint_with_alpha(c.0, 1.);
            cairo_restore(c.0);
        }
    } else {
        const TINTS: [Rgb; 5] = [
            (0.26, 0.48, 0.94),
            (0.51, 0.33, 0.87),
            (0.12, 0.60, 0.57),
            (0.82, 0.32, 0.39),
            (0.84, 0.44, 0.14),
        ];
        let tint = TINTS[app.id.bytes().map(usize::from).sum::<usize>() % TINTS.len()];
        c.gradient(
            (x, y - size / 2.),
            (x, y + size / 2.),
            &[
                (0., tint, 1.),
                (1., (tint.0 * 0.62, tint.1 * 0.62, tint.2 * 0.62), 1.),
            ],
        );
        c.fill_box(x - size / 2., y - size / 2., size, size, size * 0.26);
        c.color(WHITE, 1.);
        let initial = app.name.chars().next().unwrap_or('?');
        c.centered(&initial.to_string(), x, y, size * 0.88, size * 0.53, true);
    }
}

impl View<'_> {
    pub(super) fn launcher(&self, c: &Canvas) {
        let launcher = &self.tools.launcher;
        let hub = &self.tools.hub;
        let (text, dim, accent) = self.panel_ink((0.65, 0.61, 1.));
        if launcher.entries.is_empty() {
            c.color(text, 1.);
            c.centered(tr("在设置中选择常用应用"), CX, 100., 340., 15., true);
            c.color(
                accent,
                if self.hot == Some(Hit::Tool(Action::Settings)) {
                    0.32
                } else {
                    0.19
                },
            );
            c.pill(CX - 68., 132., 136., 32.);
            c.color(text, 1.);
            c.centered(tr("设置"), CX, 148., 132., 13., true);
            return;
        }

        let target = launcher.drag.and_then(|(_, x, y)| launcher.hit(x, y));
        for (i, app) in launcher.entries.iter().enumerate() {
            let (x, y) = launcher.center(i);
            let from = launcher.drag.is_some_and(|(index, _, _)| index == i);
            let hit = Hit::Tool(Action::Launch(i));
            let hot = target == Some(i)
                || launcher.drag.is_none()
                    && (self.hot == Some(hit) || hub.keyboard && hub.cursor == i);
            let tint = if hot { accent } else { text };
            c.color(tint, if hot { 0.18 } else { 0.052 });
            c.fill_box(
                x - TILE_WIDTH / 2.,
                y - TILE_HEIGHT / 2.,
                TILE_WIDTH,
                TILE_HEIGHT,
                15.,
            );
            if from {
                continue;
            }
            let size = if hot {
                36. * self.hover_scale(hit)
            } else {
                36.
            };
            icon(c, app, x, y - 9., size);
            c.color(text, if hot { 1. } else { 0.91 });
            c.centered(&app.name, x, y + 20., TILE_WIDTH - 12., 11.5, hot);
        }
        if launcher.entries.len() > 1 {
            c.color(dim, 0.9);
            c.centered(tr("拖动调整顺序"), CX, 205., 320., 10.5, false);
        }
        if let Some((index, x, y)) = launcher.drag {
            if let Some(app) = launcher.entries.get(index) {
                let x = x.clamp(98., 414.);
                let y = y.clamp(65., 190.);
                c.color((0.055, 0.055, 0.09), 0.92);
                c.fill_box(x - 27., y - 25., 54., 54., 15.);
                icon(c, app, x, y, 43.);
            }
        }
    }
}
