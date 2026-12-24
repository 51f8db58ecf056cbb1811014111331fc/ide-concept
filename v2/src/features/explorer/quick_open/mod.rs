mod related;
mod suggestions;

use rune::{El, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{Kit, Placement, Popover, TextInput};
use rune_theme_opencode::icons;

use crate::app::{App, Popup};
use crate::features::editor::{item_icon, title_of};
use crate::project::{activity_badge, folder_of};
use crate::shared::rows::pressable_row;
use crate::shared::widgets::{label, line, muted, small_icon};
use suggestions::{Group, suggestions};

const WIDTH: f32 = 480.0;
const MAX_HEIGHT: f32 = 460.0;
const PADDING: f32 = 6.0;
const GROUP_HEIGHT: f32 = 24.0;
const FIELD_HEIGHT: f32 = 26.0;

pub fn quick_open(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let is_open = app.popup == Some(Popup::QuickOpen);
    let trigger = pressable_row("Find a file", is_open, kit)
        .expanded(is_open)
        .h(FIELD_HEIGHT)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_base)
        .child(small_icon(&icons::MAGNIFYING_GLASS, kit))
        .child(label("Find a file", kit).color(kit.c.text_muted).truncate())
        .on_press(|app: &mut App, _: &mut Tx| {
            app.explorer.query.replace_text("");
            app.toggle_popup(Popup::QuickOpen);
        });

    Popover::new("quick open")
        .label("Quick open")
        .trigger(trigger)
        .open(is_open)
        .on_close(|app: &mut App| app.close_popup(Popup::QuickOpen))
        .placement(Placement::BottomStart)
        .width(WIDTH)
        .padding(0.0)
        .child(if is_open { content(app, kit) } else { el() })
        .build(kit, layer)
}

fn content(app: &App, kit: &Kit) -> El {
    let query = app.explorer.query.text.trim();
    let groups = suggestions(query, app.editor.active.as_deref(), &app.editor.history);
    let first = groups.first().and_then(|group| group.files.first()).cloned();
    let nothing = groups.is_empty().then(|| {
        text(format!("No files match \"{query}\"."))
            .font(kit.ty.ui)
            .color(kit.c.text_muted)
            .padding(PADDING * 2.0)
    });
    let results = col()
        .w_full()
        .max_h(MAX_HEIGHT)
        .padding(PADDING)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(groups.into_iter().map(|group| group_view(app, group, kit)))
        .children(nothing);

    col().w_full().child(field(app, first, kit)).child(line(kit)).child(results)
}

fn field(app: &App, first: Option<String>, kit: &Kit) -> El {
    TextInput::new(&app.explorer.query)
        .label("Search files")
        .placeholder("Go to file, or pick from what the agent touched")
        .plain()
        .leading_icon(&icons::MAGNIFYING_GLASS)
        .large()
        .autofocus()
        .width(None)
        .on_edit(|app: &mut App| &mut app.explorer.query)
        .on_submit(move |app: &mut App, _: &mut Tx| {
            if let Some(file) = &first {
                app.open_file(file);
            }
        })
        .build(kit)
}

fn group_view(app: &App, group: Group, kit: &Kit) -> El {
    let title = row()
        .h(GROUP_HEIGHT)
        .px(PADDING + 2.0)
        .gap(PADDING)
        .center_y()
        .children([small_icon(group.icon, kit), muted(group.title, kit)]);
    let files = group.files.into_iter().map(|path| {
        let is_active = app.editor.active.as_deref() == Some(&path);

        pressable_row(path.clone(), is_active, kit)
            .child(item_icon(&path, kit))
            .child(label(title_of(&path), kit))
            .child(muted(folder_of(&path), kit))
            .child(el().grow(1.0))
            .children(activity_badge(&path, kit))
            .on_press(move |app: &mut App, _: &mut Tx| app.open_file(&path))
    });

    col().w_full().child(title).children(files)
}
