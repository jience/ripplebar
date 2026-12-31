//! Shape each line once. Pango maps the UTF-8 cue boundaries onto actual glyphs.
use super::*;

fn position(track: &Track, time: f64, drag: Option<f64>) -> f64 {
    if let Some(fraction) = drag.filter(|f| f.is_finite() && track.length > 0.) {
        return fraction.clamp(0., 1.) * track.length;
    }
    track.elapsed(time)
}

fn cursor(layout: Ptr, byte: usize) -> f64 {
    let mut rect = Rect {
        x: 0,
        y: 0,
        width: 0,
        height: 0,
    };
    unsafe {
        pango_layout_get_cursor_pos(layout, byte as i32, &mut rect, std::ptr::null_mut());
    }
    f64::from(rect.x) / 1024.
}

impl View<'_> {
    /// Returns false when the player should show its usual artist subtitle.
    pub(super) fn lyric_line(
        &self,
        c: &Canvas,
        track: &Track,
        (x, y, width, height): (f64, f64, f64, f64),
        size: f64,
        (ink, accent): (Rgb, Rgb),
        alignment: i32,
    ) -> bool {
        let hub = &self.tools.hub;
        if width <= 0. || height <= 0. || (!hub.song.is_empty() && hub.song != track.title) {
            return false;
        }
        let Some(frame) = hub.lyric_frame(position(track, self.time, self.drag)) else {
            return false;
        };
        let motion = self.motion_enabled();
        let mut reveal = 1.;
        unsafe {
            cairo_save(c.0);
            cairo_new_path(c.0);
            cairo_rectangle(c.0, x, y, width, height);
            cairo_clip(c.0);
            if let Some(last) = frame
                .previous
                .filter(|_| motion && track.playing && self.drag.is_none() && frame.transition < 1.)
            {
                let u = frame.transition;
                reveal = u * u * (3. - 2. * u);
                c.color(ink, 1. - reveal);
                c.label(
                    last,
                    (x, y + height * (0.5 - reveal), width),
                    size,
                    false,
                    alignment,
                );
            }
            let layout = pango_cairo_create_layout(c.0);
            let font = pango_font_description_from_string(c"Sans".as_ptr());
            pango_font_description_set_absolute_size(font, size * 1024.);
            pango_layout_set_font_description(layout, font);
            pango_font_description_free(font);
            pango_layout_set_single_paragraph_mode(layout, 1);
            pango_layout_set_text(layout, frame.text.as_ptr().cast(), frame.text.len() as i32);
            let (mut w, mut h) = (0, 0);
            pango_layout_get_pixel_size(layout, &mut w, &mut h);
            let start = cursor(layout, frame.span.start);
            let end = cursor(layout, frame.span.end);
            let playhead = start + (end - start) * frame.progress;
            let room = width - f64::from(w);
            let left = if room >= 0. {
                x + room * f64::from(alignment.clamp(0, 2)) * 0.5
            } else {
                // Pan only when there is overflow. With reduced motion, jump
                // directly to the active word instead of sweeping the line.
                let focus = if motion { playhead } else { start };
                x + (width * 0.45 - focus).clamp(room, 0.)
            };
            let top = y + (height - f64::from(h)) * 0.5 + height * (1. - reveal);
            c.color(ink, reveal);
            cairo_move_to(c.0, left, top);
            pango_cairo_show_layout(c.0, layout);
            // A real word tag lights the complete word. Plain line timestamps
            // only justify a softer, continuous estimate of line progress.
            let edge = if frame.precise { end } else { playhead };
            if (frame.precise || motion) && start != edge {
                cairo_new_path(c.0);
                cairo_rectangle(c.0, left + start.min(edge), y, (edge - start).abs(), height);
                cairo_clip(c.0);
                c.color(accent, reveal * if frame.precise { 1. } else { 0.58 });
                cairo_move_to(c.0, left, top);
                pango_cairo_show_layout(c.0, layout);
            }
            g_object_unref(layout);
            cairo_restore(c.0);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(tools: &Tools, time: f64, drag: Option<f64>) -> Vec<u32> {
        let track = Track {
            length: 4.,
            rate: 1.,
            playing: true,
            ..Default::default()
        };
        let mode = Mode::Expanded;
        let view = View {
            mode,
            tools,
            shape: Shape::presented(mode, tools.hub.layout(mode, true)),
            animate: true,
            time,
            drag,
            volume_drag: None,
            pulse: None,
            opacity: 1.,
            track: Some(&track),
            cover: None,
            notice: None,
            chat_badge: None,
            indicator: None,
            icon: None,
            glow: 0.,
            hot: None,
        };
        unsafe extern "C" {
            fn cairo_surface_flush(surface: Ptr);
            fn cairo_image_surface_get_data(surface: Ptr) -> *const u32;
        }
        unsafe {
            let surface = cairo_image_surface_create(0, 128, 40);
            let cr = cairo_create(surface);
            view.lyric_line(
                &Canvas(cr, false),
                &track,
                (16., 10., 96., 20.),
                13.,
                (DIM, (0., 1., 0.)),
                1,
            );
            cairo_surface_flush(surface);
            let pixels =
                std::slice::from_raw_parts(cairo_image_surface_get_data(surface), 128 * 40)
                    .to_vec();
            cairo_destroy(cr);
            cairo_surface_destroy(surface);
            pixels
        }
    }

    #[test]
    fn cairo_clips_long_lines_tracks_exact_cues_and_respects_reduced_motion() {
        let mut tools = Tools::default();
        tools.hub.lyrics_on = true;
        tools.hub.lyrics = crate::lyrics::parse_lrc(
            "[00:00]<00:00>Box A <00:01>Box B\n[00:02]123456789012345678901234567890\n[00:04]",
        );
        let first = render(&tools, 0.5, None);
        let second = render(&tools, 1.5, None);
        assert!(first != second);
        assert!(second == render(&tools, 0.5, Some(0.375)));
        let long = render(&tools, 3., None);
        assert!(long.iter().any(|&p| p != 0));
        for (i, _) in long.iter().enumerate().filter(|(_, p)| **p != 0) {
            assert!((16..112).contains(&(i % 128)));
            assert!((10..30).contains(&(i / 128)));
        }
        assert!(long != render(&tools, 2.1, None));
        tools.hub.style.lite = true;
        assert!(render(&tools, 2.1, None) == render(&tools, 3., None));
        tools.hub.sharing = true;
        assert!(render(&tools, 0.5, None).iter().all(|&p| p == 0));
    }

    #[test]
    fn seeking_previews_lyrics_without_advancing_the_drag_position() {
        let mut t = Track {
            playing: true,
            rate: 1.,
            position: 10.,
            length: 40.,
            ..Default::default()
        };
        assert_eq!(position(&t, 1., None), 11.);
        assert_eq!(position(&t, 1., Some(0.5)), 20.);
        assert_eq!(position(&t, 3., Some(0.5)), 20.);
        t.playing = false;
        assert_eq!(position(&t, 3., None), 10.);
        assert_eq!(position(&t, 3., Some(0.25)), 10.);
        t.length = 0.;
        assert_eq!(position(&t, 3., Some(0.5)), 10.);
    }
}
