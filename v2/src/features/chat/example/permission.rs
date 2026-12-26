use rune::{El, Icon, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use super::steps::{StepGroup, group, step, summary};
use crate::app::App;
use crate::shared::icons;
use crate::shared::widgets::card;

const GAP: f32 = 6.0;
const CODE_SIDES: f32 = 10.0;
const CODE_TOP: f32 = 7.0;
const CARD_PADDING: f32 = 14.0;
const CARD_GAP: f32 = 12.0;
const COMMAND: &str = "npm test";
const COMMAND_OUTPUT: &str = " ✓ todos.test.ts (1)\n Tests  1 passed   212ms";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Permission {
    Once,
    Always,
    Denied,
}

pub fn permission_step(app: &App, kit: &Kit) -> El {
    let Some(permission) = app.chat.example.permission else { return permission_card(kit) };
    let is_denied = permission == Permission::Denied;
    let title = if is_denied { "Command denied" } else { "Ran the tests · 1 passed" };
    let output =
        (!is_denied).then(|| text(COMMAND_OUTPUT).font(kit.ty.mono).color(kit.c.text_muted).wrap());
    let ran = col().w_full().gap(GAP).child(command_line(kit)).children(output);

    group(app, StepGroup::Run, [summary(title, kit)], [step("Bash", ran, kit)], kit)
}

fn permission_card(kit: &Kit) -> El {
    let button = |title: &str, icon: &'static Icon, variant, permission| {
        Button::new(title)
            .variant(variant)
            .icon(icon)
            .control_size(ControlSize::Regular)
            .on_press(move |app: &mut App, _: &mut Tx| app.chat.answer(permission))
            .build(kit)
    };
    let question =
        text("Allow the agent to run this command?").font(kit.ty.body).color(kit.c.text_base);
    let buttons = row().gap(GAP).children([
        button("Allow once", &icons::CHECK, ButtonVariant::Contrast, Permission::Once),
        button("Always allow", &icons::CHECK_ALL, ButtonVariant::Neutral, Permission::Always),
        button("Deny", &icons::CLOSE, ButtonVariant::Ghost, Permission::Denied),
    ]);

    card(kit).padding(CARD_PADDING).gap(CARD_GAP).children([question, command_line(kit), buttons])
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
