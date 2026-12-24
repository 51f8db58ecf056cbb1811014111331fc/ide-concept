use crate::app::App;
use crate::features::chat::Status;

#[derive(Clone, PartialEq, Debug)]
pub enum Target {
    File(&'static str),
    Line(&'static str, usize),
    Session(String, Status),
    NewSession,
    Review,
}

impl Target {
    pub fn path(&self) -> Option<&'static str> {
        match self {
            Self::File(path) | Self::Line(path, _) => Some(path),
            _ => None,
        }
    }

    pub fn verb(&self) -> &'static str {
        match self {
            Self::File(_) => "Open file",
            Self::Line(..) => "Open line",
            Self::Session(..) => "Open session",
            Self::NewSession | Self::Review => "Run command",
        }
    }
}

pub fn go_to(app: &mut App, target: &Target) {
    app.search.is_open = false;

    match target {
        Target::File(path) | Target::Line(path, _) => app.open_file(path),
        Target::Session(id, _) => app.chat.sessions.select(id),
        Target::NewSession => app.chat.new_session(app.now),
        Target::Review => app.open_changes(),
    }
}
