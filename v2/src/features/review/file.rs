use rune::{El, Tx, col, el, row, text};
use rune_kit::{ButtonVariant, Kit};
use rune_theme_opencode::icons;

use super::diff::hunks;
use super::hunk::{HUNK_MARGIN, changed_hunk};
use super::lines::diff_lines;
use super::toolbar::answer_button;
use super::{Answer, Review};
use crate::app::App;
use crate::project::line_counts;
use crate::shared::icons::file_icon;
use crate::shared::widgets::{line, muted};

const FILE: &str = "src/todos.ts";
const FILE_COUNTS: (u32, u32) = (8, 3);
const HEADER: f32 = 36.0;
const START: f32 = 12.0;
const END: f32 = 6.0;
const GAP: f32 = 6.0;

pub fn file_diff(review: &Review, kit: &Kit) -> El {
    let file = col()
        .w_full()
        .radius(kit.radius.lg)
        .clip_soft(0.0)
        .border(1.0, kit.c.border_base)
        .child(header(review, kit));

    if review.is_viewed {
        return file;
    }

    let parts = hunks(review.hides_whitespace).into_iter().map(|hunk| {
        if hunk.is_changed {
            changed_hunk(review, &hunk, kit)
        } else {
            diff_lines(&hunk.lines, review.is_split, kit)
        }
    });

    file.child(line(kit)).child(col().w_full().py(HUNK_MARGIN).children(parts))
}

fn header(review: &Review, kit: &Kit) -> El {
    let total = hunks(review.hides_whitespace).iter().filter(|hunk| hunk.is_changed).count();
    let status = match review.count(Answer::Pending) {
        0 if review.count(Answer::Undone) == total => "File restored".to_owned(),
        0 => "Reviewed".to_owned(),
        pending => format!("{pending} of {total} to review"),
    };
    let undo = answer_button("Undo file", &icons::OUTLINE_UNDO, ButtonVariant::Ghost)
        .on_press(|app: &mut App, _: &mut Tx| app.review.answer_all(Answer::Undone));
    let keep = answer_button("Keep file", &icons::CHECK_SMALL, ButtonVariant::Neutral)
        .on_press(|app: &mut App, _: &mut Tx| app.review.answer_all(Answer::Kept));
    let viewed_icon = if review.is_viewed { &icons::CHECK_SMALL } else { &icons::EYE };
    let viewed = answer_button("Viewed", viewed_icon, ButtonVariant::Ghost)
        .pressed(review.is_viewed)
        .on_press(|app: &mut App, _: &mut Tx| app.review.is_viewed = !app.review.is_viewed);

    row()
        .w_full()
        .h(HEADER)
        .pl(START)
        .pr(END)
        .gap(GAP)
        .center_y()
        .fill(kit.c.layer_01)
        .child(file_icon(FILE, kit))
        .child(text(FILE).font(kit.ty.mono).color(kit.c.text_base).nowrap())
        .child(line_counts(FILE_COUNTS.0, FILE_COUNTS.1, kit))
        .child(el().grow(1.0))
        .child(muted(status, kit))
        .children([undo.build(kit), keep.build(kit), viewed.build(kit)])
}
