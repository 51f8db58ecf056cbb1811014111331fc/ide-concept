use rune::{El, Icon, Tx};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Menu, MenuItem,
    Placement,
};
use rune_theme_opencode::icons;

use crate::app::{App, Popup};
use crate::shared::icons::SKILL;

pub fn send_button(can_send: bool, kit: &Kit) -> El {
    round_button("Send", &icons::ENTER, |app| app.chat.send(app.now)).disabled(!can_send).build(kit)
}

pub fn running_buttons(has_text: bool, kit: &Kit) -> Vec<El> {
    let button = |title: &str, variant, action: fn(&mut App)| {
        Button::new(title)
            .variant(variant)
            .on_press(move |app: &mut App, _: &mut Tx| action(app))
            .build(kit)
    };
    let mut buttons = vec![];

    if has_text {
        buttons.push(button("Queue", ButtonVariant::Neutral, |app| app.chat.queue()));
        buttons.push(button("Steer now", ButtonVariant::Contrast, |app| {
            app.chat.composer.text.replace_text("");
        }));
    }

    buttons.push(
        round_button("Stop the agent", &icons::STOP, |app| {
            app.chat.stop(app.now);
        })
        .build(kit),
    );
    buttons
}

pub fn add_menu(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let is_open = app.popup == Some(Popup::AddToMessage);
    let trigger = round_button("Add to message", &icons::PLUS, |app| {
        app.toggle_popup(Popup::AddToMessage);
    })
    .build(kit);

    Menu::new("add to message")
        .trigger(trigger)
        .open(is_open)
        .on_close(|app: &mut App| app.close_popup(Popup::AddToMessage))
        .placement(Placement::TopStart)
        .group_label("Add to message")
        .item(MenuItem::new("Files or folders").icon(&icons::FILE_DOCUMENT))
        .item(MenuItem::new("Skill").icon(&SKILL).on_select(|app: &mut App| {
            let text = format!("{}/", app.chat.composer.text.text);
            app.chat.composer.text.replace_text(&text);
        }))
        .item(MenuItem::new("Command").icon(&icons::CONSOLE))
        .item(MenuItem::new("Image or screenshot").icon(&icons::PHOTO))
        .item(MenuItem::new("Issue or pull request").icon(&icons::BRANCH_OUT))
        .build(kit, layer)
}

fn round_button(title: &str, image: &'static Icon, action: fn(&mut App)) -> IconButton {
    IconButton::new(image)
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::Large)
        .label(title)
        .help(title)
        .on_press(move |app: &mut App, _: &mut Tx| action(app))
}
