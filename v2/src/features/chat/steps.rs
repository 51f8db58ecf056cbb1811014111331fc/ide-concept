use rune::{El, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use rune_theme_opencode::icons;

use super::{Permission, Status, StepGroup};
use crate::app::App;
use crate::features::activity::line_counts;
use crate::features::editor::CHANGES;
use crate::shared::colors::{added, tint};
use crate::shared::highlight::code_line;
use crate::shared::widgets::{CHIP_RADIUS, SMALL_ICON, card};

const GAP: f32 = 6.0;
const STEP_GAP: f32 = 8.0;
const GUIDE_LEFT: f32 = 6.5;
const GUIDE_GAP: f32 = 14.0;
const VERB: f32 = 40.0;
const CODE_SIDES: f32 = 10.0;
const CODE_TOP: f32 = 7.0;
const CODE_ROW: f32 = 20.0;
const SIGN: f32 = 24.0;
const BOX: f32 = 14.0;
const CARD_PADDING: f32 = 14.0;
const CARD_GAP: f32 = 12.0;
const COMMAND: &str = "npm test";
const COMMAND_OUTPUT: &str = " ✓ todos.test.ts (1)\n Tests  1 passed   212ms";
const FILES_READ: [&str; 4] =
    ["src/todos.ts", "src/storage.ts", "src/ui/item.ts", "src/ui/list.ts"];
const ADDED_LINES: [&str; 4] =
    ["export function toggle(todo: Todo) {", "  todo.done = !todo.done", "  save(todos)", "}"];
const TASKS: [&str; 5] = [
    "Find where todos are saved",
    "Add toggle()",
    "Mark a todo when clicked",
    "Write a test",
    "Run the tests",
];

pub fn example_steps(app: &App, kit: &Kit) -> [El; 4] {
    let is_done = app.chat.current().is_some_and(|session| session.status == Status::Done);
    let read = FILES_READ.map(|path| step("Read", file_link(path, kit), kit));
    let edits = [
        step("Edit", edited_file(kit), kit),
        step("Write", file_link("test/todos.test.ts", kit), kit),
    ];
    let done = if is_done { TASKS.len() } else { TASKS.len() - 1 };
    let tasks = TASKS.iter().enumerate().map(|(index, task)| task_row(task, index < done, kit));
    let tasks_title = format!("Updated todos · {done} of {} done", TASKS.len());

    [
        group(app, StepGroup::Explore, [summary("Read the code · 4 files", kit)], read, kit),
        group(app, StepGroup::Edit, edit_summary(kit), edits, kit),
        group(app, StepGroup::Tasks, [summary(tasks_title, kit)], tasks, kit),
        permission_step(app, kit),
    ]
}

fn summary(words: impl Into<String>, kit: &Kit) -> El {
    text(words.into()).font(kit.ty.ui).color(kit.c.text_muted).nowrap()
}

fn edit_summary(kit: &Kit) -> [El; 3] {
    [summary("Edited 2 files", kit), line_counts(11, 4, kit), summary("and added a test", kit)]
}

fn group(
    app: &App,
    id: StepGroup,
    title: impl IntoIterator<Item = El>,
    steps: impl IntoIterator<Item = El>,
    kit: &Kit,
) -> El {
    let is_open = app.chat.open_groups.contains(&id);
    let arrow = if is_open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT };
    let header = row()
        .gap(GAP)
        .center_y()
        .child(icon(arrow, SMALL_ICON).color(kit.c.icon_muted).a11y_hidden())
        .children(title)
        .role("button")
        .expanded(is_open)
        .on_press(move |app: &mut App, _: &mut Tx| {
            if !app.chat.open_groups.remove(&id) {
                app.chat.open_groups.insert(id);
            }
        });
    let steps = is_open.then(|| {
        let guide = el().w(1.0).self_stretch().fill(kit.c.border_base).a11y_hidden();
        let list = col().grow(1.0).min_w(0.0).gap(STEP_GAP).children(steps);

        row().w_full().pl(GUIDE_LEFT).gap(GUIDE_GAP).child(guide).child(list)
    });

    col().w_full().gap(STEP_GAP).child(header).children(steps)
}

fn step(verb: &str, content: El, kit: &Kit) -> El {
    let verb = text(verb).font(kit.ty.ui).color(kit.c.text_muted).w(VERB);

    row().w_full().gap(STEP_GAP).child(verb).child(col().grow(1.0).min_w(0.0).child(content))
}

fn file_link(path: &'static str, kit: &Kit) -> El {
    let link = el()
        .px(CHIP_RADIUS)
        .radius(CHIP_RADIUS)
        .fill(kit.c.layer_02)
        .hover_fill(kit.c.layer_03)
        .role("button")
        .label(format!("Open {path}"))
        .child(text(path).font(kit.ty.mono).color(kit.c.text_base).nowrap())
        .on_press(move |app: &mut App, _: &mut Tx| app.open_file(path));

    row().child(link)
}

fn edited_file(kit: &Kit) -> El {
    let review = text("Review diff ›")
        .font(kit.ty.ui)
        .color(kit.c.text_muted)
        .nowrap()
        .role("button")
        .on_press(|app: &mut App, _: &mut Tx| app.open_file(CHANGES));
    let lines = ADDED_LINES.map(|line| {
        let sign = text("+").font(kit.ty.mono).color(added(kit));

        row()
            .w_full()
            .h(CODE_ROW)
            .center_y()
            .fill(tint(added(kit)))
            .child(row().w(SIGN).justify_center().child(sign))
            .child(code_line(line, kit).font(kit.ty.mono))
    });
    let code = col()
        .w_full()
        .py(GAP)
        .radius(kit.radius.md)
        .clip_soft(0.0)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_muted)
        .children(lines);
    let title = row().gap(CARD_GAP).center_y().children([file_link("src/todos.ts", kit), review]);

    col().w_full().gap(GAP).children([title, code])
}

fn task_row(task: &str, is_done: bool, kit: &Kit) -> El {
    let color = if is_done { kit.c.text_muted } else { kit.c.text_base };
    let mark = el().size(BOX, BOX).radius(CHIP_RADIUS);
    let mark = if is_done {
        let check = icon(&icons::CHECK_SMALL, BOX).color(kit.c.bg_base);

        mark.fill(added(kit)).center().child(check)
    } else {
        mark.border(1.5, kit.c.border_strong)
    };
    let label = text(task).font(kit.ty.ui).color(color).nowrap();
    let label = if is_done { label.strike(0, task.len(), None) } else { label };

    row().gap(STEP_GAP).center_y().children([mark.a11y_hidden(), label])
}

fn command_line(kit: &Kit) -> El {
    el().w_full()
        .px(CODE_SIDES)
        .py(CODE_TOP)
        .radius(kit.radius.md)
        .fill(kit.c.bg_base)
        .border(1.0, kit.c.border_muted)
        .child(text(COMMAND).font(kit.ty.mono).color(kit.c.text_base).nowrap())
}

fn permission_step(app: &App, kit: &Kit) -> El {
    let Some(permission) = app.chat.permission else { return permission_card(kit) };
    let is_denied = permission == Permission::Denied;
    let title = if is_denied { "Command denied" } else { "Ran the tests · 1 passed" };
    let output =
        (!is_denied).then(|| text(COMMAND_OUTPUT).font(kit.ty.mono).color(kit.c.text_muted).wrap());
    let ran = col().w_full().gap(GAP).child(command_line(kit)).children(output);

    group(app, StepGroup::Run, [summary(title, kit)], [step("Bash", ran, kit)], kit)
}

fn permission_card(kit: &Kit) -> El {
    let button = |title: &str, variant, permission| {
        Button::new(title)
            .variant(variant)
            .control_size(ControlSize::Regular)
            .on_press(move |app: &mut App, _: &mut Tx| app.chat.answer(permission))
            .build(kit)
    };
    let question =
        text("Allow the agent to run this command?").font(kit.ty.body).color(kit.c.text_base);
    let buttons = row().gap(GAP).children([
        button("Allow once", ButtonVariant::Contrast, Permission::Once),
        button("Always allow", ButtonVariant::Neutral, Permission::Always),
        button("Deny", ButtonVariant::Ghost, Permission::Denied),
    ]);

    card(kit).padding(CARD_PADDING).gap(CARD_GAP).children([question, command_line(kit), buttons])
}
