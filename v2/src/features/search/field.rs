use rune::{El, Key, KeyEvent, Tx, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Menu, MenuItem, Placement, TextInput};
use rune_theme_opencode::icons;

use super::results::results;
use super::target::go_to;
use super::{OpenMenu, Scope};
use crate::app::App;
use crate::shared::widgets::small_icon;

const HEIGHT: f32 = 48.0;
const SIDES: f32 = 12.0;
const GAP: f32 = 8.0;

pub fn field(app: &App, kit: &Kit, menus: &mut Vec<El>) -> El {
    row()
        .w_full()
        .h(HEIGHT)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .children([input(app, kit), scope_menu(app, kit, menus)])
}

fn input(app: &App, kit: &Kit) -> El {
    let hint = match app.search.scope {
        Scope::All => "Search files, code, sessions and commands".to_owned(),
        scope => format!("Search {}", scope.title().to_lowercase()),
    };

    TextInput::new(&app.search.query)
        .label("Search")
        .placeholder(hint)
        .plain()
        .large()
        .leading_icon(&icons::MAGNIFYING_GLASS)
        .width(None)
        .autofocus()
        .on_edit(|app: &mut App| &mut app.search.query)
        .on_change(|app: &mut App, _: &mut Tx| app.search.selected = 0)
        .on_key(move_selection)
        .on_submit(|app: &mut App, _: &mut Tx| {
            if let Some(found) = results(app).get(app.search.selected) {
                go_to(app, &found.target);
            }
        })
        .build(kit)
        .grow(1.0)
        .min_w(0.0)
}

fn scope_menu(app: &App, kit: &Kit, menus: &mut Vec<El>) -> El {
    let scope = app.search.scope;
    let trigger = Button::new(scope.title())
        .trailing(small_icon(&icons::CHEVRON_DOWN, kit))
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.search.toggle(OpenMenu::Scope))
        .build(kit);
    let menu = Menu::new("search scope")
        .label("Where to search")
        .trigger(trigger)
        .open(app.search.menu == Some(OpenMenu::Scope))
        .on_close(|app: &mut App| app.search.menu = None)
        .placement(Placement::BottomEnd);
    let option = |choice: Scope| {
        MenuItem::new(choice.title()).checked(choice == scope).on_select(move |app: &mut App| {
            app.search.scope = choice;
            app.search.selected = 0;
        })
    };

    Scope::ALL.into_iter().fold(menu, |menu, choice| menu.item(option(choice))).build(kit, menus)
}

fn move_selection(app: &mut App, event: &KeyEvent, tx: &mut Tx) -> bool {
    let last = results(app).len().saturating_sub(1);

    match event.key {
        Key::Down => app.search.selected = (app.search.selected + 1).min(last),
        Key::Up => app.search.selected = app.search.selected.saturating_sub(1),
        _ => return false,
    }

    tx.scroll_into_view(format!("found {}", app.search.selected));
    true
}
