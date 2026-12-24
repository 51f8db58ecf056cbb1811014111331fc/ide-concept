use rune::{El, Tx, row};
use rune_kit::{Kit, TextArea, TextInput};

use super::parts::{COLUMN_GAP, field, section};
use crate::app::App;
use crate::features::agents::{Agents, Item};
use crate::shared::widgets::muted;

pub const NAME: &str = "agent name";
const INSTRUCTION_ROWS: usize = 5;
const MAX_INSTRUCTION_ROWS: usize = 14;

pub fn general(agents: &Agents, item: &Item, kit: &Kit) -> El {
    let fields = row()
        .w_full()
        .gap(COLUMN_GAP)
        .items_start()
        .children([name(agents, item, kit), when_to_use(agents, kit)]);

    section("General", "What it is called and when it gets picked", [fields], kit)
}

fn name(agents: &Agents, item: &Item, kit: &Kit) -> El {
    let kind = item.kind.name();
    let is_taken = agents.is_name_taken();
    let hint = match (is_taken, item.name.is_empty()) {
        (true, _) => format!("Another {kind} is already called {}", item.name),
        (false, true) => "You call it with /name".into(),
        (false, false) => format!("You call it with /{}", item.name),
    };
    let hint_color = if is_taken { kit.c.danger.fg } else { kit.c.text_muted };
    let input = TextInput::new(&agents.form.name)
        .label("Name")
        .placeholder(format!("my-{kind}"))
        .width(None)
        .invalid(is_taken)
        .on_edit(|app: &mut App| &mut app.agents.form.name)
        .on_change(|app: &mut App, _: &mut Tx| app.agents.rename())
        .build(kit);

    field("Name", input, kit).key(NAME).child(muted(hint, kit).color(hint_color))
}

fn when_to_use(agents: &Agents, kit: &Kit) -> El {
    let input = TextInput::new(&agents.form.when)
        .label("When to use")
        .width(None)
        .on_edit(|app: &mut App| &mut app.agents.form.when)
        .on_change(|app: &mut App, _: &mut Tx| {
            let when = app.agents.form.when.text.clone();
            app.agents.change(|item| item.when = when);
        })
        .build(kit);

    field("When to use", input, kit).child(muted("Requests are matched against this line", kit))
}

pub fn instructions(agents: &Agents, item: &Item, kit: &Kit) -> El {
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
