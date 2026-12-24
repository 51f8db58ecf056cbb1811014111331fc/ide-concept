use rune::TextEdit;

use super::{App, Connection, Layout, ModelStatus, Popup};
use crate::features::chat::data::MODELS;
use crate::features::editor::CHANGES;

type Scene = (&'static str, fn(&mut App));

pub const SCENES: &[Scene] = &[
    ("workspace", |app| {
        app.open_demo();
    }),
    ("code", |app| app.open_demo().layout = Layout::Code),
    ("chat", |app| app.open_demo().layout = Layout::Chat),
    ("review", |app| app.open_demo().open_file(CHANGES)),
    ("commit", |app| app.open_demo().popup = Some(Popup::Changes)),
    ("quick-open", |app| app.open_demo().popup = Some(Popup::QuickOpen)),
    ("session-settings", |app| app.open_demo().chat.shows_settings = true),
    ("new-session", |app| app.open_demo().chat.new_session(0.0)),
    ("done", |app| app.open_demo().chat.finish_example()),
    ("stopped", |app| app.open_demo().chat.stop(0.0)),
    ("search", |app| {
        app.open_demo().open_search();
        app.search.query = TextEdit::new("todo");
    }),
    ("agents", |app| app.open_demo().agents.is_open = true),
    ("settings", |app| app.open_demo().settings.is_open = true),
    ("terminal", |app| {
        app.open_demo().terminal.is_open = true;
        app.terminal.run("npm test");
    }),
    ("intro", |_| {}),
    ("onboarding", |app| {
        app.start.step = Some(0);
    }),
    ("starting", |app| app.open_demo().connection = Connection::Starting),
    ("reconnecting", |app| app.open_demo().connection = Connection::Reconnecting),
    ("limited", |app| show_model(app, ModelStatus::Limited)),
    ("model-gone", |app| show_model(app, ModelStatus::Gone)),
    ("no-git", |app| app.open_demo().has_git = false),
];

fn show_model(app: &mut App, status: ModelStatus) {
    app.open_demo().chat.composer.model = MODELS[1];
    app.model_status = status;
}
