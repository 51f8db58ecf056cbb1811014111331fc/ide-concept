mod composer;
mod example;
mod messages;
mod panel;
mod placeholders;
mod sessions;
mod settings;
mod status;

use crate::shared::eyes::Work;
use crate::shared::run_options::RunOptions;
use composer::Composer;
use example::{Example, Permission};
use sessions::{Author, Content, Sessions};

pub use panel::chat_panel;
pub use sessions::Status;

const TICK: f64 = 0.066;
const MAX_TICKS_AT_ONCE: u32 = 8;

#[derive(Default)]
pub struct Chat {
    pub sessions: Sessions,
    pub options: RunOptions,
    pub shows_settings: bool,
    composer: Composer,
    example: Example,
    is_far_from_end: bool,
    next_tick: f64,
    opened: f64,
}

impl Chat {
    pub fn start(&mut self, now: f64) {
        self.next_tick = now + TICK;
        self.opened = now;
        self.sessions.start(now);
    }

    pub fn advance(&mut self, now: f64) -> bool {
        let mut has_changed = false;

        for _ in 0..MAX_TICKS_AT_ONCE {
            if now < self.next_tick {
                return has_changed;
            }

            self.next_tick += TICK;
            has_changed |= self.sessions.tick(now);
        }

        self.next_tick = now + TICK;
        has_changed
    }

    pub fn is_moving(&self, now: f64) -> bool {
        self.sessions.is_moving(now)
    }

    pub fn example_note(&self) -> Option<&'static str> {
        match self.sessions.example()?.status {
            Status::Waiting => Some("waiting for approval"),
            Status::Running => Some("running"),
            _ => None,
        }
    }

    pub fn finish_example(&mut self) {
        self.example.permission = Some(Permission::Once);

        if let Some(session) = self.sessions.example_mut() {
            session.status = Status::Done;
            session.work = Work::default();
        }
    }

    pub fn new_session(&mut self, now: f64) {
        if self.sessions.open_empty() {
            self.opened = now;
        }
    }

    pub fn stop(&mut self, now: f64) {
        if let Some(session) = self.sessions.current_mut() {
            session.stop(now);
        }
    }

    fn is_running(&self) -> bool {
        self.sessions.current().is_some_and(|session| session.is_running())
    }

    fn send(&mut self, now: f64) {
        let question = self.composer.take_question();

        if !question.is_empty() {
            self.sessions.ask(&question, now);
        }
    }

    fn queue(&mut self) {
        let text = self.composer.take_text();

        if text.is_empty() {
            return;
        }

        match self.sessions.current_mut().map(|session| &mut session.content) {
            Some(Content::Log(log)) => log.push((Author::You, text)),
            _ => self.example.queued.push(text),
        }
    }

    fn answer(&mut self, permission: Permission) {
        self.example.permission = Some(permission);

        if let Some(session) = self.sessions.current_mut() {
            session.run_command();
        }
    }
}

#[cfg(test)]
mod tests {
    use rune::TextEdit;

    use super::sessions::REPLY;
    use super::*;

    fn run(chat: &mut Chat, seconds: f64) {
        for step in 0..(seconds / TICK) as u32 {
            chat.advance(f64::from(step) * TICK);
        }
    }

    #[test]
    fn example_finishes_after_permission() {
        let mut chat = Chat::default();
        chat.start(0.0);
        assert!(chat.is_running());

        chat.answer(Permission::Once);
        run(&mut chat, 3.0);
        assert!(!chat.is_running());
        assert_eq!(chat.example_note(), None);
    }

    #[test]
    fn new_session_replies_word_by_word() {
        let mut chat = Chat::default();
        chat.start(0.0);
        chat.new_session(0.0);
        chat.composer.text = TextEdit::new("Clear the finished ones");
        chat.send(0.0);
        assert!(chat.is_running());

        run(&mut chat, 6.0);
        let session = chat.sessions.current().unwrap();
        let Content::Log(log) = &session.content else { panic!() };
        assert_eq!(session.title, "Clear the finished ones");
        assert_eq!(log[1].1, REPLY);
        assert_eq!(session.status, Status::Done);
    }
}
