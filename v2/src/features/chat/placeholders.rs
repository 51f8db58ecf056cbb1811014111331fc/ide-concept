use rune::{Align, El, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit};
use rune_theme_opencode::icons;

use crate::app::{App, ModelStatus};
use crate::project;
use crate::shared::eyes::{Mood, eyes};
use crate::shared::run_options::MODELS;

const BIG_EYES: f32 = 64.0;
const EYES: f32 = 42.0;
const EYES_GAP: f32 = 14.0;
const GAP: f32 = 4.0;
const BUTTONS_TOP: f32 = 14.0;
const BUTTONS_GAP: f32 = 8.0;
const MAX_WIDTH: f32 = 340.0;

fn state(mark: El, title: String, details: &str, kit: &Kit) -> El {
    let title = text(title).font(kit.ty.body_medium).color(kit.c.text_base);
    let details = text(details.to_owned())
        .font(kit.ty.ui)
        .color(kit.c.text_muted)
        .wrap()
        .align(Align::Center)
        .max_w(MAX_WIDTH);

    col().w_full().h_full().center().gap(GAP).children([mark.mb(EYES_GAP), title, details])
}

pub fn empty(app: &App, kit: &Kit) -> El {
    let mark = eyes(Mood::Intro(app.chat.opened), app.now, BIG_EYES);

    state(mark, "What should we work on?".into(), project::NAME, kit)
}

pub fn starting(app: &App, kit: &Kit) -> El {
    let mark = eyes(Mood::Starting, app.now, EYES);

    state(mark, "Getting ready".into(), "OpenCode is starting.", kit)
}

pub fn model_gone(app: &App, kit: &Kit) -> El {
    let choose = Button::new("Switch model")
        .icon(&icons::MODELS)
        .variant(ButtonVariant::Contrast)
        .on_press(|app: &mut App, _: &mut Tx| app.chat.shows_settings = true)
        .build(kit);
    let retry = Button::new("Check again")
        .icon(&icons::REFRESH)
        .variant(ButtonVariant::Neutral)
        .on_press(|app: &mut App, _: &mut Tx| app.model_status = ModelStatus::Ready)
        .build(kit);
    let page = state(
        eyes(Mood::Worried, app.now, EYES),
        format!("{} isn't available", MODELS[app.chat.options.model]),
        "Choose another one to keep going.",
        kit,
    );

    page.child(row().mt(BUTTONS_TOP).gap(BUTTONS_GAP).children([choose, retry]))
}
