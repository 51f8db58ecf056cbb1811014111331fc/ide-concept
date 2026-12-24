use rune::{El, Tx, col, row, text};
use rune_kit::Kit;

use super::steps::{StepGroup, file_link, group, step, summary};
use crate::app::App;
use crate::project::line_counts;
use crate::shared::colors::{added, tint};
use crate::shared::highlight::code_line;

const GAP: f32 = 6.0;
const TITLE_GAP: f32 = 12.0;
const CODE_ROW: f32 = 20.0;
const SIGN: f32 = 24.0;
const ADDED_LINES: [&str; 4] =
    ["export function toggle(todo: Todo) {", "  todo.done = !todo.done", "  save(todos)", "}"];

pub fn edits(app: &App, kit: &Kit) -> El {
    let title =
        [summary("Edited 2 files", kit), line_counts(11, 4, kit), summary("and added a test", kit)];
    let steps = [
        step("Edit", edited_file(kit), kit),
        step("Write", file_link("test/todos.test.ts", kit), kit),
    ];

    group(app, StepGroup::Edit, title, steps, kit)
}

fn edited_file(kit: &Kit) -> El {
    let review = text("Review diff ›")
        .font(kit.ty.ui)
        .color(kit.c.text_muted)
        .nowrap()
        .role("button")
        .on_press(|app: &mut App, _: &mut Tx| app.open_changes());
    let title = row().gap(TITLE_GAP).center_y().children([file_link("src/todos.ts", kit), review]);
    let code = col()
        .w_full()
        .py(GAP)
        .radius(kit.radius.md)
        .clip_soft(0.0)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_muted)
        .children(ADDED_LINES.map(|line| added_line(line, kit)));

    col().w_full().gap(GAP).children([title, code])
}

fn added_line(line: &str, kit: &Kit) -> El {
    let sign = text("+").font(kit.ty.mono).color(added(kit));

    row()
        .w_full()
        .h(CODE_ROW)
        .center_y()
        .fill(tint(added(kit)))
        .child(row().w(SIGN).justify_center().child(sign))
        .child(code_line(line, kit).font(kit.ty.mono))
}
