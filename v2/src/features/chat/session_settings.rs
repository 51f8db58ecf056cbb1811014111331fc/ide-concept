use rune::{El, Tx, col, el, row, text};
use rune_kit::{Kit, Progress, SegmentedControl, Select, SelectAppearance};
use rune_theme_opencode::icons;

use super::data::{AGENTS, MODELS, PERMISSIONS, REASONING};
use crate::app::{App, ModelStatus};
use crate::shared::glass;
use crate::shared::widgets::{icon_button, label, line, muted};

const WIDTH: f32 = 404.0;
const EDGE: f32 = 8.0;
const HEADER: f32 = 40.0;
const ROW: f32 = 38.0;
const LABEL: f32 = 84.0;
const SIDES: f32 = 14.0;
const GAP: f32 = 10.0;
const CONTROL: f32 = WIDTH - SIDES * 2.0 - LABEL - GAP;
const MENU_HEIGHT: f32 = 240.0;
const FOOTER: f32 = 40.0;
const CONTEXT_USED: f32 = 6.4;

pub fn session_settings(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let composer = &app.chat.composer;
    let close = icon_button(
        "close session settings",
        &icons::XMARK_SMALL,
        "Close session settings",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.chat.shows_settings = false,
    );
    let header = row()
        .w_full()
        .h(HEADER)
        .pl(SIDES)
        .pr(EDGE)
        .center_y()
        .child(text("Session").font(kit.ty.ui_medium).color(kit.c.text_base))
        .child(el().grow(1.0))
        .child(close);
    let model = select(app, "Model", &MODELS, None, composer.model, kit, layer, |app, model| {
        app.chat.composer.model = model;
        app.model_status = ModelStatus::Ready;
    });
    let permission_names = PERMISSIONS.map(|(name, _)| name);
    let permission_hints = PERMISSIONS.map(|(_, hint)| Some(hint));
    let permissions = select(
        app,
        "Permissions",
        &permission_names,
        Some(&permission_hints),
        composer.permission_mode,
        kit,
        layer,
        |app, mode| app.chat.composer.permission_mode = mode,
    );
    let reasoning = select(
        app,
        "Reasoning",
        &REASONING,
        None,
        REASONING[composer.reasoning],
        kit,
        layer,
        |app, level| {
            app.chat.composer.reasoning =
                REASONING.iter().position(|other| *other == level).unwrap_or_default();
        },
    );
    let agent =
        segments("Agent", &AGENTS.map(|(name, _)| name), composer.agent, kit, |app, index| {
            app.chat.composer.agent = index;
        });
    let rows = [
        setting("Model", model, kit),
        setting("Reasoning", reasoning, kit),
        setting("Agent", agent.help(app.chat.agent_hint()), kit),
        setting("Permissions", permissions, kit),
    ];
    let usage = row()
        .w_full()
        .h(FOOTER)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(label(format!("Context {CONTEXT_USED}%"), kit).font(kit.ty.small))
        .child(el().grow(1.0).child(Progress::new(Some(CONTEXT_USED / 100.0)).build(kit)))
        .child(muted("$0.28 of $50", kit));
    let view = col()
        .key("session settings card")
        .w(WIDTH)
        .radius(kit.radius.lg)
        .role("group")
        .label("Session settings")
        .children([header, line(kit)])
        .child(col().w_full().px(SIDES).py(EDGE).children(rows))
        .children([line(kit), usage]);

    row().absolute(0.0, EDGE).w_full().justify_end().pr(EDGE).child(glass::floating(view, kit))
}

fn setting(name: &str, control: El, kit: &Kit) -> El {
    row().w_full().h(ROW).gap(GAP).center_y().child(label(name, kit).w(LABEL)).child(control)
}

#[allow(clippy::too_many_arguments)]
fn select(
    app: &App,
    name: &'static str,
    options: &[&'static str],
    hints: Option<&[Option<&str>]>,
    current: &str,
    kit: &Kit,
    layer: &mut Vec<El>,
    choose: fn(&mut App, &'static str),
) -> El {
    let known: Vec<&'static str> = options.to_vec();
    let select = Select::new(name, options)
        .label(name)
        .appearance(SelectAppearance::Field)
        .width(CONTROL)
        .max_height(MENU_HEIGHT)
        .current(Some(current))
        .open(app.chat.open_select == Some(name))
        .on_toggle(move |app: &mut App| {
            app.chat.open_select = (app.chat.open_select != Some(name)).then_some(name);
        })
        .on_close(|app: &mut App| app.chat.open_select = None)
        .on_choose(move |app: &mut App, chosen: &str, _| {
            app.chat.open_select = None;

            if let Some(option) = known.iter().find(|option| **option == chosen) {
                choose(app, option);
            }
        });
    let select = hints.into_iter().fold(select, |select, hints| select.details(hints));

    select.build(kit, layer)
}

fn segments(
    name: &str,
    options: &[&str],
    selected: usize,
    kit: &Kit,
    pick: fn(&mut App, usize),
) -> El {
    SegmentedControl::new(options, Some(selected))
        .label(name)
        .width(Some(CONTROL))
        .on_pick(move |app: &mut App, index, _| pick(app, index))
        .build(kit)
}
