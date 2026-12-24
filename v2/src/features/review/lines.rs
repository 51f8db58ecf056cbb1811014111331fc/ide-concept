use rune::tok::TextStyle;
use rune::{El, col, el, row, text};
use rune_kit::Kit;

use super::diff::{DiffLine, Side, side_by_side};
use crate::shared::colors::{added, deleted, tint};
use crate::shared::highlight::code_line;

const NUMBER: f32 = 36.0;
const NUMBER_GAP: f32 = 8.0;
const SIGN: f32 = 18.0;
const LINE: f32 = 20.0;
const CODE: TextStyle = TextStyle::new(12.0, 400.0).mono().lh(LINE);
pub const LINE_NUMBER: TextStyle = TextStyle::new(11.0, 400.0).mono().lh(LINE);

pub fn diff_lines(lines: &[DiffLine], is_split: bool, kit: &Kit) -> El {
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
