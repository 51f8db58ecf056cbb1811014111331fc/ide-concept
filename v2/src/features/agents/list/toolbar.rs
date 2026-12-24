use rune::{El, Key, KeyEvent, Tx, el, row, text};
use rune_kit::{Kit, Menu, MenuItem, Placement, TextInput};
use rune_theme_opencode::icons;

use crate::app::App;
use crate::features::agents::dialog::HEADER;
use crate::features::agents::projects::{Adding, Filter};
use crate::features::agents::{Agents, OpenMenu};
use crate::shared::widgets::icon_button;

const PADDING: f32 = 8.0;

pub fn toolbar(agents: &Agents, kit: &Kit, menus: &mut Vec<El>) -> El {
    let bar = row().w_full().h(HEADER).pl(PADDING * 2.0).pr(PADDING).center_y();

    if agents.is_searching {
        return bar.gap(PADDING).children(search(agents, kit));
    }

    let title = text("Agents and skills").font(kit.ty.ui_medium).color(kit.c.text_base);
    let search = icon_button(
        "search agents",
        &icons::MAGNIFYING_GLASS,
        "Search",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.agents.is_searching = true,
    );

    bar.children([title, el().grow(1.0), search, filter_menu(agents, kit, menus)])
}

fn search(agents: &Agents, kit: &Kit) -> [El; 2] {
    let input = TextInput::new(&agents.query)
        .label("Search agents and skills")
        .placeholder("Search")
        .leading_icon(&icons::MAGNIFYING_GLASS)
        .width(None)
        .autofocus()
        .on_edit(|app: &mut App| &mut app.agents.query)
        .on_key(|app: &mut App, event: &KeyEvent, _: &mut Tx| {
            let is_escape = event.key == Key::Escape;

            if is_escape {
                app.agents.stop_searching();
            }

            is_escape
        })
        .build(kit)
        .grow(1.0)
        .min_w(0.0);
    let close = icon_button(
        "close search",
        &icons::XMARK_SMALL,
        "Close search",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.agents.stop_searching(),
    );

    [input, close]
}

fn filter_menu(agents: &Agents, kit: &Kit, menus: &mut Vec<El>) -> El {
    let trigger = icon_button(
        "filter agents",
        &icons::OUTLINE_SLIDERS,
        &format!("Show: {}", agents.filter.title()),
        agents.filter != Filter::All,
        kit,
        |app: &mut App, _: &mut Tx| app.agents.toggle(OpenMenu::Filter),
    );
    let option = |filter: Filter| {
        MenuItem::new(filter.title())
            .checked(agents.filter == filter)
            .on_select(move |app: &mut App| app.agents.filter = filter.clone())
    };
    let menu = Menu::new("agent filter")
        .label("Show")
        .trigger(trigger)
        .open(agents.open == Some(OpenMenu::Filter))
        .on_close(|app: &mut App| app.agents.open = None)
        .placement(Placement::BottomEnd)
        .item(option(Filter::All))
        .item(option(Filter::Personal))
        .separator();

    agents
        .projects
        .iter()
        .fold(menu, |menu, project| menu.item(option(Filter::Project(project.name.clone()))))
        .separator()
        .item(
            MenuItem::new("Add project")
                .icon(&icons::PLUS)
                .on_select(|app: &mut App| app.agents.adding = Some(Adding::ToFilter)),
        )
        .build(kit, menus)
}
