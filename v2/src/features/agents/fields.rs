use rune::{El, Key, KeyEvent, Tx, col, text};
use rune_kit::{Kit, Select, SelectAppearance, TextInput};

use super::{Agents, Item, Open};
use crate::app::App;
use crate::shared::widgets::{line, muted};

const SECTION_SIDES: f32 = 24.0;
const SECTION_PADDING: f32 = 18.0;
const SECTION_GAP: f32 = 14.0;
const FIELD_GAP: f32 = 6.0;

pub fn section(
    title: &str,
    hint: impl Into<String>,
    content: impl IntoIterator<Item = El>,
    kit: &Kit,
) -> El {
    let words = col()
        .gap(2.0)
        .child(text(title.to_owned()).font(kit.ty.ui_medium).color(kit.c.text_base))
        .child(muted(hint, kit));
    let body = col()
        .w_full()
        .px(SECTION_SIDES)
        .py(SECTION_PADDING)
        .gap(SECTION_GAP)
        .child(words)
        .children(content);

    col().key(title).w_full().child(body).child(line(kit))
}

pub fn field(title: &str, control: El, kit: &Kit) -> El {
    let title = text(title.to_owned()).font(kit.ty.small_medium).color(kit.c.text_base);

    col().grow(1.0).flex_basis(0.0).min_w(0.0).gap(FIELD_GAP).children([title, control])
}

pub struct Choice {
    pub title: &'static str,
    pub menu: Open,
    pub options: &'static [&'static str],
    pub current: usize,
    pub pick: fn(&mut Item, usize),
}

pub fn select(agents: &Agents, choice: Choice, kit: &Kit, menus: &mut Vec<El>) -> El {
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

pub fn project_input(agents: &Agents, kit: &Kit) -> El {
    TextInput::new(&agents.path)
        .label("Project folder")
        .placeholder("Folder path, like ~/code/my-app")
        .width(None)
        .autofocus()
        .on_edit(|app: &mut App| &mut app.agents.path)
        .on_submit(|app: &mut App, _: &mut Tx| app.agents.add_project())
        .on_key(|app: &mut App, event: &KeyEvent, _: &mut Tx| {
            let is_escape = event.key == Key::Escape;

            if is_escape {
                app.agents.stop_adding();
            }

            is_escape
        })
        .build(kit)
}
