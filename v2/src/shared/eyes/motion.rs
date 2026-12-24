use std::f32::consts::PI;

const FIRST_MOVE: f32 = 0.15;
const FLIP_EVERY: f32 = 1.5;
const FLIP: Spring = Spring { damping: 1.8, stiffness: 4.1 };
const SPIN: Spring = Spring { damping: 2.7, stiffness: 3.6 };
const BOUNCE: Spring = Spring { damping: 7.0, stiffness: 14.0 };
const SPINNING_STRETCH: f32 = 0.4;
const SPINNING_SQUEEZE: f32 = -0.8;
const OPEN: Spring = Spring { damping: 7.0, stiffness: 14.0 };
const OPEN_DELAY: f32 = 0.34;
const CLOSE_SECONDS: f32 = 0.4;
const FULL_SPEED_SHARE: f32 = 0.62;

pub const GAP: f32 = 0.52;
const SPINNING_GAP: f32 = 0.2;
const BUBBLE_RADIUS: f32 = 0.36;
pub const EYE_WIDTH: f32 = 0.34;
pub const EYE_HEIGHT: f32 = 0.56;

const SMILE_FROM: f32 = 0.95;
const SMILE_TO: f32 = 2.4;
const SMILE: Spring = Spring { damping: 14.0, stiffness: 18.0 };
const BLINKS_AFTER_WORK: [f32; 2] = [SMILE_FROM, SMILE_TO];
const INTRO_SMILE_FROM: f32 = 3.3;
const INTRO_SMILE_TO: f32 = 4.8;
const INTRO_BLINKS: [f32; 4] = [1.6, 1.9, INTRO_SMILE_FROM, INTRO_SMILE_TO];
const BLINK_SECONDS: f32 = 0.09;
const SHUT: f32 = 0.88;
const INTRO_OPENS_AT: f32 = 0.6;
const INTRO_SECONDS: f32 = 5.8;

pub const SETTLE_SECONDS: f32 = 3.0;

#[derive(Clone, Copy)]
struct Spring {
    damping: f32,
    stiffness: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub stretch: f32,
    pub direction: f32,
}

pub struct Face {
    pub eyes: [Eye; 2],
    pub smile: f32,
}

struct Pose {
    angle: f32,
    speed: f32,
    open: f32,
    shut: f32,
}

pub fn resting() -> Face {
    Face { eyes: eyes_in(Pose { angle: 0.0, speed: 0.0, open: 1.0, shut: 0.0 }), smile: 0.0 }
}

pub fn happy() -> Face {
    Face { smile: 1.0, ..resting() }
}

pub fn working(seconds: f32) -> Face {
    Face { eyes: working_eyes(seconds, f32::INFINITY), smile: 0.0 }
}

pub fn after_work(worked: f32, since: f32, stays_happy: bool) -> Face {
    if since >= SETTLE_SECONDS {
        return if stays_happy { happy() } else { resting() };
    }

    let smile_to = if stays_happy { SETTLE_SECONDS + BLINK_SECONDS } else { SMILE_TO };

    Face {
        eyes: working_eyes(worked + since, worked),
        smile: smile_between(since, SMILE_FROM, smile_to),
    }
}

pub fn intro(seconds: f32) -> Face {
    let time = seconds % INTRO_SECONDS;
    let (share, speed) = turn(time, FIRST_MOVE, SPIN);
    let eyes = eyes_in(Pose {
        angle: 2.0 * PI * share,
        speed: speed_share(speed, SPIN),
        open: closing(time) + spring(time, INTRO_OPENS_AT, OPEN),
        shut: shutness(time, INTRO_BLINKS),
    });

    Face { eyes, smile: smile_between(time, INTRO_SMILE_FROM, INTRO_SMILE_TO) }
}

fn working_eyes(seconds: f32, stopped_at: f32) -> [Eye; 2] {
    let last = seconds.min(stopped_at);
    let count = ((last - FIRST_MOVE) / FLIP_EVERY).ceil().max(0.0) as usize;
    let flips = (0..count).map(|index| FIRST_MOVE + index as f32 * FLIP_EVERY);
    let last_flip = flips.clone().next_back().unwrap_or(0.0);
    let (share, speed) = flips
        .map(|at| turn(seconds, at, FLIP))
        .fold((0.0, 0.0), |total, turned| (total.0 + turned.0, total.1 + turned.1));
    let opens_at = stopped_at.max(last_flip + OPEN_DELAY);

    eyes_in(Pose {
        angle: PI * share,
        speed: speed_share(speed, FLIP),
        open: closing(seconds) + spring(seconds, opens_at, OPEN),
        shut: shutness(seconds, BLINKS_AFTER_WORK.map(|delay| stopped_at + delay)),
    })
}

fn eyes_in(Pose { angle, speed, open, shut }: Pose) -> [Eye; 2] {
    let distance = GAP + SPINNING_GAP * speed;
    let width = mix(BUBBLE_RADIUS, EYE_WIDTH, open);
    let height = mix(BUBBLE_RADIUS, EYE_HEIGHT, open) * (1.0 - SHUT * shut);

    [-1.0, 1.0].map(|side| Eye {
        center: [side * distance * angle.cos(), side * distance * angle.sin()],
        size: [width, height],
        stretch: 1.0 + SPINNING_STRETCH * speed,
        direction: angle + PI / 2.0,
    })
}

impl Eye {
    pub fn point(&self, turn: f32) -> [f32; 2] {
        let (sin, cos) = self.direction.sin_cos();
        let (x, y) = (self.size[0] * turn.cos(), self.size[1] * turn.sin());
        let along = (x * cos + y * sin) * self.stretch;
        let across = (y * cos - x * sin) * self.stretch.powf(SPINNING_SQUEEZE);

        [self.center[0] + along * cos - across * sin, self.center[1] + along * sin + across * cos]
    }
}

fn turn(time: f32, from: f32, pace: Spring) -> (f32, f32) {
    let arrival = from + (PI - pace.stiffness.atan2(pace.damping)) / pace.stiffness;

    if time < arrival {
        return (spring(time, from, pace), spring_speed(time, from, pace));
    }

    let elapsed = time - arrival;
    let speed = spring_speed(arrival, from, pace) * (-BOUNCE.damping * elapsed).exp();

    (1.0 + speed / BOUNCE.stiffness * (BOUNCE.stiffness * elapsed).sin(), speed)
}

fn smile_between(seconds: f32, from: f32, to: f32) -> f32 {
    if seconds < from || seconds >= to {
        return 0.0;
    }

    spring(seconds, from, SMILE) * (1.0 - ease(seconds, to - BLINK_SECONDS, to))
}

pub fn shutness<const N: usize>(seconds: f32, blinks: [f32; N]) -> f32 {
    blinks.iter().map(|at| (1.0 - (seconds - at).abs() / BLINK_SECONDS).max(0.0)).sum()
}

fn closing(seconds: f32) -> f32 {
    1.0 - ease(seconds, FIRST_MOVE, FIRST_MOVE + CLOSE_SECONDS)
}

fn speed_share(speed: f32, pace: Spring) -> f32 {
    (speed.abs() / (pace.stiffness * FULL_SPEED_SHARE)).min(1.0)
}

fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

pub fn ease(time: f32, from: f32, to: f32) -> f32 {
    let progress = ((time - from) / (to - from)).clamp(0.0, 1.0);

    progress.powi(3) * (10.0 + progress * (-15.0 + 6.0 * progress))
}

fn spring(time: f32, from: f32, Spring { damping, stiffness }: Spring) -> f32 {
    if time <= from {
        return 0.0;
    }

    let elapsed = time - from;
    let swing = (stiffness * elapsed).cos() + damping / stiffness * (stiffness * elapsed).sin();

    1.0 - (-damping * elapsed).exp() * swing
}

fn spring_speed(time: f32, from: f32, Spring { damping, stiffness }: Spring) -> f32 {
    let elapsed = (time - from).max(0.0);

    (-damping * elapsed).exp()
        * (stiffness + damping.powi(2) / stiffness)
        * (stiffness * elapsed).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settles_open_after_work() {
        let face = after_work(4.0, SETTLE_SECONDS - 0.01, false);
        let rest = resting();

        assert!((face.eyes[0].size[1] - rest.eyes[0].size[1]).abs() < 0.02);
        assert_eq!(face.smile, 0.0);
        assert!(after_work(4.0, 1.6, false).smile > 0.9);
        assert_eq!(after_work(4.0, 9.0, true).smile, 1.0);
    }

    #[test]
    fn never_breaks_while_working() {
        for frame in 0..600 {
            let face = working(frame as f32 / 60.0);

            assert!(face.eyes.iter().all(|eye| eye.point(1.0).iter().all(|at| at.is_finite())));
        }
    }
}
