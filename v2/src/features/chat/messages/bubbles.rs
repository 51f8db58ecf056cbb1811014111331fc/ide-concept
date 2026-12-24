use rune::{Color, El, col, el, row, text};
use rune_kit::Kit;

use crate::shared::eyes::{Mood, eyes};

const EYES: f32 = 18.0;
const EYES_TOP: f32 = 4.0;
const EYES_GAP: f32 = 12.0;
const PARAGRAPH_GAP: f32 = 12.0;
const BUBBLE_SHARE: f32 = 0.85;
const BUBBLE_SIDES: f32 = 12.0;
const BUBBLE_TOP: f32 = 8.0;
const QUEUED_DASH: (f32, f32) = (4.0, 3.0);

pub fn agent_row(mood: Mood, now: f64, content: impl IntoIterator<Item = El>) -> El {
    let body = col().grow(1.0).min_w(0.0).gap(PARAGRAPH_GAP).children(content);

    row().w_full().gap(EYES_GAP).child(eyes(mood, now, EYES).mt(EYES_TOP)).child(body)
}

pub fn bubble(words: &str, kit: &Kit) -> El {
    on_the_right(message(words, kit.c.text_base, kit).fill(kit.c.layer_02))
}

pub fn queued_bubble(words: &str, kit: &Kit) -> El {
    let (dash, gap) = QUEUED_DASH;
    let message = message(words, kit.c.text_muted, kit);

    on_the_right(message.border(1.0, kit.c.border_strong).border_dash(dash, gap))
}

fn message(words: &str, color: Color, kit: &Kit) -> El {
    el().max_w_frac(BUBBLE_SHARE)
        .px(BUBBLE_SIDES)
        .py(BUBBLE_TOP)
        .radius(kit.radius.xl)
        .child(text(words.to_owned()).font(kit.ty.body).color(color).wrap())
}

fn on_the_right(message: El) -> El {
    row().w_full().justify_end().child(message)
}
