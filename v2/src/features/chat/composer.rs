use rune::{El, Icon, Key, KeyEvent, Tx, col, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Menu, MenuItem,
    Placement, TextArea,
};
use rune_theme_opencode::icons;

use super::panel::{MAX_WIDTH, SIDES};
use crate::app::{App, Connection, ModelStatus, Popup};
use crate::features::agents::Item;
use crate::shared::colors::accent;
use crate::shared::glass;
use crate::shared::icons::SKILL;
use crate::shared::widgets::{SMALL_ICON, chip, muted, pressable_row};

const PADDING: f32 = 6.0;
const GAP: f32 = 4.0;
const BOTTOM: f32 = 12.0;
const MAX_LINES: usize = 7;
const CHIP: f32 = 22.0;
const PICKER_TITLE: f32 = 22.0;
const BLOCKED: f32 = 0.55;

pub fn composer(app: &App, is_running: bool, kit: &Kit, layer: &mut Vec<El>) -> El {
    let blocked = why_blocked(app);
    let has_text = !app.chat.composer.text.text.trim().is_empty();
    let skills = matching_skills(app);
    let picker = (!skills.is_empty()).then(|| skill_picker(app, &skills, kit));
    let add = (!is_running).then(|| add_menu(app, kit, layer));
    let skill = app.chat.composer.skill.as_ref().map(|skill| {
        let color = accent(kit);
        let name = text(skill.clone()).font(kit.ty.small_medium).color(color).nowrap();

        chip([icon(&SKILL, SMALL_ICON).color(color), name], kit).h(CHIP).fill(kit.c.info.bg)
    });
    let can_send = has_text || app.chat.composer.skill.is_some();
    let buttons = if is_running {
        running_buttons(has_text, kit)
    } else {
        vec![round_button("Send", &icons::ENTER, !can_send, kit, |app| app.chat.send(app.now))]
    };
    let field = row()
        .w_full()
        .padding(PADDING)
        .gap(GAP)
        .center_y()
        .radius(kit.radius.xl)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_base)
        .children(add)
        .children(skill)
        .child(input(app, blocked, is_running, kit))
        .children(buttons);
    let field = kit.elevate(field, &kit.elevation.raised);
    let field = if blocked.is_some() { field.disabled(true).opacity(BLOCKED) } else { field };
    let column = col().w_full().max_w(MAX_WIDTH).gap(PADDING).children(picker).child(field);

    col().w_full().px(SIDES).pb(BOTTOM).items_center().child(column)
}

fn why_blocked(app: &App) -> Option<&'static str> {
    match (app.connection, app.model_status) {
        (Connection::Starting, _) => Some("The agent is starting"),
        (Connection::Reconnecting, _) => Some("You can send once it reconnects"),
        (_, ModelStatus::Gone) => Some("The agent can't reply right now"),
        _ => None,
    }
}

fn input(app: &App, blocked: Option<&str>, is_running: bool, kit: &Kit) -> El {
    let hint = if is_running { "Reply" } else { "Type / for commands" };

    TextArea::new(&app.chat.composer.text)
        .label("Message the agent")
        .placeholder(blocked.unwrap_or(hint))
        .plain()
        .rows(1)
        .auto_grow(1, MAX_LINES)
        .width(None)
        .on_edit(|app: &mut App| &mut app.chat.composer.text)
        .on_key_preview(composer_key)
        .build(kit)
        .grow(1.0)
        .min_w(0.0)
}

fn composer_key(app: &mut App, event: &KeyEvent, _: &mut Tx) -> bool {
    let names: Vec<String> =
        matching_skills(app).into_iter().map(|skill| skill.name.clone()).collect();
    let composer = &mut app.chat.composer;
    let picked = composer.picked.min(names.len().saturating_sub(1));

    if !names.is_empty() {
        match event.key {
            Key::Down => composer.picked = (picked + 1) % names.len(),
            Key::Up => composer.picked = (picked + names.len() - 1) % names.len(),
            Key::Enter | Key::Tab => composer.choose_skill(&names[picked]),
            Key::Escape => composer.dismissed = Some(composer.text.text.clone()),
            _ => return false,
        }

        return true;
    }

    match event.key {
        Key::Backspace if composer.text.text.is_empty() => composer.skill.take().is_some(),
        Key::Enter if !event.mods.shift => {
            if app.chat.is_running() {
                app.chat.queue();
            } else {
                app.chat.send(app.now);
            }

            true
        }
        _ => false,
    }
}

fn matching_skills(app: &App) -> Vec<&Item> {
    let Some(query) = app.chat.composer.skill_query() else { return vec![] };

    app.agents.skills().filter(|skill| skill.is_on && skill.name.starts_with(query)).collect()
}

fn skill_picker(app: &App, skills: &[&Item], kit: &Kit) -> El {
    let picked = app.chat.composer.picked.min(skills.len() - 1);
    let rows = skills.iter().enumerate().map(|(index, skill)| {
        let is_picked = index == picked;
        let color = if is_picked { accent(kit) } else { kit.c.icon_muted };
        let name = skill.name.clone();

        pressable_row(name.clone(), is_picked, kit)
            .child(icon(&SKILL, SMALL_ICON).color(color).a11y_hidden())
            .child(text(name.clone()).font(kit.ty.mono).color(kit.c.text_base).nowrap())
            .child(muted(skill.when.clone(), kit).truncate())
            .on_press(move |app: &mut App, _: &mut Tx| app.chat.composer.choose_skill(&name))
    });
    let title = row().h(PICKER_TITLE).px(PADDING + 2.0).center_y().child(muted("Skills", kit));
    let view = col()
        .w_full()
        .padding(GAP)
        .radius(kit.radius.lg)
        .role("listbox")
        .label("Skills")
        .child(title)
        .children(rows);

    glass::floating(view, kit)
}

fn round_button(
    title: &str,
    image: &'static Icon,
    is_disabled: bool,
    kit: &Kit,
    action: fn(&mut App),
) -> El {
    IconButton::new(image)
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::Large)
        .label(title)
        .help(title)
        .disabled(is_disabled)
        .on_press(move |app: &mut App, _: &mut Tx| action(app))
        .build(kit)
}

fn running_buttons(has_text: bool, kit: &Kit) -> Vec<El> {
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

    buttons.push(round_button("Stop the agent", &icons::STOP, false, kit, |app| {
        app.chat.stop(app.now);
    }));
    buttons
}

fn add_menu(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let is_open = app.popup == Some(Popup::AddToMessage);
    let trigger = IconButton::new(&icons::PLUS)
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::Large)
        .label("Add to message")
        .help("Add to message")
        .on_press(|app: &mut App, _: &mut Tx| app.toggle_popup(Popup::AddToMessage))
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
