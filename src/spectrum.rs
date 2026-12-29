//! Opt-in PipeWire output monitor. PCM stays in the worker's short FFT window.
//! The UI only receives the latest normalized magnitudes. No audio is persisted.
use std::{
    f64::consts::TAU,
    io::{self, Read},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
};

const BANDS: usize = 32;
const N: usize = 2048;
const HOP: usize = N / 2;
const RECORDER: &str = "/usr/bin/pw-record";
type Levels = [f64; BANDS];

#[derive(Default)]
pub struct Spectrum {
    capture: Option<Arc<Mutex<Capture>>>,
    last: Option<Levels>,
    received: f64,
    retry_after: f64,
}

#[derive(Default)]
struct Capture {
    stopped: bool,
    finished: bool,
    child: Option<Child>,
    pending: Option<Levels>,
}

impl Spectrum {
    pub fn update(&mut self, active: bool, now: f64) -> Option<Levels> {
        if !active {
            self.stop();
            return None;
        }
        if self.capture.is_none() && now >= self.retry_after {
            let session = Arc::new(Mutex::new(Capture::default()));
            let worker = session.clone();
            self.received = now;
            if thread::Builder::new()
                .name("island-spectrum".into())
                .spawn(move || {
                    let _ = monitor(&worker);
                    worker.lock().unwrap().finished = true;
                })
                .is_ok()
            {
                self.capture = Some(session);
            } else {
                self.retry_after = now + 15.;
            }
        }
        let capture = self.capture.as_ref()?;
        let mut finished = false;
        if let Ok(mut state) = capture.try_lock() {
            finished = state.finished;
            if let Some(frame) = state.pending.take() {
                self.received = now;
                self.last = Some(frame);
            }
        }
        if finished || now - self.received >= 2. {
            self.stop();
            self.retry_after = now + 15.;
        } else if now - self.received > 0.35 {
            self.last = None;
        }
        self.last
    }

    pub fn stop(&mut self) {
        self.last = None;
        if let Some(session) = self.capture.take() {
            let mut state = session.lock().unwrap();
            state.stopped = true;
            if let Some(child) = &mut state.child {
                // Interrupt a blocking read. The worker, never GTK, waits for exit.
                let _ = child.kill();
            }
        }
    }
}

impl Drop for Spectrum {
    fn drop(&mut self) {
        self.stop();
    }
}

// Never hold the mutex during spawn, pipe I/O, or wait. Check both sides of
// spawn to handle a lock-screen transition while resolving the output.
fn pipe<T>(
    session: &Mutex<Capture>,
    cmd: &mut Command,
    read: impl FnOnce(&mut dyn Read) -> io::Result<T>,
) -> io::Result<T> {
    if session.lock().unwrap().stopped {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let mut child = cmd
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut output = child.stdout.take().unwrap();
    {
        let mut state = session.lock().unwrap();
        if state.stopped {
            drop(state);
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::ErrorKind::Interrupted.into());
        }
        state.child = Some(child);
    }
    let result = read(&mut output);
    drop(output);
    let mut child = session.lock().unwrap().child.take().unwrap();
    if result.is_err() {
        let _ = child.kill();
    }
    if !child.wait()?.success() {
        return Err(io::ErrorKind::BrokenPipe.into());
    }
    result
}

fn query(session: &Mutex<Capture>, cmd: &mut Command) -> io::Result<String> {
    pipe(session, cmd, |output| {
        let mut text = String::new();
        output.take(65536).read_to_string(&mut text)?;
        if text.len() == 65536 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(text)
    })
}

// wpctl prefixes global properties with '*'. A node ID can be reused after
// unplugging, so only pass a verified output's object.serial to pw-record.
fn sink_serial(text: &str) -> Option<u64> {
    let mut sink = false;
    let mut serial = None;
    for line in text.lines() {
        let Some((key, raw)) = line.trim().trim_start_matches('*').trim().split_once(" = ") else {
            continue;
        };
        let value = raw.trim_matches('"');
        match key {
            "media.class" if !sink && value == "Audio/Sink" => sink = true,
            "object.serial" if serial.is_none() => serial = Some(value.parse::<u64>().ok()?),
            "media.class" | "object.serial" => return None,
            _ => {}
        }
    }
    serial.filter(|&id| sink && id > 0)
}

fn record(serial: u64, raw: bool) -> Command {
    let mut cmd = Command::new(RECORDER);
    // PipeWire 1.0 writes raw PCM to '-' by default. Later pw-cat versions
    // with --raw require the explicit switch to avoid a container header.
    if raw {
        cmd.arg("--raw");
    }
    cmd.arg(format!("--target={serial}"))
        .args(["--rate=48000", "--channels=1", "--format=f32", "--latency=20ms",
            "--media-role=Monitor", "--properties",
            r#"{"stream.capture.sink":true,"node.dont-fallback":true,"node.dont-reconnect":true,"node.dont-move":true,"node.passive":true,"application.name":"RippleBar"}"#,
            "-"]);
    cmd
}

fn monitor(session: &Mutex<Capture>) -> io::Result<()> {
    let help = query(session, Command::new(RECORDER).arg("--help"))?;
    let sink = query(
        session,
        Command::new("/usr/bin/wpctl").args(["inspect", "@DEFAULT_AUDIO_SINK@"]),
    )?;
    let serial = sink_serial(&sink).ok_or(io::ErrorKind::NotFound)?;
    pipe(
        session,
        &mut record(serial, help.contains("--raw")),
        |stream| {
            let mut block = [0; HOP * 4];
            let mut samples = [0.; N];
            let mut levels = [0.; BANDS];
            loop {
                stream.read_exact(&mut block)?;
                samples.copy_within(HOP.., 0);
                for (value, bytes) in samples[HOP..].iter_mut().zip(block.chunks_exact(4)) {
                    let x = f32::from_ne_bytes(bytes.try_into().unwrap());
                    *value = if x.is_finite() {
                        x.clamp(-1., 1.) as f64
                    } else {
                        0.
                    };
                }
                analyze(&samples, &mut levels);
                let mut state = session.lock().unwrap();
                if state.stopped {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                state.pending = Some(levels);
            }
        },
    )
}

// Hann window, 50% overlap and a radix-2 FFT. The logarithmic bands use
// the strongest bin in each range to keep narrow peaks visible.
fn analyze(samples: &[f64; N], levels: &mut Levels) {
    let mut bins = [(0., 0.); N];
    let mean = samples.iter().sum::<f64>() / N as f64;
    for (i, &sample) in samples.iter().enumerate() {
        let j = i.reverse_bits() >> (usize::BITS - N.ilog2());
        bins[j].0 = (sample - mean) * (0.5 - 0.5 * (TAU * i as f64 / N as f64).cos());
    }
    for stage in 1..=N.ilog2() {
        let size = 1 << stage;
        let (sin, cos) = (-TAU / size as f64).sin_cos();
        for chunk in bins.chunks_exact_mut(size) {
            let (left, right) = chunk.split_at_mut(size / 2);
            let (mut re, mut im) = (1., 0.);
            for (a, b) in left.iter_mut().zip(right) {
                let x = re * b.0 - im * b.1;
                let y = im * b.0 + re * b.1;
                *b = (a.0 - x, a.1 - y);
                *a = (a.0 + x, a.1 + y);
                (re, im) = (re * cos - im * sin, re * sin + im * cos);
            }
        }
    }
    let mut start = 1;
    for (i, level) in levels.iter_mut().enumerate() {
        // Bin width is 23.4375 Hz. Give the lowest bands at least one bin.
        let end = (768_f64.powf((i + 1) as f64 / BANDS as f64).round() as usize).max(start + 1);
        let peak = bins[start..end]
            .iter()
            .map(|&(r, i)| r * r + i * i)
            .fold(0., f64::max);
        let db = 20. * (peak.sqrt() * (4. / N as f64)).max(1e-6).log10();
        let target = ((db + 68.) / 62.).clamp(0., 1.);
        *level += (target - *level) * if target > *level { 0.55 } else { 0.14 };
        start = end;
    }
}

/// Explicitly synthetic illustration. Never used as fallback for a failed capture.
pub fn demo(time: f64) -> Levels {
    std::array::from_fn(|i| {
        let u = i as f64 / BANDS as f64;
        (0.49
            + 0.19 * (u * 14. - time * 2.9).cos()
            + 0.16 * (u * 31. + time * 4.).sin()
            + 0.1 * (u * 86. + time * 6.).cos())
        .clamp(0., 1.)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_requires_a_unique_explicit_sink() {
        let sink = "id 54, type PipeWire:Interface:Node\n * media.class = \"Audio/Sink\"\n * object.serial = \"723\"";
        assert_eq!(sink_serial(sink), Some(723));
        for bad in [
            sink.replace("Sink", "Source"),
            sink.replace("723", "0"),
            sink.replace("723", "auto"),
            format!("{sink}\n  object.serial = \"712\""),
            "media.class = \"Audio/Sink\"".to_owned(),
        ] {
            assert_eq!(sink_serial(&bad), None);
        }
        let command = record(723, true);
        let args: Vec<_> = command.get_args().map(|s| s.to_str().unwrap()).collect();
        assert!(args.contains(&"--target=723") && args.contains(&"--raw"));
        assert!(
            args.iter()
                .any(|a| a.contains(r#""stream.capture.sink":true"#)
                    && a.contains(r#""node.dont-fallback":true"#))
        );
        assert_eq!(args.last(), Some(&"-"));
    }

    #[test]
    fn silence_and_dc_stay_quiet_and_tones_move_across_bands() {
        let mut levels = [0.; BANDS];
        analyze(&[0.1; N], &mut levels);
        assert!(levels.iter().all(|v| *v == 0.));
        let mut peaks = Vec::new();
        for frequency in [180., 1000., 9600.] {
            levels.fill(0.);
            let block = std::array::from_fn(|i| (TAU * frequency * i as f64 / 48000.).sin() * 0.15);
            analyze(&block, &mut levels);
            assert!(levels.iter().all(|v| (0. ..=1.).contains(v)));
            let peak = levels
                .iter()
                .enumerate()
                .max_by(|(_, x), (_, y)| x.total_cmp(y))
                .unwrap();
            assert!(*peak.1 > 0.3);
            peaks.push(peak.0);
        }
        assert!(peaks.windows(2).all(|v| v[0] < v[1]));
        let peak = levels[peaks[2]];
        analyze(&[0.; N], &mut levels);
        assert!(levels[peaks[2]] < peak);
    }

    #[test]
    fn inactive_and_failed_sessions_cannot_replay_old_levels() {
        let mut s = Spectrum::default();
        assert_eq!(s.update(false, 1.), None);
        assert!(s.capture.is_none());
        s.last = Some(demo(1.));
        s.capture = Some(Arc::new(Mutex::new(Capture {
            finished: true,
            ..Capture::default()
        })));
        assert_eq!(s.update(true, 2.), None);
        assert_eq!(s.update(true, 2.1), None);
        assert!(s.capture.is_none());
        assert!(s.retry_after > 2.);
    }
}
