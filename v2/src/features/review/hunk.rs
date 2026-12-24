use rune::{El, Tx, col, el, row, text};
use rune_kit::{ButtonVariant, Kit};
use rune_theme_opencode::icons;

use super::diff::Hunk;
use super::lines::{LINE_NUMBER, diff_lines};
use super::toolbar::answer_button;
use super::{Answer, Review};
use crate::app::App;
use crate::shared::colors::added;
use crate::shared::widgets::{line, muted};

pub const HUNK_MARGIN: f32 = 4.0;
const HEADER: f32 = 30.0;
const START: f32 = 12.0;
const END: f32 = 6.0;
const GAP: f32 = 6.0;
const UNDONE: f32 = 0.45;

pub fn changed_hunk(review: &Review, hunk: &Hunk, kit: &Kit) -> El {
    let answer = review.answer(hunk.id);
    let first = hunk.lines[0].new.or(hunk.lines[0].old).unwrap_or_default();
    let header = row()
        .w_full()
        .h(HEADER)
        .pl(START)
        .pr(END)
        .gap(GAP)
        .center_y()
        .fill(kit.c.layer_01)
        .child(text(format!("Line {first}")).font(LINE_NUMBER).color(kit.c.text_muted).nowrap())
        .child(el().grow(1.0))
        .children(hunk_buttons(hunk.id, answer, kit));
    let lines = (answer != Answer::Kept).then(|| {
        let lines = diff_lines(&hunk.lines, review.is_split, kit);

        if answer == Answer::Undone { lines.opacity(UNDONE) } else { lines }
    });

    col()
        .key(format!("hunk {}", hunk.id))
        .w_full()
        .my(HUNK_MARGIN)
        .children([line(kit), header])
        .children(lines)
        .child(line(kit))
}

fn hunk_buttons(id: usize, answer: Answer, kit: &Kit) -> Vec<El> {
    let button = |title, image, variant, next| {
        answer_button(title, image, variant)
            .on_press(move |app: &mut App, _: &mut Tx| {
                app.review.answers.insert(id, next);
            })
            .build(kit)
    };

    if answer == Answer::Pending {
        return vec![
            button("Undo", &icons::OUTLINE_UNDO, ButtonVariant::Ghost, Answer::Undone),
            button("Keep", &icons::CHECK_SMALL, ButtonVariant::Neutral, Answer::Kept),
        ];
    }

    let status = if answer == Answer::Kept {
        muted("Kept", kit).color(added(kit))
    } else {
        muted("Undone, file restored", kit)
    };

    vec![status, button("Change", &icons::PENCIL_LINE, ButtonVariant::Ghost, Answer::Pending)]
}
