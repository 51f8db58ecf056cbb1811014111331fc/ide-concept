use rune::{El, row};
use rune_kit::{Kit, SegmentedControl, Select, SelectAppearance};

use super::parts::{COLUMN_GAP, field, section};
use crate::app::App;
use crate::features::agents::{Agents, Item, OpenMenu};
use crate::shared::run_options::MODELS;

const ACCESS: [&str; 3] = ["Ask first", "Allow", "Never"];
const THINKING: [&str; 4] = ["Auto", "Low", "Medium", "High"];

struct Choice {
    title: &'static str,
    menu: OpenMenu,
    options: &'static [&'static str],
    current: usize,
    pick: fn(&mut Item, usize),
}

pub fn model(agents: &Agents, item: &Item, kit: &Kit, menus: &mut Vec<El>) -> El {
    let profile = &item.profile;
    let model = Choice {
        title: "Model",
        menu: OpenMenu::Model,
        options: &MODELS,
        current: profile.model,
        pick: |item, index| item.profile.model = index,
    };
    let can_edit = Choice {
        title: "Can change files",
        menu: OpenMenu::CanEdit,
        options: &ACCESS,
        current: profile.can_edit,
        pick: |item, index| item.profile.can_edit = index,
    };
    let can_run = Choice {
        title: "Can run commands",
        menu: OpenMenu::CanRun,
        options: &ACCESS,
        current: profile.can_run,
        pick: |item, index| item.profile.can_run = index,
    };
    let rows = [
        pair(select(agents, model, kit, menus), thinking(profile.thinking, kit)),
        pair(select(agents, can_edit, kit, menus), select(agents, can_run, kit, menus)),
    ];

    section("Model", "Which model runs it and what it may do without asking", rows, kit)
}

fn pair(left: El, right: El) -> El {
    row().w_full().gap(COLUMN_GAP).items_start().children([left, right])
}

fn thinking(current: usize, kit: &Kit) -> El {
    let control = SegmentedControl::new(&THINKING, Some(current))
        .label("Thinking")
        .fit()
        .on_pick(|app: &mut App, index, _| {
            app.agents.change(|item| item.profile.thinking = index);
        })
        .build(kit);

    field("Thinking", control, kit)
}

fn select(agents: &Agents, choice: Choice, kit: &Kit, menus: &mut Vec<El>) -> El {
    let Choice { title, menu, options, current, pick } = choice;
    let control = Select::new(title, options)
        .label(title)
        .appearance(SelectAppearance::Field)
        .fill()
        .current(Some(options[current]))
        .open(agents.open == Some(menu))
        .on_toggle(move |app: &mut App| app.agents.toggle(menu))
        .on_close(|app: &mut App| app.agents.open = None)
        .on_choose(move |app: &mut App, chosen: &str, _| {
            app.agents.open = None;

            if let Some(index) = options.iter().position(|option| *option == chosen) {
                app.agents.change(|item| pick(item, index));
            }
        })
        .build(kit, menus);

    field(title, control, kit)
}
