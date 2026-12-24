use rune::{Color, El, Tx, col, el, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, Checkbox, ControlSize, IconButton, IconButtonVariant, Kit, Menu,
    MenuItem, Placement, TextInput,
};
use rune_theme_opencode::icons;

use super::{BRANCH, ChangedFile, changed_files};
use crate::app::{App, Popup};
use crate::features::activity::line_counts;
use crate::features::editor::{CHANGES, name_of};
use crate::shared::colors::{added, modified};
use crate::shared::icons::file_icon;
use crate::shared::widgets::{SMALL_ICON, label, line, menu_row, muted, pressable_row, small_icon};

const GAP: f32 = 6.0;
const LETTER: f32 = 10.0;
const FOOTER_SIDES: f32 = 8.0;

pub fn commit_panel(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let review = menu_row(small_icon(&icons::REVIEW, kit), "Review all changes", false, [], kit)
        .on_press(|app: &mut App, _: &mut Tx| app.open_file(CHANGES));

    col()
        .w_full()
        .gap(GAP)
        .child(message_field(app, kit).autofocus().build(kit))
        .child(col().w_full().children(changed_files().map(|file| file_row(app, file, kit))))
        .child(line(kit))
        .child(review)
        .child(line(kit))
        .child(footer(app, kit, layer))
}

pub fn message_field(app: &App, _: &Kit) -> TextInput {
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
    let pushes_too = app.git.pushes_too;
    let (title, image) = if pushes_too {
        ("Commit & Push", &icons::ARROW_UP)
    } else {
        ("Commit", &icons::CHECK_SMALL)
    };
    let commit = Button::new(title)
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
        .build(kit);
    let more = IconButton::new(&icons::CHEVRON_DOWN)
        .variant(IconButtonVariant::GhostMuted)
        .label("More commit options")
        .on_press(|app: &mut App, _: &mut Tx| app.git.options_open = !app.git.options_open)
        .build(kit);
    let options = [("Commit & Push", true), ("Commit only", false)];
    let menu = options.into_iter().fold(
        Menu::new("commit options")
            .label("Commit options")
            .trigger(more)
            .open(app.git.options_open)
            .on_close(|app: &mut App| app.git.options_open = false)
            .placement(Placement::BottomEnd),
        |menu, (title, pushes)| {
            menu.item(
                MenuItem::new(title)
                    .checked(pushes == pushes_too)
                    .on_select(move |app: &mut App| app.git.pushes_too = pushes),
            )
        },
    );

    footer_row([row().gap(2.0).center_y().child(commit).child(menu.build(kit, layer))], kit)
}

pub fn push_panel(app: &App, kit: &Kit) -> El {
    let title = muted("1 commit not pushed yet", kit).px(FOOTER_SIDES).py(GAP);
    let commit = row()
        .w_full()
        .px(FOOTER_SIDES)
        .gap(GAP)
        .center_y()
        .child(icon(&icons::STATUS, SMALL_ICON).color(kit.c.icon_muted))
        .child(label(app.git.message.text.clone(), kit).truncate().grow(1.0).min_w(0.0))
        .child(text(app.git.sha.clone()).font(kit.ty.mono).color(kit.c.text_muted));
    let push = Button::new("Push")
        .icon(&icons::ARROW_UP)
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| {
            app.git.push(app.now);
            app.close_popup(Popup::Changes);
        })
        .build(kit);

    col().w_full().gap(GAP).children([title, commit, line(kit), footer_row([push], kit)])
}

fn footer_row(buttons: impl IntoIterator<Item = El>, kit: &Kit) -> El {
    row()
        .w_full()
        .pl(FOOTER_SIDES)
        .gap(GAP)
        .center_y()
        .child(small_icon(&icons::BRANCH, kit))
        .child(muted(format!("to origin/{BRANCH}"), kit))
        .child(el().grow(1.0))
        .children(buttons)
}
