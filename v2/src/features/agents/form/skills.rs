use rune::{El, Tx, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Menu, MenuItem, Placement};

use super::parts::section;
use crate::app::App;
use crate::features::agents::{Agents, Item, OpenMenu};
use crate::shared::icons;
use crate::shared::widgets::{SMALL_ICON, icon_button};

const GAP: f32 = 6.0;
const CHIP: f32 = 26.0;

pub fn skills(agents: &Agents, item: &Item, kit: &Kit, menus: &mut Vec<El>) -> El {
    let used = &item.profile.skills;
    let rest: Vec<_> = agents.skills().filter(|skill| !used.contains(&skill.name)).collect();
    let add = (!rest.is_empty()).then(|| add_skill(agents, &rest, kit, menus));
    let chips = row()
        .w_full()
        .flex_wrap()
        .gap(GAP)
        .center_y()
        .children(used.iter().map(|name| skill_chip(name, kit)))
        .children(add);

    section("Skills", "Loaded every time this agent runs", [chips], kit)
}

fn skill_chip(name: &str, kit: &Kit) -> El {
    let skill = name.to_owned();
    let remove = icon_button(
        "remove",
        &icons::CLOSE,
        &format!("Remove {name}"),
        false,
        kit,
        move |app: &mut App, _: &mut Tx| {
            app.agents.change(|item| item.profile.skills.retain(|other| *other != skill));
        },
    );

    row()
        .key(name.to_owned())
        .h(CHIP)
        .pl(GAP)
        .gap(GAP)
        .center_y()
        .radius(kit.radius.md)
        .fill(kit.c.layer_02)
        .child(icon(&icons::SKILL, SMALL_ICON).color(kit.c.icon_muted).a11y_hidden())
        .child(text(name.to_owned()).font(kit.ty.ui).color(kit.c.text_base).nowrap())
        .child(remove)
}

fn add_skill(agents: &Agents, rest: &[&Item], kit: &Kit, menus: &mut Vec<El>) -> El {
    let trigger = Button::new("Add skill")
        .icon(&icons::PLUS)
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.agents.toggle(OpenMenu::AddSkill))
        .build(kit);
    let menu = Menu::new("add skill")
        .label("Add skill")
        .trigger(trigger)
        .open(agents.open == Some(OpenMenu::AddSkill))
        .on_close(|app: &mut App| app.agents.open = None)
        .placement(Placement::BottomStart);

    rest.iter()
        .fold(menu, |menu, skill| {
            let name = skill.name.clone();

            menu.item(MenuItem::new(name.clone()).icon(&icons::SKILL).on_select(
                move |app: &mut App| {
                    let name = name.clone();
                    app.agents.change(|item| item.profile.skills.push(name));
                },
            ))
        })
        .build(kit, menus)
}
