use rune::{Cx, El, Tx, col, row};
use rune_kit::Kit;

use super::loading::loading;
use super::menu::tree_menu;
use super::quick_open::quick_open;
use super::tree::file_tree;
use crate::app::{App, Connection};
use crate::shared::icons;
use crate::shared::sizes::PANEL_BAR;
use crate::shared::widgets::{icon_button, line};

const SIDES: f32 = 8.0;
const GAP: f32 = 2.0;
const TREE_EDGE: f32 = 6.0;

pub fn explorer_panel(
    app: &App,
    cx: &mut Cx<App>,
    openness: f32,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let files = if app.connection == Connection::Starting {
        loading(kit)
    } else {
        tree_menu(app, kit, layer);
        file_tree(app, kit).padding(TREE_EDGE)
    };

    col()
        .w_full()
        .h_full()
        .child(header(app, cx, openness, kit, layer))
        .child(line(kit))
        .child(files.grow(1.0).min_h(0.0))
}

fn header(app: &App, cx: &mut Cx<App>, openness: f32, kit: &Kit, layer: &mut Vec<El>) -> El {
    let hide = icon_button(
        "hide tree",
        &icons::SIDEBAR,
        "Hide project tree",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.explorer.is_open = false,
    );
    let fold = if app.explorer.has_open_folder() {
        icon_button(
            "fold",
            &icons::FOLD_ALL,
            "Collapse all",
            false,
            kit,
            |app: &mut App, _: &mut Tx| {
                app.explorer.tree.collapse_all();
            },
        )
    } else {
        icon_button(
            "fold",
            &icons::UNFOLD_ALL,
            "Expand all",
            false,
            kit,
            |app: &mut App, _: &mut Tx| {
                app.explorer.tree.expand_all();
            },
        )
    };

    row()
        .w_full()
        .h(PANEL_BAR)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(quick_open(app, cx, openness, kit, layer).grow(1.0).min_w(0.0))
        .children([hide, fold])
}
