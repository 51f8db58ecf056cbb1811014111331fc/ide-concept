use rune::{El, Key, KeyEvent, Tx, col, row};
use rune_kit::{Kit, TextArea};

use super::buttons::{add_menu, running_buttons, send_button};
use super::skills::{chosen_skill, matching_skills, skill_picker};
use crate::app::{App, Connection, ModelStatus};
use crate::features::chat::panel::{MAX_WIDTH, SIDES};

const PADDING: f32 = 6.0;
const GAP: f32 = 4.0;
const BOTTOM: f32 = 12.0;
const MAX_LINES: usize = 7;
const BLOCKED: f32 = 0.55;

pub fn composer(app: &App, is_running: bool, kit: &Kit, layer: &mut Vec<El>) -> El {
    let blocked = why_blocked(app);
    let field = field(app, blocked, is_running, kit, layer);
    let field = if blocked.is_some() { field.disabled(true).opacity(BLOCKED) } else { field };
    let picker = skill_picker(app, kit);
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

fn field(app: &App, blocked: Option<&str>, is_running: bool, kit: &Kit, layer: &mut Vec<El>) -> El {
    let composer = &app.chat.composer;
    let add = (!is_running).then(|| add_menu(app, kit, layer));
    let buttons = if is_running {
        running_buttons(composer.has_text(), kit)
    } else {
        vec![send_button(composer.can_send(), kit)]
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
        .children(chosen_skill(composer, kit))
        .child(input(app, blocked, is_running, kit))
        .children(buttons);

    kit.elevate(field, &kit.elevation.raised)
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
    let skills = matching_skills(app).into_iter().map(|skill| skill.name.clone()).collect();

    pick_skill(app, event, skills) || edit_message(app, event)
}

fn pick_skill(app: &mut App, event: &KeyEvent, names: Vec<String>) -> bool {
    if names.is_empty() {
        return false;
    }

    let composer = &mut app.chat.composer;
    let picked = composer.picked.min(names.len() - 1);

    match event.key {
        Key::Down => composer.picked = (picked + 1) % names.len(),
        Key::Up => composer.picked = (picked + names.len() - 1) % names.len(),
        Key::Enter | Key::Tab => composer.choose_skill(&names[picked]),
        Key::Escape => composer.dismissed = Some(composer.text.text.clone()),
        _ => return false,
    }

    true
}

fn edit_message(app: &mut App, event: &KeyEvent) -> bool {
    let composer = &mut app.chat.composer;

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
