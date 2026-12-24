use rune::{El, Tx, col, el, row, text};
use rune_kit::{Kit, Progress};
use rune_theme_opencode::icons;

use crate::app::{App, ModelStatus};
use crate::shared::controls::{Dropdown, Segments};
use crate::shared::glass;
use crate::shared::run_options::{AGENTS, MODELS, PERMISSIONS, REASONING};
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
    let rows = [
        setting("Model", model(app, kit, layer), kit),
        setting("Reasoning", reasoning(app, kit, layer), kit),
        setting("Agent", agent(app, kit), kit),
        setting("Permissions", permissions(app, kit, layer), kit),
    ];
    let view = col()
        .key("session settings card")
        .w(WIDTH)
        .radius(kit.radius.lg)
        .role("group")
        .label("Session settings")
        .children([header(kit), line(kit)])
        .child(col().w_full().px(SIDES).py(EDGE).children(rows))
        .children([line(kit), usage(kit)]);

    row().absolute(0.0, EDGE).w_full().justify_end().pr(EDGE).child(glass::floating(view, kit))
}

fn header(kit: &Kit) -> El {
    let close = icon_button(
        "close session settings",
        &icons::XMARK_SMALL,
        "Close session settings",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.chat.shows_settings = false,
    );

    row()
        .w_full()
        .h(HEADER)
        .pl(SIDES)
        .pr(EDGE)
        .center_y()
        .child(text("Session").font(kit.ty.ui_medium).color(kit.c.text_base))
        .child(el().grow(1.0))
        .child(close)
}

fn setting(name: &str, control: El, kit: &Kit) -> El {
    row().w_full().h(ROW).gap(GAP).center_y().child(label(name, kit).w(LABEL)).child(control)
}

fn model(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    Dropdown {
        name: "Model",
        options: &MODELS,
        hints: &[],
        selected: app.chat.options.model,
        width: CONTROL,
        max_height: Some(MENU_HEIGHT),
        pick: |app, index| {
            app.chat.options.model = index;
            app.model_status = ModelStatus::Ready;
        },
    }
    .build(app, kit, layer)
}

fn reasoning(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    Dropdown {
        name: "Reasoning",
        options: &REASONING,
        hints: &[],
        selected: app.chat.options.reasoning,
        width: CONTROL,
        max_height: Some(MENU_HEIGHT),
        pick: |app, index| app.chat.options.reasoning = index,
    }
    .build(app, kit, layer)
}

fn agent(app: &App, kit: &Kit) -> El {
    let selected = app.chat.options.agent;
    let (_, hint) = AGENTS[selected];

    Segments {
        name: "Agent",
        options: &AGENTS.map(|(name, _)| name),
        selected,
        width: Some(CONTROL),
        pick: |app, index| app.chat.options.agent = index,
    }
    .build(kit)
    .help(hint)
}

fn permissions(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    Dropdown {
        name: "Permissions",
        options: &PERMISSIONS.map(|(name, _)| name),
        hints: &PERMISSIONS.map(|(_, hint)| hint),
        selected: app.chat.options.permissions,
        width: CONTROL,
        max_height: Some(MENU_HEIGHT),
        pick: |app, index| app.chat.options.permissions = index,
    }
    .build(app, kit, layer)
}

fn usage(kit: &Kit) -> El {
    row()
        .w_full()
        .h(FOOTER)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(label(format!("Context {CONTEXT_USED}%"), kit).font(kit.ty.small))
        .child(el().grow(1.0).child(Progress::new(Some(CONTEXT_USED / 100.0)).build(kit)))
        .child(muted("$0.28 of $50", kit))
}
