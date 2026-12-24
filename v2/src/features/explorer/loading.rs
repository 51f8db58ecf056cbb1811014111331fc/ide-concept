use rune::{El, col, el};
use rune_kit::Kit;

const ROW: f32 = 9.0;
const GAP: f32 = 14.0;
const ROWS: [(f32, f32); 9] = [
    (0.6, 0.0),
    (0.44, 0.0),
    (0.7, 14.0),
    (0.52, 14.0),
    (0.7, 28.0),
    (0.64, 28.0),
    (0.48, 14.0),
    (0.58, 0.0),
    (0.4, 0.0),
];

pub fn loading(kit: &Kit) -> El {
    let rows = ROWS.map(|(width, indent)| {
        el().w_frac(width).h(ROW).ml(indent).radius(kit.radius.sm).fill(kit.c.layer_02)
    });

    col().w_full().gap(GAP).padding(GAP).label("Loading project files").busy(true).children(rows)
}
