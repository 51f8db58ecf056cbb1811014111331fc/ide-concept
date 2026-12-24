use rune::{El, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Checkbox, ControlSize, Kit, RadioGroup, RadioItem};
use rune_theme_opencode::icons;

use super::parts::{project_input, section};
use crate::app::App;
use crate::features::agents::projects::{Adding, Project};
use crate::features::agents::{Agents, Item};
use crate::shared::widgets::{line, muted};

const ROW: f32 = 34.0;
const SIDES: f32 = 10.0;
const INDENT: f32 = 24.0;

pub fn where_it_lives(agents: &Agents, item: &Item, kit: &Kit) -> El {
    let kind = item.kind.name();
    let personal = RadioItem::new("Personal, every project", item.is_personal)
        .description(format!(
            "Only on your machine, in every project you open · ~/.config/opencode/{kind}s"
        ))
        .on_select(|app: &mut App| app.agents.change(|item| item.is_personal = true));
    let selected = RadioItem::new("Selected projects", !item.is_personal)
        .description("Saved into each project you pick, so people on those repos get it too")
        .on_select(|app: &mut App| {
            let first = app.agents.projects[0].name.clone();
            app.agents.change(|item| {
                item.is_personal = false;

                if item.projects.is_empty() {
                    item.projects.push(first);
                }
            });
        });
    let choices =
        RadioGroup::new().label("Where it lives").item(personal).item(selected).build(kit);
    let projects = (!item.is_personal).then(|| projects(agents, item, kit));

    section(
        "Where it lives",
        format!("Which projects can use this {kind}"),
        std::iter::once(choices).chain(projects),
        kit,
    )
}

fn projects(agents: &Agents, item: &Item, kit: &Kit) -> El {
    let rows = agents.projects.iter().flat_map(|Project { name, path }| {
        let project = name.clone();
        let checkbox = Checkbox::new(item.projects.contains(name))
            .label(name.clone())
            .on_toggle(move |app: &mut App| {
                app.agents.change(|item| item.toggle_project(&project));
            })
            .build(kit);
        let path = text(path.clone()).font(kit.ty.small).color(kit.c.text_faint).nowrap();
        let row = row().key(name.clone()).w_full().h(ROW).px(SIDES).center_y().children([
            checkbox,
            el().grow(1.0),
            path,
        ]);

        [row, line(kit)]
    });
    let add = if agents.adding == Some(Adding::ToItem) {
        project_input(agents, kit)
    } else {
        Button::new("Add project")
            .icon(&icons::PLUS)
            .variant(ButtonVariant::GhostMuted)
            .control_size(ControlSize::Small)
            .on_press(|app: &mut App, _: &mut Tx| app.agents.adding = Some(Adding::ToItem))
            .build(kit)
    };
    let list = col()
        .w_full()
        .radius(kit.radius.md)
        .border(1.0, kit.c.border_muted)
        .children(rows)
        .child(row().w_full().padding(SIDES / 2.0).child(add));

    el().w_full().pl(INDENT).child(list)
}

pub fn memory(name: &str, kit: &Kit) -> El {
    let words = col()
        .grow(1.0)
        .min_w(0.0)
        .child(text("0 memories").font(kit.ty.ui).color(kit.c.text_base))
        .child(muted("Nothing learned yet", kit));

    section("Memory", format!("Notes {name} keeps between sessions"), [words], kit)
}
