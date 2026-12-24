mod toolbar;

use rune::{El, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use super::form::{NAME, project_input};
use super::projects::Adding;
use super::{Agents, Item, Kind};
use crate::app::App;
use crate::shared::rows::pressable_row;
use crate::shared::widgets::{SMALL_ICON, icon_button, line, muted};
use toolbar::toolbar;

const WIDTH: f32 = 280.0;
const PADDING: f32 = 8.0;
const GROUP: f32 = 32.0;
const ROW: f32 = 44.0;

pub fn item_list(agents: &Agents, kit: &Kit, menus: &mut Vec<El>) -> El {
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

    col()
        .w(WIDTH)
        .h_full()
        .children([toolbar(agents, kit, menus), line(kit)])
        .children(new_project)
        .child(groups)
}

fn group(agents: &Agents, kind: Kind, title: &str, kit: &Kit) -> Vec<El> {
    let draft = agents.draft.as_ref().filter(|draft| draft.kind == kind);
    let items = agents.shown(kind);
    let nothing = (items.is_empty() && draft.is_none()).then(|| nothing_here(agents, title, kit));
    let draft = draft.map(|draft| item_row(draft, "Not created yet".into(), agents, kit));
    let rows = items.into_iter().map(|item| {
        let details = if item.is_on { item.place() } else { format!("{} · off", item.place()) };

        item_row(item, details, agents, kit)
    });

    std::iter::once(group_header(kind, title, kit))
        .chain(draft)
        .chain(rows)
        .chain(nothing)
        .collect()
}

fn group_header(kind: Kind, title: &str, kit: &Kit) -> El {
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

    row().w_full().h(GROUP).pl(PADDING).mt(PADDING).center_y().children([
        muted(title, kit),
        el().grow(1.0),
        add,
    ])
}

fn nothing_here(agents: &Agents, title: &str, kit: &Kit) -> El {
    let is_searching = agents.is_searching && !agents.query.text.trim().is_empty();
    let words = if is_searching {
        "Nothing matches".into()
    } else {
        format!("No {} here", title.to_lowercase())
    };

    muted(words, kit).padding(PADDING)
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
        .child(icon(item.kind.icon(), SMALL_ICON).color(mark).a11y_hidden())
        .child(words)
        .on_press(move |app: &mut App, _: &mut Tx| app.agents.select(id))
}
