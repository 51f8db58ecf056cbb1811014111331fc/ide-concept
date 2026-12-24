use rune::El;
use rune_kit::{Kit, Menu, MenuItem};
use rune_theme_opencode::icons;

use crate::app::App;

pub fn tree_menu(app: &App, kit: &Kit, layer: &mut Vec<El>) {
    let Some(target) = &app.explorer.menu else { return };
    let is_folder = target.path.as_ref().is_none_or(|path| app.explorer.tree.is_branch(path));
    let mut menu = Menu::new("tree menu")
        .label("File actions")
        .at(target.at[0], target.at[1])
        .open(true)
        .on_close(|app: &mut App| app.explorer.menu = None);

    if is_folder {
        menu = menu
            .item(MenuItem::new("New file").icon(&icons::FILE_DOCUMENT))
            .item(MenuItem::new("New folder").icon(&icons::FOLDER_ADD_LEFT));
    }

    if is_folder && target.path.is_some() {
        menu = menu.separator();
    }

    if target.path.is_some() {
        menu = menu
            .item(MenuItem::new("Rename").icon(&icons::PENCIL_LINE))
            .item(MenuItem::new("Delete").icon(&icons::TRASH).danger(true));
    }

    menu.build_overlay(kit, layer);
}
