use rune::{Color, El, Tx, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, Checkbox, ControlSize, IconButton, IconButtonVariant, Kit, Menu,
    MenuItem, Placement, TextInput,
};
use rune_theme_opencode::icons;

use crate::app::{App, Popup};
use crate::project::{BRANCH, ChangedFile, changed_files, line_counts, name_of};
use crate::shared::colors::{added, modified};
use crate::shared::icons::file_icon;
use crate::shared::rows::{menu_row, pressable_row};
use crate::shared::widgets::{label, line, muted, small_icon};

pub const SIDES: f32 = 8.0;
const GAP: f32 = 6.0;
const LETTER: f32 = 10.0;
const BUTTON_GAP: f32 = 2.0;

pub fn commit_panel(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let review = menu_row(small_icon(&icons::REVIEW, kit), "Review all changes", false, [], kit)
        .on_press(|app: &mut App, _: &mut Tx| app.open_changes());

    col()
        .w_full()
        .gap(GAP)
        .child(message_field(app).autofocus().build(kit))
        .child(col().w_full().children(changed_files().map(|file| file_row(app, file, kit))))
        .child(line(kit))
        .child(review)
        .child(line(kit))
        .child(footer(app, kit, layer))
}

pub fn message_field(app: &App) -> TextInput {
    TextInput::new(&app.git.message)
        .label("Commit message")
        .placeholder("Commit message")
        .width(None)
        .on_edit(|app: &mut App| &mut app.git.message)
}

fn file_row(app: &App, file: ChangedFile, kit: &Kit) -> El {
    let ChangedFile { path, add, del, is_new } = file;
    let name = name_of(path);
    let (letter, color): (&str, Color) =
        if is_new { ("A", added(kit)) } else { ("M", modified(kit)) };
    let include = Checkbox::new(!app.git.excluded.contains(path))
        .label(format!("Include {name}"))
        .hide_label()
        .on_toggle(move |app: &mut App| app.git.toggle(path))
        .build(kit);
    let status = text(letter).font(kit.ty.small_medium).color(color).w(LETTER);

    pressable_row(name, false, kit)
        .children([include, status, file_icon(path, kit), label(name, kit), el().grow(1.0)])
        .child(line_counts(add, del, kit))
        .on_press(move |app: &mut App, _: &mut Tx| app.open_file(path))
}

fn footer(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let buttons = [commit_button(app, kit), options_menu(app, kit, layer)];

    footer_row([row().gap(BUTTON_GAP).center_y().children(buttons)], kit)
}

fn commit_button(app: &App, kit: &Kit) -> El {
    let (title, image) = if app.git.pushes_too {
        ("Commit & Push", &icons::ARROW_UP)
    } else {
        ("Commit", &icons::CHECK_SMALL)
    };

    Button::new(title)
        .icon(image)
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::Small)
        .disabled(!app.git.can_commit())
        .on_press(|app: &mut App, _: &mut Tx| {
            if !app.git.pushes_too {
                return app.git.commit(app.now);
            }

            app.git.commit_and_push(app.now);
            app.close_popup(Popup::Changes);
        })
        .build(kit)
}

fn options_menu(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let trigger = IconButton::new(&icons::CHEVRON_DOWN)
        .variant(IconButtonVariant::GhostMuted)
        .label("More commit options")
        .on_press(|app: &mut App, _: &mut Tx| app.git.options_open = !app.git.options_open)
        .build(kit);
    let option = |title: &str, pushes: bool| {
        MenuItem::new(title)
            .checked(pushes == app.git.pushes_too)
            .on_select(move |app: &mut App| app.git.pushes_too = pushes)
    };

    Menu::new("commit options")
        .label("Commit options")
        .trigger(trigger)
        .open(app.git.options_open)
        .on_close(|app: &mut App| app.git.options_open = false)
        .placement(Placement::BottomEnd)
        .item(option("Commit & Push", true))
        .item(option("Commit only", false))
        .build(kit, layer)
}

pub fn footer_row(buttons: impl IntoIterator<Item = El>, kit: &Kit) -> El {
    row()
        .w_full()
        .pl(SIDES)
        .gap(GAP)
        .center_y()
        .child(small_icon(&icons::BRANCH, kit))
        .child(muted(format!("to origin/{BRANCH}"), kit))
        .child(el().grow(1.0))
        .children(buttons)
}
