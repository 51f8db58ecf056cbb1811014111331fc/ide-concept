use rune::El;
use rune_kit::{FileNode, Kit, Tree, TreeStyle};
use rune_theme_opencode::tree_icons;

use super::MenuTarget;
use crate::app::App;
use crate::project::{Activity, activity_badge, activity_of};
use crate::shared::colors::{added, modified};
use crate::shared::icons;

const ROW_HEIGHT: f32 = 26.0;
const INDENT: f32 = 18.0;
const ROW_GAP: f32 = 6.0;
const LABEL_FADE: f32 = 16.0;

pub fn file_tree(app: &App, kit: &Kit) -> El {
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
