use rune::{Cx, El, ScrollSpec, Tx, col, el, icon, row};
use rune_kit::Kit;

use super::composer::composer;
use super::example::{example, restore_dialog};
use super::messages::message_log;
use super::placeholders::{empty, model_gone, starting};
use super::sessions::{Content, session_bar};
use super::settings::session_settings;
use super::status::{mood, status_words};
use crate::app::{App, Connection, ModelStatus};
use crate::shared::eyes::eyes;
use crate::shared::glass;
use crate::shared::icons::ARROW_DOWN;
use crate::shared::widgets::SMALL_ICON;

pub const MAX_WIDTH: f32 = 720.0;
pub const SIDES: f32 = 16.0;
const TOP: f32 = 12.0;
const BOTTOM: f32 = 16.0;
const SCROLL: &str = "chat log";
const NEAR_END: f32 = 24.0;
const PILL_HEIGHT: f32 = 34.0;
const PILL_GAP: f32 = 8.0;
const PILL_EYES: f32 = 16.0;
const PILL_SIDES: f32 = 12.0;

pub fn chat_panel(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) -> El {
    let is_running = app.chat.is_running() && app.model_status == ModelStatus::Ready;
    let pill = (is_running && app.chat.is_far_from_end).then(|| jump_to_end(app, kit));
    let settings = app.chat.shows_settings.then(|| session_settings(app, kit, layer));
    let page = el()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(page(app, is_running, kit))
        .children(pill)
        .children(settings);
    restore_dialog(app, kit, layer);

    col()
        .w_full()
        .h_full()
        .child(session_bar(app, cx, kit, layer))
        .child(page)
        .child(composer(app, is_running, kit, layer))
}

fn page(app: &App, is_running: bool, kit: &Kit) -> El {
    if app.connection == Connection::Starting {
        return starting(app, kit);
    }

    if app.model_status == ModelStatus::Gone {
        return model_gone(app, kit);
    }

    let Some(session) = app.chat.sessions.current() else { return empty(app, kit) };

    match &session.content {
        Content::Example => scrolled(app, example(app, session, kit)),
        Content::Log(log) => scrolled(app, message_log(app, session, log, is_running, kit)),
        Content::Empty => empty(app, kit),
    }
}

fn scrolled(app: &App, messages: El) -> El {
    let column = messages.w_full().max_w(MAX_WIDTH).px(SIDES).pt(TOP).pb(BOTTOM);

    col()
        .key(format!("{SCROLL} {}", app.chat.sessions.active))
        .w_full()
        .h_full()
        .min_h(0.0)
        .items_center()
        .scroll(ScrollSpec::stick_bottom())
        .on_scroll_tail_gap(NEAR_END, |app: &mut App, is_far| app.chat.is_far_from_end = is_far)
        .child(column)
}

fn jump_to_end(app: &App, kit: &Kit) -> El {
    let Some(session) = app.chat.sessions.current() else { return el() };
    let mood = mood(app, session);
    let key = format!("{SCROLL} {}", session.id);
    let pill = row()
        .h(PILL_HEIGHT)
        .px(PILL_SIDES)
        .gap(PILL_GAP)
        .center_y()
        .radius(PILL_HEIGHT / 2.0)
        .role("button")
        .label("The agent is still working. Jump to latest")
        .child(eyes(mood, app.now, PILL_EYES))
        .child(status_words(mood, app, session, kit))
        .child(icon(&ARROW_DOWN, SMALL_ICON).color(kit.c.icon_muted))
        .on_press(move |_: &mut App, tx: &mut Tx| tx.scroll_to_bottom(key.clone()));

    row()
        .absolute_frac(0.0, 1.0)
        .w_full()
        .mt(-PILL_HEIGHT - BOTTOM)
        .justify_center()
        .child(glass::floating(pill, kit))
}
