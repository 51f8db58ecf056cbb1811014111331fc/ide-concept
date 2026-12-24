use rune::{El, Key, KeyEvent, Tx, col, text};
use rune_kit::{Kit, TextInput};

use crate::app::App;
use crate::features::agents::Agents;
use crate::shared::widgets::{line, muted};

pub const COLUMN_GAP: f32 = 16.0;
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
