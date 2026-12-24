use rune::{Cx, El, Tx, col, el, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Dialog, Kit, Menu, MenuItem, Placement, Switch,
};
use rune_theme_opencode::icons;

use super::form::item_form;
use super::list::item_list;
use super::{Agents, Item, Kind, OpenMenu};
use crate::app::App;
use crate::shared::widgets::{SMALL_ICON, icon_button, line, muted, small_divider, small_icon};

const SIZE: [f32; 2] = [1040.0, 720.0];
const WINDOW_GAP: f32 = 48.0;
const SIDES: f32 = 24.0;
const GAP: f32 = 8.0;
pub const HEADER: f32 = 48.0;

pub fn agents_dialog(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) {
    let agents = &app.agents;

    if !agents.is_open {
        return;
    }

    let (window_width, window_height) = cx.window_size();
    let mut menus = vec![];
    let list = item_list(agents, kit, &mut menus);
    let border = el().w(1.0).h_full().fill(kit.c.border_muted).a11y_hidden();
    let page = match agents.current() {
        Some(item) => item_page(agents, item, kit, &mut menus),
        None => empty_page(kit),
    };
    let page = col().grow(1.0).min_w(0.0).h_full().children(page);

    Dialog::new("agents", "Agents and skills")
        .open(true)
        .header(false)
        .body_padded(false)
        .body_scrollable(false)
        .width(SIZE[0].min(window_width - WINDOW_GAP))
        .height(SIZE[1].min(window_height - WINDOW_GAP))
        .child(row().w_full().h_full().children([list, border, page]))
        .on_close(|app: &mut App| app.agents.is_open = false)
        .build(kit, layer);
    layer.extend(menus);
}

fn item_page(agents: &Agents, item: &Item, kit: &Kit, menus: &mut Vec<El>) -> [El; 3] {
    let actions = if agents.is_draft() {
        draft_actions(agents, item.kind, kit)
    } else {
        saved_actions(agents, item, kit, menus)
    };
    let header =
        header(title(item, kit).into_iter().chain(actions).chain([small_divider(kit)]), kit);

    [header, line(kit), item_form(agents, item, kit, menus)]
}

fn empty_page(kit: &Kit) -> [El; 3] {
    let note = text("Pick an agent or skill, or make a new one.")
        .font(kit.ty.ui)
        .color(kit.c.text_muted)
        .padding(SIDES);

    [header([el().grow(1.0)], kit), line(kit), note]
}

fn header(content: impl IntoIterator<Item = El>, kit: &Kit) -> El {
    let close = icon_button(
        "close agents",
        &icons::XMARK_SMALL,
        "Close",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.agents.is_open = false,
    );

    row().w_full().h(HEADER).pl(SIDES).pr(GAP).gap(GAP).center_y().children(content).child(close)
}

fn title(item: &Item, kit: &Kit) -> [El; 2] {
    let name =
        if item.name.is_empty() { format!("New {}", item.kind.name()) } else { item.name.clone() };
    let mark = icon(item.kind.icon(), SMALL_ICON).color(kit.c.icon_base).a11y_hidden();
    let name = text(name).font(kit.ty.ui_medium).color(kit.c.text_base).truncate();

    [mark, name.grow(1.0).min_w(0.0)]
}

fn draft_actions(agents: &Agents, kind: Kind, kit: &Kit) -> Vec<El> {
    let discard = Button::new("Discard")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.agents.remove_current())
        .build(kit);
    let create = Button::new(format!("Create {}", kind.name()))
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::Small)
        .disabled(!agents.can_create())
        .on_press(|app: &mut App, _: &mut Tx| app.agents.create())
        .build(kit);

    vec![discard, create]
}

fn saved_actions(agents: &Agents, item: &Item, kit: &Kit, menus: &mut Vec<El>) -> Vec<El> {
    let saved = [small_icon(&icons::CHECK_SMALL, kit), muted("Saved", kit)];
    let switch = (item.kind == Kind::Agent).then(|| use_switch(item, kit));

    saved.into_iter().chain(switch).chain([more_menu(agents, item.kind, kit, menus)]).collect()
}

fn use_switch(item: &Item, kit: &Kit) -> El {
    Switch::new(item.is_on)
        .label(format!("Use {}", item.name))
        .hide_label()
        .on_toggle(|app: &mut App| app.agents.change(|item| item.is_on = !item.is_on))
        .build(kit)
}

fn more_menu(agents: &Agents, kind: Kind, kit: &Kit, menus: &mut Vec<El>) -> El {
    let trigger = icon_button(
        "more",
        &icons::OUTLINE_DOTS,
        "More",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.agents.toggle(OpenMenu::More),
    );

    Menu::new("agent actions")
        .label("More")
        .trigger(trigger)
        .open(agents.open == Some(OpenMenu::More))
        .on_close(|app: &mut App| app.agents.open = None)
        .placement(Placement::BottomEnd)
        .item(
            MenuItem::new(format!("Delete {}", kind.name()))
                .icon(&icons::TRASH)
                .danger(true)
                .on_select(|app: &mut App| app.agents.remove_current()),
        )
        .build(kit, menus)
}
