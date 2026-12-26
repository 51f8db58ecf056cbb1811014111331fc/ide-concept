mod related;
mod suggestions;

use rune::{Cursor, Cx, El, Key, KeyEvent, ScrollSpec, Transition, Tx, col, el, row, text};
use rune_kit::{Kit, Placement, Popover, TextInput};

use crate::app::{App, Popup};
use crate::features::editor::{item_icon, title_of};
use crate::project::{activity_badge, folder_of};
use crate::shared::icons;
use crate::shared::rows::pressable_row;
use crate::shared::widgets::{label, line, muted, small_icon};
use suggestions::{Group, suggestions};

const WIDTH: f32 = 480.0;
const MAX_HEIGHT: f32 = 460.0;
const PADDING: f32 = 6.0;
const GROUP_HEIGHT: f32 = 24.0;
const FIELD_HEIGHT: f32 = 26.0;
const OPEN_FIELD_HEIGHT: f32 = 32.0;
const NAME: &str = "quick open";
const SLOT: &str = "quick open field";

pub fn quick_open(
    app: &App,
    cx: &mut Cx<App>,
    openness: f32,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let is_open = app.popup == Some(Popup::QuickOpen);
    let trigger = pressable_row("Go to file", false, kit)
        .key(SLOT)
        .expanded(is_open)
        .h(FIELD_HEIGHT)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_base)
        .cursor(Cursor::Text)
        .children(closed_field(kit))
        .on_press(|app: &mut App, tx: &mut Tx| {
            app.explorer.query.replace_text("");
            app.toggle_popup(Popup::QuickOpen);
            tx.focus_when_shown_in(NAME, "input", false);
        });

    if !is_open && openness == 0.0 {
        return trigger;
    }

    let field_width = cx.layout_size(SLOT).map_or(WIDTH, |[width, _]| width);
    let popover = Popover::new(NAME)
        .content_key(NAME)
        .label("Quick open")
        .anchor_key(SLOT)
        .open(true)
        .placement(Placement::BottomStart)
        .gutter(-FIELD_HEIGHT)
        .width(between(field_width, WIDTH, openness))
        .padding(0.0)
        .child(content(app, is_open, openness, kit));
    let popover = if is_open {
        popover.on_close(|app: &mut App| app.close_popup(Popup::QuickOpen))
    } else {
        popover
    };
    let below = layer.len();
    popover.build_overlay(kit, layer);
    // It grows out of the field, so it must not fade or zoom in as other popups do.
    let popup = layer.split_off(below).into_iter().map(|view| {
        let view = view.transition(Transition::none()).instant_changes();

        if is_open { view } else { view.inert() }
    });
    layer.extend(popup);

    trigger
}

fn between(closed: f32, open: f32, openness: f32) -> f32 {
    closed + (open - closed) * openness
}

fn closed_field(kit: &Kit) -> [El; 2] {
    [small_icon(&icons::SEARCH, kit), label("Go to file", kit).color(kit.c.text_muted).truncate()]
}

fn content(app: &App, is_open: bool, openness: f32, kit: &Kit) -> El {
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
        .max_h(MAX_HEIGHT * openness)
        .px(PADDING)
        .py(PADDING * openness)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(groups.into_iter().map(|group| group_view(app, group, kit)))
        .children(nothing);
    let field = if is_open {
        field(app, first, kit)
    } else {
        row().w_full().px(PADDING + 2.0).gap(PADDING + 2.0).center_y().children(closed_field(kit))
    };
    let field = row()
        .w_full()
        .h(between(FIELD_HEIGHT, OPEN_FIELD_HEIGHT, openness))
        .center_y()
        .clip_soft(0.0)
        .child(field);

    col().w_full().child(field).child(line(kit)).child(results)
}

fn field(app: &App, first: Option<String>, kit: &Kit) -> El {
    TextInput::new(&app.explorer.query)
        .label("Search files")
        .placeholder("Go to file, or pick from what the agent touched")
        .plain()
        .leading_icon(&icons::SEARCH)
        .large()
        .width(None)
        .on_edit(|app: &mut App| &mut app.explorer.query)
        .on_key(|app: &mut App, event: &KeyEvent, _: &mut Tx| {
            let is_escape = event.key == Key::Escape;

            if is_escape {
                app.close_popup(Popup::QuickOpen);
            }

            is_escape
        })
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
