mod bar;
mod samples;
mod session;

use rune::TextEdit;
use rune_kit::shell::TabDragState;

use crate::shared::eyes::Work;

pub use bar::session_bar;
#[cfg(test)]
pub use session::REPLY;
pub use session::{Author, Content, Message, Session, Status};

#[derive(Default)]
struct Renaming {
    id: String,
    title: TextEdit,
}

pub struct Sessions {
    pub all: Vec<Session>,
    pub active: String,
    renaming: Option<Renaming>,
    drag: TabDragState,
}

impl Default for Sessions {
    fn default() -> Self {
        let all = samples::sessions();

        Self { active: all[0].id.clone(), all, renaming: None, drag: TabDragState::default() }
    }
}

impl Sessions {
    pub fn start(&mut self, now: f64) {
        for session in &mut self.all {
            if matches!(session.status, Status::Running | Status::Waiting) {
                session.work = Work::started_at(now);
            }
        }
    }

    pub fn tick(&mut self, now: f64) -> bool {
        self.all.iter_mut().fold(false, |has_changed, session| session.tick(now) | has_changed)
    }

    pub fn is_moving(&self, now: f64) -> bool {
        self.all.iter().any(|session| session.is_empty() || session.work.is_moving(now))
    }

    pub fn current(&self) -> Option<&Session> {
        self.all.iter().find(|session| session.id == self.active)
    }

    pub fn current_mut(&mut self) -> Option<&mut Session> {
        self.all.iter_mut().find(|session| session.id == self.active)
    }

    pub fn example(&self) -> Option<&Session> {
        self.all.iter().find(|session| session.content == Content::Example)
    }

    pub fn example_mut(&mut self) -> Option<&mut Session> {
        self.all.iter_mut().find(|session| session.content == Content::Example)
    }

    pub fn select(&mut self, id: &str) {
        self.active = id.into();
    }

    pub fn open_empty(&mut self) -> bool {
        let is_missing = !self.all.iter().any(Session::is_empty);

        if is_missing {
            self.all.push(Session::empty());
        }

        if let Some(empty) = self.all.iter().find(|session| session.is_empty()) {
            self.active = empty.id.clone();
        }

        is_missing
    }

    pub fn ask(&mut self, question: &str, now: f64) {
        let id = format!("chat-{}", self.all.len());
        let Some(session) = self.current_mut() else { return };

        if session.is_empty() {
            session.begin(id.clone(), question);
            session.ask(question, now);
            self.active = id;
        } else {
            session.ask(question, now);
        }
    }

    fn close(&mut self, id: &str) {
        self.all.retain(|session| session.id != id);

        if self.active == id {
            self.active = self.all.first().map(|session| session.id.clone()).unwrap_or_default();
        }
    }

    fn start_renaming(&mut self, id: &str) {
        let session = self.all.iter().find(|session| session.id == id);
        self.renaming = session.map(|session| Renaming {
            id: session.id.clone(),
            title: TextEdit::new(session.title.clone()),
        });
    }

    fn finish_renaming(&mut self) {
        let Some(Renaming { id, title }) = self.renaming.take() else { return };
        let title = title.text.trim();

        if let Some(session) = self.all.iter_mut().find(|session| session.id == id)
            && !title.is_empty()
        {
            session.title = title.into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_the_active_session_shows_another() {
        let mut sessions = Sessions::default();
        sessions.close("s1");
        assert_eq!(sessions.active, "s2");
    }

    #[test]
    fn renames_unless_the_new_title_is_empty() {
        let mut sessions = Sessions::default();
        let mut rename = |title: &str| {
            sessions.start_renaming("s1");
            sessions.renaming.as_mut().unwrap().title = TextEdit::new(title);
            sessions.finish_renaming();

            sessions.all[0].title.clone()
        };

        assert_eq!(rename(" Click to finish "), "Click to finish");
        assert_eq!(rename("  "), "Click to finish");
    }
}
