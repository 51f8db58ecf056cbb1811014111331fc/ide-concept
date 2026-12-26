use std::time::Duration;

use rune::{Color, Cx, El, Key, Tx, row, text_input};
use rune_kit::shell::{TabItem, TabOrientation, TabOverflow, TabReorder, TabStrip};
use rune_kit::{Kit, Menu, MenuItem, Placement};

use super::{Renaming, Session, Status};
use crate::app::{App, Popup};
use crate::features::chat::status::mood;
use crate::shared::eyes::eyes;
use crate::shared::glass;
use crate::shared::icons;
use crate::shared::sizes::PANEL_BAR;
use crate::shared::widgets::{icon_button, small_divider};

const SLOT: &str = "session tabs";
const SIDES: f32 = 8.0;
const GAP: f32 = 4.0;
const TAB_HEIGHT: f32 = 24.0;
const TAB_GAP: f32 = 2.0;
const FADE: f32 = 24.0;
const MARK: f32 = 16.0;
const RENAME_WIDTH: f32 = 120.0;

pub fn session_bar(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) -> El {
    let add = icon_button(
        "new session",
        &icons::PLUS,
        "New session",
        false,
        kit,
        |app: &mut App, tx: &mut Tx| {
            app.chat.new_session(app.now);
            tx.wake_after(Duration::ZERO);
        },
    );
    let settings = icon_button(
        "session settings",
        &icons::SWITCHES,
        "Model, agent and usage",
        app.chat.shows_settings,
        kit,
        |app: &mut App, _: &mut Tx| app.chat.shows_settings = !app.chat.shows_settings,
    );

    row()
        .w_full()
        .h(PANEL_BAR)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(tabs(app, cx, kit))
        .children([add, small_divider(kit), settings])
        .child(actions(app, kit, layer))
}

fn tabs(app: &App, cx: &mut Cx<App>, kit: &Kit) -> El {
    let sessions = &app.chat.sessions;
    let strip = TabStrip::new("sessions", TabOrientation::Horizontal)
        .label("Sessions")
        .tabs(sessions.all.iter().map(|session| tab(app, session, kit)))
        .active(Some(sessions.active.as_str()))
        .viewport_width(cx.layout_size(SLOT).map(|[width, _]| width))
        .overflow(TabOverflow::Scroll { fade_width: FADE })
        .overflow_chevrons(false)
        .row_height(TAB_HEIGHT)
        .gap(TAB_GAP)
        .close_icon(&icons::CLOSE)
        .hover_none(true)
        .fill(Color::TRANSPARENT)
        .drag_state(&sessions.drag, |app: &mut App| &mut app.chat.sessions.drag)
        .on_select(|app: &mut App, id, _| app.chat.sessions.select(id))
        .on_close(|app: &mut App, id, _| app.chat.sessions.close(id))
        .on_double_click(|app: &mut App, id, _| app.chat.sessions.start_renaming(id))
        .on_reorder(|app: &mut App, TabReorder { from, to, .. }, _| {
            let session = app.chat.sessions.all.remove(from);
            app.chat.sessions.all.insert(to, session);
        })
        .build(&glass::tab_strip_kit(kit));

    row().key(SLOT).grow(1.0).min_w(0.0).child(strip.w_full())
}

fn tab<'a>(app: &'a App, session: &'a Session, kit: &'a Kit) -> TabItem<'a, App> {
    let is_active = session.id == app.chat.sessions.active;
    let tab = TabItem::new(session.id.as_str(), session.title.as_str())
        .avatar(session_mark(app, session))
        .help(session.title.clone())
        .decorate(move |slot, _| glass::tab(slot, is_active, kit));

    match &app.chat.sessions.renaming {
        Some(renaming) if renaming.id == session.id => tab.editor(title_input(renaming, kit)),
        _ => tab,
    }
}

fn title_input(renaming: &Renaming, kit: &Kit) -> El {
    text_input(&renaming.title, kit.ty.ui)
        .w(RENAME_WIDTH)
        .label("Session name")
        .autofocus()
        .on_edit(|app: &mut App| {
            &mut app.chat.sessions.renaming.get_or_insert_with(Renaming::default).title
        })
        .on_submit(|app: &mut App, _: &mut Tx| app.chat.sessions.finish_renaming())
        .on_input_key(|app: &mut App, key, _| {
            let is_escape = matches!(key.key, Key::Escape);

            if is_escape {
                app.chat.sessions.renaming = None;
            }

            is_escape
        })
}

fn session_mark(app: &App, session: &Session) -> El {
    let mark = row().child(eyes(mood(app, session), app.now, MARK));

    if session.status == Status::Waiting { mark.label("Waiting for your OK") } else { mark }
}

fn actions(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let is_open = app.popup == Some(Popup::SessionActions);
    let trigger = icon_button(
        "session actions",
        &icons::DOTS,
        "Session actions",
        is_open,
        kit,
        |app: &mut App, _: &mut Tx| app.toggle_popup(Popup::SessionActions),
    );

    Menu::new("session menu")
        .label("Session actions")
        .trigger(trigger)
        .open(is_open)
        .on_close(|app: &mut App| app.close_popup(Popup::SessionActions))
        .placement(Placement::BottomEnd)
        .item(MenuItem::new("Rename").icon(&icons::PENCIL).on_select(|app: &mut App| {
            let active = app.chat.sessions.active.clone();
            app.chat.sessions.start_renaming(&active);
        }))
        .item(MenuItem::new("Export transcript").icon(&icons::DOWNLOAD))
        .separator()
        .item(MenuItem::new("Archive").icon(&icons::ARCHIVE))
        .build(kit, layer)
}
