use rune::{El, Icon, Key, KeyEvent, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::{Kit, Menu, MenuItem, Placement, TextInput};
use rune_theme_opencode::icons;

use super::fields::project_input;
use super::form::NAME;
use super::view::HEADER;
use super::{Adding, Agents, Filter, Item, Kind, Open};
use crate::app::App;
use crate::shared::icons::SKILL;
use crate::shared::widgets::{SMALL_ICON, icon_button, line, muted, pressable_row};

const WIDTH: f32 = 280.0;
const PADDING: f32 = 8.0;
const GROUP: f32 = 32.0;
const ROW: f32 = 44.0;

pub fn item_list(agents: &Agents, kit: &Kit, menus: &mut Vec<El>) -> El {
    let header = row().w_full().h(HEADER).pl(PADDING * 2.0).pr(PADDING).center_y();
    let header = if agents.is_searching {
        header.gap(PADDING).children(search(agents, kit))
    } else {
        let title = text("Agents and skills").font(kit.ty.ui_medium).color(kit.c.text_base);

        header
            .children([title, el().grow(1.0)])
            .child(icon_button(
                "search agents",
                &icons::MAGNIFYING_GLASS,
                "Search",
                false,
                kit,
                |app: &mut App, _: &mut Tx| app.agents.is_searching = true,
            ))
            .child(filter_menu(agents, kit, menus))
    };
    let new_project = (agents.adding == Some(Adding::ToFilter))
        .then(|| el().w_full().padding(PADDING).child(project_input(agents, kit)));
    let groups = col()
        .key("agent list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(PADDING)
        .pb(PADDING)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(group(agents, Kind::Agent, "Agents", kit))
        .children(group(agents, Kind::Skill, "Skills", kit));

    col().w(WIDTH).h_full().children([header, line(kit)]).children(new_project).child(groups)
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

impl Agents {
    fn stop_searching(&mut self) {
        self.is_searching = false;
        self.query.replace_text("");
    }
}

fn filter_menu(agents: &Agents, kit: &Kit, menus: &mut Vec<El>) -> El {
    let trigger = icon_button(
        "filter agents",
        &icons::OUTLINE_SLIDERS,
        &format!("Show: {}", agents.filter.title()),
        agents.filter != Filter::All,
        kit,
        |app: &mut App, _: &mut Tx| app.agents.toggle(Open::Filter),
    );
    let option = |filter: Filter| {
        MenuItem::new(filter.title())
            .checked(agents.filter == filter)
            .on_select(move |app: &mut App| app.agents.filter = filter.clone())
    };
    let menu = Menu::new("agent filter")
        .label("Show")
        .trigger(trigger)
        .open(agents.open == Some(Open::Filter))
        .on_close(|app: &mut App| app.agents.open = None)
        .placement(Placement::BottomEnd)
        .item(option(Filter::All))
        .item(option(Filter::Personal))
        .separator();

    agents
        .projects
        .iter()
        .fold(menu, |menu, (name, _)| menu.item(option(Filter::Project(name.clone()))))
        .separator()
        .item(
            MenuItem::new("Add project")
                .icon(&icons::PLUS)
                .on_select(|app: &mut App| app.agents.adding = Some(Adding::ToFilter)),
        )
        .build(kit, menus)
}

fn group(agents: &Agents, kind: Kind, title: &str, kit: &Kit) -> Vec<El> {
    let add = icon_button(
        &format!("new {}", kind.name()),
        &icons::PLUS,
        &format!("New {}", kind.name()),
        false,
        kit,
        move |app: &mut App, tx: &mut Tx| {
            app.agents.start_draft(kind);
            tx.focus_in(NAME, "input", false);
        },
    );
    let header = row().w_full().h(GROUP).pl(PADDING).mt(PADDING).center_y().children([
        muted(title, kit),
        el().grow(1.0),
        add,
    ]);
    let draft = agents.draft.as_ref().filter(|draft| draft.kind == kind);
    let items = agents.shown(kind);
    let nothing = (items.is_empty() && draft.is_none()).then(|| {
        let is_searching = agents.is_searching && !agents.query.text.trim().is_empty();
        let words = if is_searching {
            "Nothing matches".into()
        } else {
            format!("No {} here", title.to_lowercase())
        };

        muted(words, kit).padding(PADDING)
    });
    let draft = draft.map(|draft| item_row(draft, "Not created yet".into(), agents, kit));
    let rows = items.into_iter().map(|item| {
        let details = if item.is_on { item.place() } else { format!("{} · off", item.place()) };

        item_row(item, details, agents, kit)
    });

    std::iter::once(header).chain(draft).chain(rows).chain(nothing).collect()
}

fn item_row(item: &Item, details: String, agents: &Agents, kit: &Kit) -> El {
    let id = item.id;
    let is_selected = agents.selected == id;
    let is_dim = !item.is_on || item.name.is_empty();
    let name =
        if item.name.is_empty() { format!("new-{}", item.kind.name()) } else { item.name.clone() };
    let mark = if is_selected { kit.c.icon_base } else { kit.c.icon_muted };
    let color = if is_dim { kit.c.text_muted } else { kit.c.text_base };
    let words = col()
        .grow(1.0)
        .min_w(0.0)
        .child(text(name.clone()).font(kit.ty.ui).color(color).truncate())
        .child(muted(details, kit).truncate());

    pressable_row(name, is_selected, kit)
        .key(format!("item {id}"))
        .h(ROW)
        .child(icon(kind_icon(item.kind), SMALL_ICON).color(mark).a11y_hidden())
        .child(words)
        .on_press(move |app: &mut App, _: &mut Tx| app.agents.select(id))
}

pub fn kind_icon(kind: Kind) -> &'static Icon {
    match kind {
        Kind::Agent => &icons::CUBE,
        Kind::Skill => &SKILL,
    }
}
