//! Exact damped motion in logical coordinates and seconds. Each frame starts
//! with the position and velocity left by the last frame, including on reversal.
use super::{
    CANVAS_HEIGHT, CANVAS_WIDTH, Effect, Layout, MAX_SCALE, MIN_SCALE, Mode, Pulse, Shape,
};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionProfile {
    #[default]
    Balanced,
    Soft,
    Snappy,
}

impl MotionProfile {
    pub fn parse(name: &str) -> Self {
        match name {
            "soft" => Self::Soft,
            "snappy" => Self::Snappy,
            _ => Self::Balanced,
        }
    }

    // Natural angular frequency (rad/s) and damping ratio. Keep notifications
    // quick even on Soft, so the Shell paint deadline doesn't depend on style.
    fn response(self, opening: bool, notice: bool, effect: Effect) -> (f64, f64) {
        let (open, close, damping) = match self {
            Self::Balanced => (23., 28., 0.84),
            Self::Soft => (18., 22., 0.96),
            Self::Snappy => (32., 38., 0.86),
        };
        if notice {
            return (if self == Self::Snappy { 36. } else { 30. }, 0.9);
        }
        let (omega, ratio) = match effect {
            Effect::Jelly => (17., 0.56),
            Effect::Aurora => (12.5, 0.835),
            Effect::Ripple => (14., 0.765),
            Effect::Sparks => (16., 0.76),
            Effect::None => return (if opening { open } else { close }, damping),
        };
        (omega * open / 23., ratio + damping - 0.84)
    }
}

// Transition matrix for displacement and velocity. At critical damping the
// sine term tends to dt, avoiding a division by zero and all sub-stepping.
struct Spring {
    xx: f64,
    xv: f64,
    vx: f64,
    vv: f64,
}

impl Spring {
    fn new(omega: f64, ratio: f64, dt: f64) -> Self {
        let decay = omega * ratio;
        let envelope = (-decay * dt).exp();
        let (cos, sinc) = if ratio >= 1. {
            (1., dt)
        } else {
            let frequency = omega * (1. - ratio * ratio).sqrt();
            let (sin, cos) = (frequency * dt).sin_cos();
            (cos, sin / frequency)
        };
        let xv = envelope * sinc;
        Self {
            xx: envelope * cos + decay * xv,
            xv,
            vx: -omega * omega * xv,
            vv: envelope * cos - decay * xv,
        }
    }

    fn advance(&self, value: &mut f64, velocity: &mut f64, goal: f64) {
        let offset = *value - goal;
        *value = goal + self.xx * offset + self.xv * *velocity;
        *velocity = self.vx * offset + self.vv * *velocity;
    }
}

pub struct Motion {
    pub shape: Shape,
    pub speed: f64,
    pub profile: MotionProfile,
    pub fluid: bool,
    velocity: [f64; 7],
    last: Option<f64>,
    target_height: f64,
    opening: bool,
    moving: bool,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            shape: Shape::for_mode(Mode::Hidden),
            speed: 1.,
            profile: MotionProfile::Balanced,
            fluid: true,
            velocity: [0.; 7],
            last: None,
            target_height: 0.,
            opening: true,
            moving: false,
        }
    }
}

impl Motion {
    /// Exclude time spent asleep, without dropping time during an active spring.
    pub fn wake(&mut self, now: f64) {
        if !self.moving {
            self.last = Some(now);
        }
    }

    fn speed(&self) -> f64 {
        if self.speed.is_finite() {
            self.speed.clamp(0.5, 2.)
        } else {
            1.
        }
    }

    pub(super) fn advance_pulse(&self, pulse: &mut Option<Pulse>, now: f64) {
        let Some(p) = pulse else { return };
        // Consumers use now - start. Only scale the interval since the last
        // sample, so changing speed halfway through never restarts the effect.
        let previous = self.last.unwrap_or(p.start).max(p.start);
        p.start += (now - previous).max(0.) * (1. - self.speed());
        if now - p.start >= p.effect.duration() {
            *pulse = None;
        }
    }

    pub fn advance(&mut self, mode: Mode, now: f64, animate: bool) -> bool {
        self.step(Shape::for_mode(mode), now, animate, Effect::None, false)
    }

    pub(super) fn step(
        &mut self,
        mut goal: Shape,
        now: f64,
        animate: bool,
        effect: Effect,
        lite: bool,
    ) -> bool {
        let dt = self.last.map_or(0., |last| (now - last).max(0.));
        self.last = Some(now);
        goal.fluid &= self.fluid && animate && !lite;
        // Select the direction once per target, never on an overshoot.
        if goal.h != self.target_height {
            self.opening = goal.h >= self.shape.h;
            self.target_height = goal.h;
        }
        // Other parts of an otherwise settled island may still need frames.
        // Don't recompute exponentials while only the artwork is changing.
        let settled = !self.moving
            && self.shape.w == goal.w
            && self.shape.h == goal.h
            && self.shape.scale == goal.scale
            && self.shape.opacity == goal.opacity
            && self.shape.detail == goal.detail
            && self.shape.note == goal.note
            && self.shape.split == goal.split;
        if !animate || settled {
            self.shape = goal;
            self.velocity.fill(0.);
            self.moving = false;
            return false;
        }
        let (omega, ratio) = if lite {
            (48., 1.)
        } else {
            self.profile.response(self.opening, goal.note > 0., effect)
        };
        let omega = omega * self.speed();
        let width = Spring::new(
            if !lite && effect == Effect::Jelly {
                omega * 0.79
            } else {
                omega
            },
            ratio.max(0.78),
            dt,
        );
        let height = Spring::new(omega, if goal.h >= 226. { 1. } else { ratio }, dt);
        let bounded = Spring::new(if lite { omega } else { omega * 1.25 }, 1., dt);
        let s = &mut self.shape;
        if matches!(goal.layout, Layout::Pair(_)) {
            s.seam = goal.seam;
        }
        s.layout = goal.layout;
        s.fluid = goal.fluid;
        if !s.fluid {
            s.split = goal.split;
            self.velocity[6] = 0.;
        }
        self.moving = false;
        for (i, (value, target, spring, min, max)) in [
            (&mut s.w, goal.w, &width, 0., CANVAS_WIDTH),
            (&mut s.h, goal.h, &height, 0., CANVAS_HEIGHT - 1.),
            (&mut s.detail, goal.detail, &bounded, 0., 1.),
            (&mut s.note, goal.note, &bounded, 0., 1.),
            (&mut s.opacity, goal.opacity, &bounded, 0., 1.),
            (&mut s.scale, goal.scale, &bounded, MIN_SCALE, MAX_SCALE),
            (&mut s.split, goal.split, &bounded, 0., 1.),
        ]
        .into_iter()
        .enumerate()
        {
            let v = &mut self.velocity[i];
            if lite {
                // A critical response stays monotone when velocity is directed
                // toward the goal and cannot carry it past the goal.
                let limit = (target - *value) * omega;
                *v = v.clamp(limit.min(0.), limit.max(0.));
            }
            spring.advance(value, v, target);
            if *value < min || *value > max {
                *value = value.clamp(min, max);
                *v = 0.;
            }
            let epsilon = if i < 2 { 0.05 } else { 0.00025 };
            if (*value - target).abs() <= epsilon && v.abs() <= epsilon * omega {
                *value = target;
                *v = 0.;
            } else {
                self.moving = true;
            }
        }
        if s.split == 0. && goal.split == 0. {
            s.seam = goal.seam;
        }
        self.moving
    }
}
