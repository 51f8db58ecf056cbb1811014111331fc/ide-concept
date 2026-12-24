use rune::{El, Tx, col, el, row};
use rune_kit::{FileNode, Kit, Tree, TreeStyle};
use rune_theme_opencode::{icons, tree_icons};

use super::MenuTarget;
use super::menu::tree_menu;
use super::quick_open::quick_open;
use crate::app::{App, BAR_HEIGHT, Connection};
use crate::features::activity::{Activity, activity_badge, activity_of};
use crate::shared::colors::{added, modified};
use crate::shared::icons::{FOLD_ALL, UNFOLD_ALL};
use crate::shared::widgets::{icon_button, line};

const SIDES: f32 = 8.0;
const GAP: f32 = 2.0;
const TREE_EDGE: f32 = 6.0;
const ROW_HEIGHT: f32 = 26.0;
const INDENT: f32 = 18.0;
const ROW_GAP: f32 = 6.0;
const LABEL_FADE: f32 = 16.0;
const LOADING_ROW: f32 = 9.0;
const LOADING_GAP: f32 = 14.0;
const LOADING_ROWS: [(f32, f32); 9] = [
    (0.6, 0.0),
    (0.44, 0.0),
    (0.7, 14.0),
    (0.52, 14.0),
    (0.7, 28.0),
    (0.64, 28.0),
    (0.48, 14.0),
    (0.58, 0.0),
    (0.4, 0.0),
];

pub fn explorer_panel(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let files = if app.connection == Connection::Starting {
        loading(kit)
    } else {
        tree_menu(app, kit, layer);
        file_tree(app, kit).padding(TREE_EDGE)
    };

    col()
        .w_full()
        .h_full()
        .child(header(app, kit, layer))
        .child(line(kit))
        .child(files.grow(1.0).min_h(0.0))
}

fn header(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let hide = icon_button(
        "hide tree",
        &icons::SIDEBAR,
        "Hide project tree",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.explorer.is_open = false,
    );
    let fold = if app.explorer.has_open_folder() {
        icon_button("fold", &FOLD_ALL, "Collapse all", false, kit, |app: &mut App, _: &mut Tx| {
            app.explorer.tree.collapse_all();
        })
    } else {
        icon_button("fold", &UNFOLD_ALL, "Expand all", false, kit, |app: &mut App, _: &mut Tx| {
            app.explorer.tree.expand_all();
        })
    };

    row()
        .w_full()
        .h(BAR_HEIGHT)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(quick_open(app, kit, layer).grow(1.0).min_w(0.0))
        .children([hide, fold])
}

fn file_tree(app: &App, kit: &Kit) -> El {
    let (new, changed) = (added(kit), modified(kit));
    let row_kit = kit.clone();

    Tree::new(
        |app: &App| &app.explorer.tree,
        |app: &mut App| &mut app.explorer.tree,
        FileNode::label,
    )
    .name("Project files")
    .style(tree_style(kit))
    .row(move |file, row| {
        let item = tree_icons::item(&file.name, &file.path, file.dir, row.selected, row_kit.dark);

        let item = match activity_of(&file.path) {
            Some(Activity::Changed { is_new, .. }) => {
                item.label_color(if is_new { new } else { changed })
            }
            _ => item,
        };

        match activity_badge(&file.path, &row_kit) {
            Some(badge) => item.trailing(badge),
            None => item,
        }
    })
    .open_on_click(true)
    .on_open(|app: &mut App, path, _| app.open_file(path))
    .on_menu(|app: &mut App, path, point, _| {
        app.explorer.menu =
            Some(MenuTarget { path: Some(path.to_owned()), at: [point.x, point.y] });
    })
    .on_background_menu(|app: &mut App, point, _| {
        app.explorer.menu = Some(MenuTarget { path: None, at: [point.x, point.y] });
    })
    .build(app, kit)
}

fn tree_style(kit: &Kit) -> TreeStyle {
    let mut style = TreeStyle::from_kit(kit)
        .gap(ROW_GAP)
        .radius(kit.radius.md)
        .label(kit.ty.ui_medium, kit.c.text_muted, kit.c.text_base)
        .fade_long_labels(LABEL_FADE)
        .chevron_only_folders(true)
        .chevron(&icons::CHEVRON_DOWN);
    style.row_height = ROW_HEIGHT;
    style.indent = INDENT;
    style.guide = kit.c.border_base;
    style.selected = kit.c.layer_03;

    style
}

fn loading(kit: &Kit) -> El {
    let rows = LOADING_ROWS.map(|(width, indent)| {
        el().w_frac(width).h(LOADING_ROW).ml(indent).radius(kit.radius.sm).fill(kit.c.layer_02)
    });

    col()
        .w_full()
        .gap(LOADING_GAP)
        .padding(LOADING_GAP)
        .label("Loading project files")
        .busy(true)
        .children(rows)
}
