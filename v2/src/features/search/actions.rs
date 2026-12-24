use rune::{El, Icon, Tx};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Menu, MenuItem, Placement};
use rune_theme_opencode::icons;

use super::OpenMenu;
use super::results::Found;
use super::target::go_to;
use crate::app::{App, Layout};
use crate::shared::widgets::small_icon;

pub fn actions(app: &App, found: &Found, kit: &Kit, menus: &mut Vec<El>) -> El {
    let trigger = Button::new("Actions")
        .trailing(small_icon(&icons::OUTLINE_DOTS, kit))
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.search.toggle(OpenMenu::Actions))
        .build(kit);
    let target = found.target.clone();
    let menu = Menu::new("search actions")
        .trigger(trigger)
        .open(app.search.menu == Some(OpenMenu::Actions))
        .on_close(|app: &mut App| app.search.menu = None)
        .placement(Placement::TopEnd)
        .group_label(found.title.clone())
        .item(action(found.target.verb(), &icons::ENTER, move |app, _| go_to(app, &target)));
    let file_actions = found.target.path().into_iter().flat_map(file_actions);

    file_actions.fold(menu, |menu, action| menu.item(action)).build(kit, menus)
}

fn file_actions(path: &'static str) -> [MenuItem; 4] {
    [
        action("Open beside chat", &icons::SPLIT, move |app, _| {
            app.set_layout(Layout::Split);
            app.search.is_open = false;
            app.open_file(path);
        }),
        action("Ask the agent about this", &icons::COMMENT, |app, _| {
            app.search.is_open = false;
        }),
        action("Reveal in Files", &icons::FILETREE, move |app, _| {
            app.search.is_open = false;
            app.explorer.is_open = true;
            app.explorer.reveal(path);
            app.show_files();
        }),
        action("Copy path", &icons::COPY, move |app, tx| {
            app.search.is_open = false;
            tx.copy(path);
        }),
    ]
}

fn action(
    title: &str,
    image: &'static Icon,
    run: impl Fn(&mut App, &mut Tx) + 'static,
) -> MenuItem {
    MenuItem::new(title).icon(image).on_select_tx(run)
}
