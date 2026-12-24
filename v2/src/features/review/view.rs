use rune::tok::TextStyle;
use rune::{El, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{ButtonVariant, Kit};
use rune_theme_opencode::icons;

use super::diff::{DiffLine, Hunk, Side, hunks, side_by_side};
use super::toolbar::{answer_button, toolbar};
use super::{Answer, Review};
use crate::app::App;
use crate::features::activity::line_counts;
use crate::shared::colors::{added, deleted, tint};
use crate::shared::highlight::code_line;
use crate::shared::icons::file_icon;
use crate::shared::widgets::{line, muted};

const FILE: &str = "src/todos.ts";
const FILE_COUNTS: (u32, u32) = (8, 3);
const PADDING: f32 = 12.0;
const HEADER: f32 = 36.0;
const HUNK_HEADER: f32 = 30.0;
const HUNK_MARGIN: f32 = 4.0;
const SIDES: f32 = 6.0;
const GAP: f32 = 6.0;
const NUMBER: f32 = 36.0;
const NUMBER_GAP: f32 = 8.0;
const SIGN: f32 = 18.0;
const LINE: f32 = 20.0;
const CODE: TextStyle = TextStyle::new(12.0, 400.0).mono().lh(LINE);
const LINE_NUMBER: TextStyle = TextStyle::new(11.0, 400.0).mono().lh(LINE);
const UNDONE: f32 = 0.45;

pub fn diff_view(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let review = &app.review;
    let note = review.scope.note().map(|note| text(note).font(kit.ty.ui).color(kit.c.text_muted));
    let mut file = col()
        .w_full()
        .radius(kit.radius.lg)
        .clip_soft(0.0)
        .border(1.0, kit.c.border_base)
        .child(file_header(review, kit));

    if !review.is_viewed {
        let parts = hunks(review.hides_whitespace);
        let parts = parts.iter().map(|hunk| {
            if hunk.is_changed {
                changed_hunk(review, hunk, kit)
            } else {
                diff_lines(&hunk.lines, review.is_split, kit)
            }
        });
        file = file.child(line(kit)).child(col().w_full().py(HUNK_MARGIN).children(parts));
    }

    let page = col()
        .key("diff")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(PADDING)
        .gap(GAP)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(note)
        .child(file);

    col().w_full().grow(1.0).min_h(0.0).child(toolbar(app, kit, layer)).child(page)
}

fn file_header(review: &Review, kit: &Kit) -> El {
    let total = hunks(review.hides_whitespace).iter().filter(|hunk| hunk.is_changed).count();
    let status = match review.count(Answer::Pending) {
        0 if review.count(Answer::Undone) == total => "File restored".to_owned(),
        0 => "Reviewed".to_owned(),
        pending => format!("{pending} of {total} to review"),
    };
    let undo = answer_button("Undo file", &icons::OUTLINE_UNDO, ButtonVariant::Ghost, kit)
        .on_press(|app: &mut App, _: &mut Tx| app.review.answer_all(Answer::Undone));
    let keep = answer_button("Keep file", &icons::CHECK_SMALL, ButtonVariant::Neutral, kit)
        .on_press(|app: &mut App, _: &mut Tx| app.review.answer_all(Answer::Kept));
    let viewed_icon = if review.is_viewed { &icons::CHECK_SMALL } else { &icons::EYE };
    let viewed = answer_button("Viewed", viewed_icon, ButtonVariant::Ghost, kit)
        .pressed(review.is_viewed)
        .on_press(|app: &mut App, _: &mut Tx| app.review.is_viewed = !app.review.is_viewed);

    row()
        .w_full()
        .h(HEADER)
        .pl(PADDING)
        .pr(SIDES)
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

fn changed_hunk(review: &Review, hunk: &Hunk, kit: &Kit) -> El {
    let answer = review.answer(hunk.id);
    let first = hunk.lines[0].new.or(hunk.lines[0].old).unwrap_or_default();
    let header = row()
        .w_full()
        .h(HUNK_HEADER)
        .pl(PADDING)
        .pr(SIDES)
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
        answer_button(title, image, variant, kit)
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

fn diff_lines(lines: &[DiffLine], is_split: bool, kit: &Kit) -> El {
    let rows: Vec<El> = if is_split {
        side_by_side(lines)
            .into_iter()
            .map(|(left, right)| {
                let middle = el().size(1.0, LINE).fill(kit.c.border_muted);
                let left = half(left, |line| line.old, kit);
                let right = half(right, |line| line.new, kit);

                row().w_full().children([left, middle, right])
            })
            .collect()
    } else {
        lines.iter().map(|line| line_view(line, &[line.old, line.new], kit)).collect()
    };

    col().w_full().children(rows)
}

fn half(line: Option<DiffLine>, number: fn(&DiffLine) -> Option<u32>, kit: &Kit) -> El {
    let view = match line {
        Some(line) => line_view(&line, &[number(&line)], kit),
        None => el().h(LINE).fill(kit.c.layer_01),
    };

    view.flex_basis(0.0).grow(1.0).min_w(0.0).clip_x()
}

fn line_view(line: &DiffLine, numbers: &[Option<u32>], kit: &Kit) -> El {
    let (sign, color) = match line.side() {
        Side::Same => ("", None),
        Side::Added => ("+", Some(added(kit))),
        Side::Removed => ("−", Some(deleted(kit))),
    };
    let numbers = numbers.iter().map(|number| {
        let number = number.map(|number| number.to_string()).unwrap_or_default();
        let number = text(number).font(LINE_NUMBER).color(kit.c.text_faint).nowrap();

        row().w(NUMBER).justify_end().pr(NUMBER_GAP).child(number).a11y_hidden()
    });
    let sign = text(sign).font(CODE).color(color.unwrap_or(kit.c.text_faint)).w(SIGN);
    let view = row()
        .w_full()
        .h(LINE)
        .children(numbers)
        .child(sign)
        .child(code_line(line.code, kit).font(CODE));

    color.into_iter().fold(view, |view, color| view.fill(tint(color)))
}
