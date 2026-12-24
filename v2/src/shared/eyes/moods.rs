use std::f32::consts::TAU;

use super::motion::{EYE_HEIGHT, EYE_WIDTH, GAP, ease, shutness};
use super::outline::{Point, bar, ellipse, lid};

const DROOP_EVERY: f32 = 3.4;
const DROOP: f32 = 0.6;
const TILT_EVERY: f32 = 3.6;
const TILT: f32 = 0.24;
const TILTS: [(f32, f32); 6] =
    [(0.15, 0.0), (0.28, TILT), (0.55, TILT), (0.68, -TILT), (0.88, -TILT), (1.0, 0.0)];
const DOZE_EVERY: f32 = 4.0;
const SHUT_LID: f32 = 0.22;
const DOZES: [(f32, f32); 5] =
    [(0.08, 1.0), (0.7, SHUT_LID), (0.84, SHUT_LID), (0.9, 1.0), (1.0, 1.0)];
const SEEK_EVERY: f32 = 3.2;
const SEEK: f32 = 0.2;
const SEEK_HOLD: f32 = 2.2;
const SEEK_GAP: f32 = 0.46;
const SEEK_EYE_WIDTH: f32 = 0.3;
const SEEK_BLINKS: [f32; 2] = [0.8, 2.4];
const SHAKE_EVERY: f32 = 3.4;
const SHAKE_FROM: f32 = 2.4;
const SHAKE_SECONDS: f32 = 0.8;
const SHAKE: f32 = 0.06;
const WORRIED_TILT: f32 = 0.35;

pub fn starting(now: f64) -> [Vec<Point>; 2] {
    let closing = 0.5 - 0.5 * (TAU * cycle(now, DROOP_EVERY) / DROOP_EVERY).cos();

    [-GAP, GAP].map(|x| lid([x, 0.0], 0.0, 1.0 - DROOP * closing))
}

pub fn asking(now: f64) -> [Vec<Point>; 2] {
    let (sin, cos) = keyed(cycle(now, TILT_EVERY) / TILT_EVERY, &TILTS).sin_cos();

    [-GAP, GAP].map(|x| {
        ellipse([x, 0.0], [EYE_WIDTH, EYE_HEIGHT])
            .into_iter()
            .map(|[x, y]| [x * cos - y * sin, x * sin + y * cos])
            .collect()
    })
}

pub fn stopped() -> [Vec<Point>; 2] {
    [-GAP, GAP].map(bar)
}

pub fn asleep(now: f64) -> [Vec<Point>; 2] {
    let open = keyed(cycle(now, DOZE_EVERY) / DOZE_EVERY, &DOZES);

    [-GAP, GAP].map(|x| lid([x, 0.0], 0.0, open))
}

pub fn searching(now: f64) -> [Vec<Point>; 2] {
    let time = cycle(now, SEEK_EVERY);
    let side = (SEEK_HOLD * (TAU * time / SEEK_EVERY).cos()).clamp(-1.0, 1.0);
    let shift = -SEEK * side * (1.5 - 0.5 * side * side);
    let height = EYE_HEIGHT * (1.0 - shutness(time, SEEK_BLINKS)).max(0.12);

    [-SEEK_GAP, SEEK_GAP].map(|x| ellipse([x + shift, 0.0], [SEEK_EYE_WIDTH, height]))
}

pub fn worried(now: f64) -> [Vec<Point>; 2] {
    let share = ((cycle(now, SHAKE_EVERY) - SHAKE_FROM) / SHAKE_SECONDS).clamp(0.0, 1.0);
    let shift = -SHAKE * (2.0 * TAU * share).sin();

    [(-GAP, -WORRIED_TILT), (GAP, WORRIED_TILT)].map(|(x, tilt)| lid([x + shift, 0.0], tilt, 1.0))
}

fn keyed(share: f32, keys: &[(f32, f32)]) -> f32 {
    let Some(next) = keys.iter().position(|(at, _)| share < *at) else {
        return keys[keys.len() - 1].1;
    };
    let Some(before) = next.checked_sub(1) else { return keys[0].1 };
    let ((from, start), (to, end)) = (keys[before], keys[next]);

    start + (end - start) * ease(share, from, to)
}

fn cycle(now: f64, seconds: f32) -> f32 {
    now.rem_euclid(f64::from(seconds)) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_inside_its_box() {
        for frame in 0..600 {
            let now = f64::from(frame) / 60.0;
            let eyes = [starting(now), asking(now), stopped(), asleep(now), searching(now)];
            let points = eyes.into_iter().chain([worried(now)]).flatten().flatten();

            for [x, y] in points {
                assert!(x.abs() <= 1.0 && y.abs() <= 0.8, "{x} {y} at {now}");
            }
        }
    }
}
