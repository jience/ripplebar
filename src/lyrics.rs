//! Project a user-supplied LRC file onto the player's clock, including seeks.
use std::ops::Range;

#[derive(Clone)]
struct Cue {
    // Relative to the first line stamp, so repeated lines share the same timing.
    offset: i64,
    byte: usize,
}

pub struct Line {
    at: i64,
    text: String,
    cues: Vec<Cue>,
}

pub struct Frame<'a> {
    pub text: &'a str,
    pub previous: Option<&'a str>,
    pub transition: f64,
    // Exact cues select a UTF-8 byte range. Plain LRC has only line progress.
    pub precise: bool,
    pub span: Range<usize>,
    pub progress: f64,
}

fn timestamp(raw: &str) -> Option<i64> {
    let (minutes, rest) = raw.split_once(':')?;
    let (seconds, fraction) = rest.split_once('.').unwrap_or((rest, ""));
    if seconds.len() > 2
        || fraction.len() > 3
        || rest.ends_with('.')
        || ![minutes, seconds, fraction]
            .iter()
            .all(|s| s.bytes().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let m = i64::from(minutes.parse::<u32>().ok()?);
    let s = i64::from(seconds.parse::<u8>().ok()?);
    let ms = fraction
        .bytes()
        .zip([100, 10, 1])
        .map(|(digit, scale)| i64::from(digit - b'0') * scale)
        .sum::<i64>();
    (s < 60).then_some(m * 60_000 + s * 1000 + ms)
}

fn content(raw: &str, base: i64) -> (String, Vec<Cue>) {
    let mut text = String::new();
    let mut cues = Vec::new();
    for (i, part) in raw.split('<').enumerate() {
        let mut visible = part;
        if i > 0 {
            if let Some((at, rest)) = part
                .split_once('>')
                .and_then(|(tag, rest)| Some((timestamp(tag)?, rest)))
            {
                cues.push(Cue {
                    offset: at - base,
                    byte: text.len(),
                });
                visible = rest;
            } else {
                text.push('<');
            }
        }
        text.extend(visible.chars().filter(|c| !c.is_control()));
    }
    let leading = text.len() - text.trim_start().len();
    let text: String = text.trim().chars().take(180).collect();
    for cue in &mut cues {
        cue.byte = cue.byte.saturating_sub(leading).min(text.len());
    }
    // A malformed sequence still has usable text and line timestamps.
    if cues.first().is_some_and(|c| c.offset < 0) || !cues.is_sorted_by_key(|c| c.offset) {
        cues.clear();
    } else if cues.first().is_some_and(|c| c.byte > 0) {
        cues.insert(0, Cue { offset: 0, byte: 0 });
    }
    (text, cues)
}

pub fn parse_lrc(raw: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut offset = 0;
    for line in raw.trim_start_matches('\u{feff}').lines().take(3000) {
        let mut rest = line.trim();
        let mut stamps = Vec::new();
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|s| s.split_once(']')) {
            if let Some(at) = timestamp(tag) {
                if stamps.len() < 12 {
                    stamps.push(at);
                }
            } else if let Some(value) = tag.split_once(':').and_then(|(key, value)| {
                key.eq_ignore_ascii_case("offset")
                    .then(|| value.trim().parse::<i32>().ok())
                    .flatten()
            }) {
                offset = i64::from(value);
            } else if !stamps.is_empty() {
                break;
            }
            rest = after.trim_start();
        }
        if let Some(&base) = stamps.first() {
            let (text, cues) = content(rest, base);
            for at in stamps {
                lines.push(Line {
                    at,
                    text: text.clone(),
                    cues: cues.clone(),
                });
            }
        }
    }
    // Offset metadata can follow the lyrics. A positive offset advances them.
    for line in &mut lines {
        line.at -= offset;
    }
    lines.sort_by_key(|line| line.at);
    lines.dedup_by_key(|line| line.at);
    lines
}

pub fn frame(lines: &[Line], seconds: f64) -> Option<Frame<'_>> {
    if !seconds.is_finite() || seconds < 0. {
        return None;
    }
    let now = (seconds * 1000.).round() as i64;
    let index = lines
        .partition_point(|line| line.at <= now)
        .checked_sub(1)?;
    let line = &lines[index];
    if line.text.is_empty() {
        return None;
    }
    let elapsed = now.saturating_sub(line.at);
    let end = lines.get(index + 1).map(|next| next.at - line.at);
    let duration = end.map_or(200., |ms| (ms as f64 * 0.5).min(200.));
    let previous = index
        .checked_sub(1)
        .map(|i| lines[i].text.as_str())
        .filter(|s| !s.is_empty());
    let precise = !line.cues.is_empty();
    let boundary = line.cues.partition_point(|cue| cue.offset <= elapsed);
    let current = boundary.checked_sub(1).map(|i| &line.cues[i]);
    let next = line.cues.get(boundary);
    let start = current.map_or(0, |cue| cue.offset);
    let stop = next.map(|cue| cue.offset).or(end);
    let progress = stop
        .filter(|&at| at > start)
        .map_or(0., |at| (elapsed - start) as f64 / (at - start) as f64);
    Some(Frame {
        text: &line.text,
        previous,
        transition: (elapsed as f64 / duration).min(1.),
        precise,
        span: current.map_or(0, |cue| cue.byte)..next.map_or(line.text.len(), |cue| cue.byte),
        progress,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_lrc_estimates_only_between_two_line_stamps() {
        let lines = parse_lrc("\u{feff}[00:02.0]Box A\r\n[00:04.00]Box B\n[00:05]\n[00:07]End");
        for time in [-1., f64::NAN, f64::INFINITY, 1.999] {
            assert!(frame(&lines, time).is_none());
        }
        let first = frame(&lines, 3.).unwrap();
        assert!(!first.precise);
        assert_eq!(first.text, "Box A");
        assert_eq!(first.progress, 0.5);
        let second = frame(&lines, 4.1).unwrap();
        assert_eq!(second.previous, Some("Box A"));
        assert_eq!(second.transition, 0.5);
        assert_eq!(frame(&lines, 4.3).unwrap().transition, 1.);
        assert!(frame(&lines, 5.1).is_none());
        let end = frame(&lines, 9.).unwrap();
        assert!(end.previous.is_none());
        assert_eq!(end.progress, 0.);
    }

    #[test]
    fn word_cues_follow_utf8_boundaries_repeats_and_backward_seeks() {
        let lines = parse_lrc(
            "[00:01.100][00:08]<00:01.250>甲<00:01.500>乙⚙<00:01.875>箱<00:02>\n[offset:+100]",
        );
        for (time, expected) in [
            (1., ""),
            (1.15, "甲"),
            (1.4, "乙⚙"),
            (1.775, "箱"),
            (1.9, ""),
            (8.3, "乙⚙"),
            (8.675, "箱"),
            (1.2, "甲"),
        ] {
            let current = frame(&lines, time).unwrap();
            assert!(current.precise);
            assert_eq!(current.text, "甲乙⚙箱");
            assert_eq!(&current.text[current.span], expected);
        }
    }

    #[test]
    fn offsets_shift_the_whole_timeline_including_cues_before_zero() {
        let early = parse_lrc("[offset:500]\n[00:00]A<00:00.2>B<00:01>C");
        let at_zero = frame(&early, 0.).unwrap();
        assert_eq!(&at_zero.text[at_zero.span], "B");
        let late = parse_lrc("[OFFSET: -250]\n[00:00]Box 1\n[00:03]Box 2");
        assert!(frame(&late, 0.249).is_none());
        assert_eq!(frame(&late, 0.25).unwrap().text, "Box 1");
        assert_eq!(frame(&late, 3.25).unwrap().text, "Box 2");
    }

    #[test]
    fn malformed_cues_keep_text_and_fall_back_to_line_progress() {
        let lines = parse_lrc(
            "[ar:Sample]\n[00:60]X\n[00:NaN]X\n[00:03.1234]X\n[00:00]A<00:02>B<00:01>C\n[00:03]x < y",
        );
        assert_eq!(lines.len(), 2);
        let current = frame(&lines, 1.5).unwrap();
        assert!(!current.precise);
        assert_eq!(current.text, "ABC");
        assert_eq!(current.progress, 0.5);
        assert_eq!(frame(&lines, 3.).unwrap().text, "x < y");
    }

    #[test]
    fn truncating_long_lines_preserves_valid_byte_ranges() {
        let raw = format!("[00:01]<00:01>   {}<00:02>XYZ<00:03>", "箱".repeat(220));
        let lines = parse_lrc(&raw);
        let current = frame(&lines, 1.).unwrap();
        assert_eq!(&current.text[current.span], "箱".repeat(180));
        let after = frame(&lines, 2.).unwrap();
        assert_eq!(&after.text[after.span], "");
    }
}
