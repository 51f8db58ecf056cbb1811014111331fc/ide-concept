use rune::{El, ScrollSpec, Tx, col, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Kit, Menu, MenuItem, Placement, SegmentedControl, TextArea,
    TextInput,
};
use rune_theme_opencode::icons;

use super::data::{ACCESS, THINKING};
use super::fields::{Choice, field, section, select};
use super::places::{memory, where_it_lives};
use super::{Agents, Item, Kind, Open};
use crate::app::App;
use crate::features::chat::data::MODELS;
use crate::shared::icons::SKILL;
use crate::shared::widgets::{SMALL_ICON, icon_button, muted};

pub const NAME: &str = "agent name";
const GAP: f32 = 6.0;
const COLUMN_GAP: f32 = 16.0;
const CHIP: f32 = 26.0;
const INSTRUCTION_ROWS: usize = 5;
const MAX_INSTRUCTION_ROWS: usize = 14;

pub fn item_form(agents: &Agents, item: &Item, kit: &Kit, menus: &mut Vec<El>) -> El {
    let mut sections = vec![general(agents, item, kit), instructions(agents, item, kit)];

    if item.kind == Kind::Agent {
        sections.push(skills(agents, item, kit, menus));
        sections.push(model(agents, item, kit, menus));
    }

    sections.push(where_it_lives(agents, item, kit));

    if item.kind == Kind::Agent {
        sections.push(memory(&item.name, kit));
    }

    col()
        .key(format!("item form {}", item.id))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(sections)
}

fn general(agents: &Agents, item: &Item, kit: &Kit) -> El {
    let kind = item.kind.name();
    let is_taken = agents.is_name_taken();
    let hint = match (is_taken, item.name.is_empty()) {
        (true, _) => format!("Another {kind} is already called {}", item.name),
        (false, true) => "You call it with /name".into(),
        (false, false) => format!("You call it with /{}", item.name),
    };
    let hint_color = if is_taken { kit.c.danger.fg } else { kit.c.text_muted };
    let name = TextInput::new(&agents.form.name)
        .label("Name")
        .placeholder(format!("my-{kind}"))
        .width(None)
        .invalid(is_taken)
        .on_edit(|app: &mut App| &mut app.agents.form.name)
        .on_change(|app: &mut App, _: &mut Tx| app.agents.rename());
    let when = TextInput::new(&agents.form.when)
        .label("When to use")
        .width(None)
        .on_edit(|app: &mut App| &mut app.agents.form.when)
        .on_change(|app: &mut App, _: &mut Tx| {
            let when = app.agents.form.when.text.clone();
            app.agents.change(|item| item.when = when);
        });
    let fields = [
        field("Name", name.build(kit), kit).key(NAME).child(muted(hint, kit).color(hint_color)),
        field("When to use", when.build(kit), kit)
            .child(muted("Requests are matched against this line", kit)),
    ];
    let fields = row().w_full().gap(COLUMN_GAP).items_start().children(fields);

    section("General", "What it is called and when it gets picked", [fields], kit)
}

fn instructions(agents: &Agents, item: &Item, kit: &Kit) -> El {
    let area = TextArea::new(&agents.form.instructions)
        .label("Instructions")
        .width(None)
        .auto_grow(INSTRUCTION_ROWS, MAX_INSTRUCTION_ROWS)
        .on_edit(|app: &mut App| &mut app.agents.form.instructions)
        .on_change(|app: &mut App, _: &mut Tx| {
            let instructions = app.agents.form.instructions.text.clone();
            app.agents.change(|item| item.instructions = instructions);
        })
        .build(kit);
    let hint = format!("What the {} should do. Sent at the start of every run", item.kind.name());

    section("Instructions", hint, [area], kit)
}

fn skills(agents: &Agents, item: &Item, kit: &Kit, menus: &mut Vec<El>) -> El {
    let used = &item.profile.skills;
    let chips = used.iter().map(|name| {
        let skill = name.clone();
        let remove = icon_button(
            "remove",
            &icons::XMARK_SMALL,
            &format!("Remove {name}"),
            false,
            kit,
            move |app: &mut App, _: &mut Tx| {
                app.agents.change(|item| item.profile.skills.retain(|other| *other != skill));
            },
        );

        row()
            .key(name.clone())
            .h(CHIP)
            .pl(GAP)
            .gap(GAP)
            .center_y()
            .radius(kit.radius.md)
            .fill(kit.c.layer_02)
            .child(icon(&SKILL, SMALL_ICON).color(kit.c.icon_muted).a11y_hidden())
            .child(text(name.clone()).font(kit.ty.ui).color(kit.c.text_base).nowrap())
            .child(remove)
    });
    let rest: Vec<_> = agents.skills().filter(|skill| !used.contains(&skill.name)).collect();
    let add = (!rest.is_empty()).then(|| add_skill(agents, &rest, kit, menus));
    let chips = row().w_full().flex_wrap().gap(GAP).center_y().children(chips).children(add);

    section("Skills", "Loaded every time this agent runs", [chips], kit)
}

fn add_skill(agents: &Agents, rest: &[&Item], kit: &Kit, menus: &mut Vec<El>) -> El {
    let trigger = Button::new("Add skill")
        .icon(&icons::PLUS)
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.agents.toggle(Open::AddSkill))
        .build(kit);
    let menu = Menu::new("add skill")
        .label("Add skill")
        .trigger(trigger)
        .open(agents.open == Some(Open::AddSkill))
        .on_close(|app: &mut App| app.agents.open = None)
        .placement(Placement::BottomStart);

    rest.iter()
        .fold(menu, |menu, skill| {
            let name = skill.name.clone();

            menu.item(MenuItem::new(name.clone()).icon(&SKILL).on_select(move |app: &mut App| {
                let name = name.clone();
                app.agents.change(|item| item.profile.skills.push(name));
            }))
        })
        .build(kit, menus)
}

fn model(agents: &Agents, item: &Item, kit: &Kit, menus: &mut Vec<El>) -> El {
    let profile = &item.profile;
    let mut choose = |title, menu, options, current, pick| {
        select(agents, Choice { title, menu, options, current, pick }, kit, menus)
    };
    let model = choose("Model", Open::Model, &MODELS, profile.model, |item, index| {
        item.profile.model = index;
    });
    let can_edit =
        choose("Can change files", Open::CanEdit, &ACCESS, profile.can_edit, |item, index| {
            item.profile.can_edit = index;
        });
    let can_run =
        choose("Can run commands", Open::CanRun, &ACCESS, profile.can_run, |item, index| {
            item.profile.can_run = index;
        });
    let thinking = SegmentedControl::new(&THINKING, Some(profile.thinking))
        .label("Thinking")
        .fit()
        .on_pick(|app: &mut App, index, _| {
            app.agents.change(|item| item.profile.thinking = index);
        })
        .build(kit);
    let pair = |fields: [El; 2]| row().w_full().gap(COLUMN_GAP).items_start().children(fields);

    section(
        "Model",
        "Which model runs it and what it may do without asking",
        [pair([model, field("Thinking", thinking, kit)]), pair([can_edit, can_run])],
        kit,
    )
}
