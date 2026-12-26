mod layout_switch;
mod project_bar;

use rune::{El, Tx, row};
use rune_kit::Kit;

use crate::app::{App, Screen};
use crate::shared::glass;
use crate::shared::icons;
use crate::shared::sizes::TITLE_BAR;
use crate::shared::widgets::icon_button;
use layout_switch::layout_switch;
use project_bar::project_bar;

const WINDOW_BUTTONS: f32 = 90.0;
const SIDES: f32 = 8.0;
const GAP: f32 = 4.0;
const GROUP_HEIGHT: f32 = 30.0;
const GROUP_PADDING: f32 = 3.0;
const TOOL_GAP: f32 = 2.0;

pub fn title_bar(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let bar = row().w_full().h(TITLE_BAR).px(SIDES).center_y().window_drag();

    if app.screen == Screen::Start {
        return bar;
    }

    let side = || row().flex_basis(0.0).grow(1.0).min_w(0.0).gap(GAP).center_y();
    let left = side().pl(WINDOW_BUTTONS - SIDES).child(layout_switch(app, kit));
    let right = side().justify_end().child(tools(app, kit));

    let middle = row().gap(GAP).children([project_bar(app, kit, layer), search(app, kit)]);

    bar.children([left, middle, right])
}

fn search(app: &App, kit: &Kit) -> El {
    let button = icon_button(
        "search",
        &icons::SEARCH,
        "Search",
        app.search.is_open,
        kit,
        |app: &mut App, _: &mut Tx| app.open_search(),
    );

    glass::bar_group(row().h(GROUP_HEIGHT).px(GROUP_PADDING).center_y().child(button), kit)
}

fn tools(app: &App, kit: &Kit) -> El {
    let terminal = icon_button(
        "terminal",
        &icons::TERMINAL,
        "Terminal",
        app.terminal.is_open,
        kit,
        |app: &mut App, tx: &mut Tx| app.toggle_terminal(tx),
    );
    let agents = icon_button(
        "agents",
        &icons::AGENT,
        "Agents and skills",
        app.agents.is_open,
        kit,
        |app: &mut App, _: &mut Tx| app.agents.is_open = !app.agents.is_open,
    );
    let settings = icon_button(
        "settings",
        &icons::GEAR,
        "Settings",
        app.settings.is_open,
        kit,
        |app: &mut App, _: &mut Tx| app.settings.is_open = !app.settings.is_open,
    );
    let tools = row()
        .h(GROUP_HEIGHT)
        .px(GROUP_PADDING)
        .gap(TOOL_GAP)
        .center_y()
        .children([terminal, agents, settings]);

    glass::bar_group(tools, kit)
}
