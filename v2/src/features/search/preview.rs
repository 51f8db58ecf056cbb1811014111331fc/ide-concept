use rune::tok::TextStyle;
use rune::{El, col, el, row, text};
use rune_kit::Kit;

use super::palette::mark;
use super::results::{Found, Target};
use crate::features::activity::{Activity, activity_of, line_counts};
use crate::features::editor::data::{Change, lines_of};
use crate::shared::colors::{accent, added, tint};
use crate::shared::highlight::code_line;
use crate::shared::icons::file_icon;
use crate::shared::widgets::{line, muted};

const HEADER: f32 = 36.0;
const SIDES: f32 = 12.0;
const GAP: f32 = 8.0;
const LINE: f32 = 19.0;
const CODE: TextStyle = TextStyle::new(12.0, 400.0).mono().lh(LINE);
const NUMBER: TextStyle = TextStyle::new(11.0, 400.0).mono().lh(LINE);
const NUMBERS: f32 = 38.0;
const NUMBER_GAP: f32 = 12.0;
const LINES_BEFORE_MATCH: usize = 6;
const LINES_SHOWN: usize = 19;

pub fn preview(found: &Found, kit: &Kit) -> El {
    match found.target {
        Target::File(path) => file_preview(path, None, kit),
        Target::Line(path, line) => file_preview(path, Some(line), kit),
        _ => col()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .center()
            .gap(GAP)
            .child(mark(&found.target, kit))
            .child(text(found.title.clone()).font(kit.ty.ui_medium).color(kit.c.text_base))
            .child(muted(found.detail.clone(), kit)),
    }
}

fn file_preview(path: &'static str, matched: Option<usize>, kit: &Kit) -> El {
    let first = matched.unwrap_or(0).saturating_sub(LINES_BEFORE_MATCH);
    let counts = match activity_of(path) {
        Some(Activity::Changed { add, del, .. }) => Some(line_counts(add, del, kit)),
        _ => None,
    };
    let header = row()
        .w_full()
        .h(HEADER)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(file_icon(path, kit))
        .child(muted(path, kit).color(kit.c.text_base))
        .child(el().grow(1.0))
        .children(counts);
    let lines = lines_of(path).iter().enumerate().skip(first).take(LINES_SHOWN);
    let rows = lines.map(|(index, (code, change))| {
        let number = text((index + 1).to_string()).font(NUMBER).color(kit.c.text_faint).nowrap();
        let number = row().w(NUMBERS).justify_end().pr(NUMBER_GAP).child(number).a11y_hidden();
        let view = row().w_full().h(LINE).child(number).child(code_line(code, kit).font(CODE));

        if matched == Some(index) {
            view.fill(tint(accent(kit)))
        } else if matches!(change, Change::Added | Change::Current) {
            view.fill(tint(added(kit)))
        } else {
            view
        }
    });

    col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .clip_x()
        .children([header, line(kit)])
        .child(col().w_full().py(GAP).children(rows))
}
