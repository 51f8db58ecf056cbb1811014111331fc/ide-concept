use std::f32::consts::{PI, TAU};

pub type Point = [f32; 2];

const EYE_POINTS: usize = 64;
const SMILE_POINTS: usize = 24;
const CAP_POINTS: usize = 8;
const CURVE_POINTS: usize = 12;
const SMILE_RADIUS: [f32; 2] = [0.333, 0.357];
const SMILE_HALF_WIDTH: f32 = 0.105;
const BAR_HALF_LENGTH: f32 = 0.24;
const LID_BOTTOM: f32 = 0.42;
const LID_MIDDLE: f32 = 0.09;
const LID_LEFT: Point = [-0.28, -0.24];
const LID_RIGHT: Point = [0.28, -0.24];
const LID: [[Point; 3]; 4] = [
    [[0.33, -0.24], [0.35, -0.2], [0.34, -0.15]],
    [[0.32, 0.18], [0.18, LID_BOTTOM], [0.0, LID_BOTTOM]],
    [[-0.18, LID_BOTTOM], [-0.32, 0.18], [-0.34, -0.15]],
    [[-0.35, -0.2], [-0.33, -0.24], LID_LEFT],
];

pub fn ellipse([x, y]: Point, [width, height]: [f32; 2]) -> Vec<Point> {
    round(|angle| [x + width * angle.cos(), y + height * angle.sin()])
}

pub fn round(point: impl Fn(f32) -> Point) -> Vec<Point> {
    (0..EYE_POINTS).map(|at| point(TAU * at as f32 / EYE_POINTS as f32)).collect()
}

pub fn bar(center: f32) -> Vec<Point> {
    [1.0, -1.0]
        .into_iter()
        .flat_map(|side| {
            (0..=2 * CAP_POINTS).map(move |at| {
                let angle = PI * at as f32 / (2 * CAP_POINTS) as f32 - PI / 2.0;

                [
                    center + side * (BAR_HALF_LENGTH + SMILE_HALF_WIDTH * angle.cos()),
                    side * SMILE_HALF_WIDTH * angle.sin(),
                ]
            })
        })
        .collect()
}

pub fn lid([x, y]: Point, tilt: f32, open: f32) -> Vec<Point> {
    let mut start = LID_RIGHT;
    let mut points = vec![start];
    let (sin, cos) = tilt.sin_cos();

    for [first, second, end] in LID {
        points.extend(
            (1..=CURVE_POINTS)
                .map(|at| curve([start, first, second, end], at as f32 / CURVE_POINTS as f32)),
        );
        start = end;
    }

    points
        .into_iter()
        .map(|[along, down]| [along, (down - LID_MIDDLE) * open])
        .map(|[along, down]| [x + along * cos - down * sin, y + along * sin + down * cos])
        .collect()
}

fn curve(points: [Point; 4], share: f32) -> Point {
    let rest = 1.0 - share;
    let weights =
        [rest.powi(3), 3.0 * rest.powi(2) * share, 3.0 * rest * share.powi(2), share.powi(3)];

    [0, 1].map(|axis| points.iter().zip(weights).map(|(point, weight)| point[axis] * weight).sum())
}

pub fn smile(center: f32, amount: f32) -> Vec<Point> {
    let arc = |grow: f32| {
        (0..=SMILE_POINTS).map(move |at| {
            let angle = PI + PI * at as f32 / SMILE_POINTS as f32;

            [
                center + (SMILE_RADIUS[0] + grow) * angle.cos(),
                (SMILE_RADIUS[1] + grow) * angle.sin(),
            ]
        })
    };
    let cap = |side: f32| {
        (1..CAP_POINTS).map(move |at| {
            let angle = PI * at as f32 / CAP_POINTS as f32;
            let x = center + side * SMILE_RADIUS[0];

            [x + side * SMILE_HALF_WIDTH * angle.cos(), SMILE_HALF_WIDTH * angle.sin()]
        })
    };
    let inner: Vec<_> = arc(-SMILE_HALF_WIDTH).collect();
    let left: Vec<_> = cap(-1.0).collect();

    arc(SMILE_HALF_WIDTH)
        .chain(cap(1.0))
        .chain(inner.into_iter().rev())
        .chain(left.into_iter().rev())
        .map(|[x, y]| [x, y * amount])
        .collect()
}
