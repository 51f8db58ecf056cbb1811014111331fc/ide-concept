use rune::{El, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Placement, Popover};
use rune_theme_opencode::icons;

use crate::app::{App, Popup};

const WIDTH: f32 = 340.0;
const PADDING: f32 = 14.0;
const GAP: f32 = 10.0;

pub fn no_git_button(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let is_open = app.popup == Some(Popup::NoGit);
    let trigger = Button::new("No git")
        .icon(&icons::BRANCH)
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .expanded(is_open)
        .on_press(|app: &mut App, _: &mut Tx| app.toggle_popup(Popup::NoGit))
        .build(kit);

    Popover::new("no git")
        .label("Not a git repository")
        .trigger(trigger)
        .open(is_open)
        .on_close(|app: &mut App| app.close_popup(Popup::NoGit))
        .placement(Placement::BottomStart)
        .width(WIDTH)
        .padding(PADDING)
        .child(content(kit))
        .build(kit, layer)
}

fn content(kit: &Kit) -> El {
    let title =
        text("This folder isn't a git repository").font(kit.ty.ui_medium).color(kit.c.text_base);
    let details = text(
        "The agent can still read and edit files. Without git you can't commit, push, or undo what it changed.",
    )
    .font(kit.ty.ui)
    .color(kit.c.text_muted)
    .wrap();
    let later = Button::new("Not now")
        .variant(ButtonVariant::Ghost)
        .on_press(|app: &mut App, _: &mut Tx| app.close_popup(Popup::NoGit))
        .build(kit);
    let start = Button::new("Initialize git")
        .icon(&icons::BRANCH)
        .variant(ButtonVariant::Contrast)
        .on_press(|app: &mut App, _: &mut Tx| {
            app.has_git = true;
            app.close_popup(Popup::NoGit);
        })
        .build(kit);
    let buttons = row().w_full().justify_end().gap(GAP).children([later, start]);

    col().w_full().gap(GAP).children([title, details, buttons])
}
