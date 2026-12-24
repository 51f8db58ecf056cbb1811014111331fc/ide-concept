use rune::{El, Icon, Tx, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Menu, MenuItem, Placement};
use rune_theme_opencode::icons;

use super::{GROUP_HEIGHT, GROUP_PADDING};
use crate::app::{App, Connection, Popup};
use crate::features::editor::data::PROJECT;
use crate::features::git::{BRANCH, changes_button, no_git_button};
use crate::shared::glass;
use crate::shared::widgets::{icon_button, muted, small_divider, small_icon};

const GAP: f32 = 2.0;
const MENU_WIDTH: f32 = 256.0;

pub fn project_bar(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let slash = text("/").font(kit.ty.ui).color(kit.c.text_faint).a11y_hidden();
    let starting = (app.connection == Connection::Starting)
        .then(|| muted("Starting OpenCode…", kit).role("status").pr(GROUP_PADDING));
    let search = icon_button(
        "search",
        &icons::MAGNIFYING_GLASS,
        "Search",
        app.search.is_open,
        kit,
        |app: &mut App, _: &mut Tx| app.open_search(),
    );
    let git = if app.has_git {
        vec![worktrees(app, kit, layer), changes_button(app, kit, layer)]
    } else {
        vec![no_git_button(app, kit, layer)]
    };

    let bar = row()
        .h(GROUP_HEIGHT)
        .px(GROUP_PADDING)
        .gap(GAP)
        .center_y()
        .child(projects(app, kit, layer))
        .children(starting)
        .child(slash)
        .children(git)
        .children([small_divider(kit), search]);

    glass::bar_group(bar, kit)
}

fn projects(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    menu(app, Popup::Projects, PROJECT, &icons::FOLDER, kit)
        .group_label("Projects")
        .item(MenuItem::new(PROJECT).shortcut("~/code").checked(true))
        .item(MenuItem::new("weather-app").shortcut("~/code").checked(false))
        .item(MenuItem::new("portfolio").shortcut("devbox").checked(false))
        .separator()
        .item(MenuItem::new("Open folder").icon(&icons::FOLDER))
        .item(MenuItem::new("Clone from GitHub").icon(&icons::GITHUB))
        .build(kit, layer)
}

fn worktrees(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    menu(app, Popup::Worktrees, BRANCH, &icons::BRANCH, kit)
        .group_label("Worktrees")
        .item(MenuItem::new(BRANCH).shortcut("this").checked(true))
        .item(MenuItem::new("main").checked(false))
        .separator()
        .item(MenuItem::new("New worktree").icon(&icons::PLUS))
        .item(MenuItem::new("Worktree from pull request").icon(&icons::BRANCH_OUT))
        .build(kit, layer)
}

fn menu(app: &App, popup: Popup, title: &str, image: &'static Icon, kit: &Kit) -> Menu {
    let is_open = app.popup == Some(popup);
    let trigger = Button::new(title)
        .icon(image)
        .trailing(small_icon(&icons::CHEVRON_DOWN, kit))
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .expanded(is_open)
        .on_press(move |app: &mut App, _: &mut Tx| app.toggle_popup(popup))
        .build(kit);

    Menu::new(title)
        .label(title)
        .trigger(trigger)
        .open(is_open)
        .on_close(move |app: &mut App| app.close_popup(popup))
        .placement(Placement::BottomStart)
        .min_width(MENU_WIDTH)
}
