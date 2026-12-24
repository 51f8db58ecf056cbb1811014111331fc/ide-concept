use rune::{El, el, icon, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use super::steps::{StepGroup, group, summary};
use crate::app::App;
use crate::shared::colors::added;
use crate::shared::widgets::CHIP_RADIUS;

const BOX: f32 = 14.0;
const BOX_BORDER: f32 = 1.5;
const GAP: f32 = 8.0;
const TASKS: [&str; 5] = [
    "Find where todos are saved",
    "Add toggle()",
    "Mark a todo when clicked",
    "Write a test",
    "Run the tests",
];

pub fn tasks(app: &App, is_done: bool, kit: &Kit) -> El {
    let done = if is_done { TASKS.len() } else { TASKS.len() - 1 };
    let title = format!("Updated todos · {done} of {} done", TASKS.len());
    let rows = TASKS.iter().enumerate().map(|(index, task)| task_row(task, index < done, kit));

    group(app, StepGroup::Tasks, [summary(title, kit)], rows, kit)
}

fn task_row(task: &str, is_done: bool, kit: &Kit) -> El {
    let color = if is_done { kit.c.text_muted } else { kit.c.text_base };
    let mark = el().size(BOX, BOX).radius(CHIP_RADIUS);
    let mark = if is_done {
        let check = icon(&icons::CHECK_SMALL, BOX).color(kit.c.bg_base);

        mark.fill(added(kit)).center().child(check)
    } else {
        mark.border(BOX_BORDER, kit.c.border_strong)
    };
    let label = text(task).font(kit.ty.ui).color(color).nowrap();
    let label = if is_done { label.strike(0, task.len(), None) } else { label };

    row().gap(GAP).center_y().children([mark.a11y_hidden(), label])
}
