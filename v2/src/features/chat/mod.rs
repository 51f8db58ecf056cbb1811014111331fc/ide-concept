mod composer;
pub mod data;
mod example;
mod log;
mod mood;
mod panel;
mod restore;
mod session;
mod session_bar;
mod session_settings;
mod states;
mod steps;

use std::collections::HashSet;

use rune::TextEdit;
use rune_kit::shell::TabDragState;

use crate::shared::eyes::Work;
use data::{AGENTS, AUTO, MODELS, PERMISSIONS};
use restore::Restore;

pub use panel::chat_panel;
pub use session::{Content, Session, Status};

const TICK: f64 = 0.066;
const MAX_TICKS_AT_ONCE: u32 = 8;
const RUN_TICKS: u32 = 20;
const FIRST_QUEUED: &str = "Then let me delete a todo";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Permission {
    Once,
    Always,
    Denied,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum StepGroup {
    Explore,
    Edit,
    Tasks,
    Run,
}

pub struct Composer {
    pub text: TextEdit,
    pub skill: Option<String>,
    pub model: &'static str,
    pub permission_mode: &'static str,
    reasoning: usize,
    agent: usize,
    picked: usize,
    dismissed: Option<String>,
}

pub struct Chat {
    pub sessions: Vec<Session>,
    pub active: String,
    pub composer: Composer,
    pub shows_settings: bool,
    permission: Option<Permission>,
    open_groups: HashSet<StepGroup>,
    queued: Vec<String>,
    restore: Restore,
    renaming: Option<(String, TextEdit)>,
    drag: TabDragState,
    is_far_from_end: bool,
    open_select: Option<&'static str>,
    next_tick: f64,
    opened: f64,
}

impl Default for Chat {
    fn default() -> Self {
        Self {
            sessions: Session::samples(),
            active: "s1".into(),
            composer: Composer {
                text: TextEdit::new(""),
                skill: None,
                model: MODELS[AUTO],
                permission_mode: PERMISSIONS[0].0,
                reasoning: AUTO,
                agent: AUTO,
                picked: 0,
                dismissed: None,
            },
            shows_settings: false,
            permission: None,
            open_groups: HashSet::from([StepGroup::Edit]),
            queued: vec![FIRST_QUEUED.into()],
            restore: Restore::default(),
            renaming: None,
            drag: TabDragState::default(),
            is_far_from_end: false,
            open_select: None,
            next_tick: 0.0,
            opened: 0.0,
        }
    }
}

impl Chat {
    pub fn start(&mut self, now: f64) {
        self.next_tick = now + TICK;
        self.opened = now;

        for session in &mut self.sessions {
            if matches!(session.status, Status::Running | Status::Waiting) {
                session.work = Work::started_at(now);
            }
        }
    }

    pub fn advance(&mut self, now: f64) -> bool {
        let mut has_changed = false;

        for _ in 0..MAX_TICKS_AT_ONCE {
            if now < self.next_tick {
                return has_changed;
            }

            self.next_tick += TICK;

            for session in &mut self.sessions {
                has_changed |= session.tick(now);
            }
        }

        self.next_tick = now + TICK;
        has_changed
    }

    pub fn is_moving(&self, now: f64) -> bool {
        self.sessions.iter().any(|session| session.is_empty() || session.work.is_moving(now))
    }

    pub fn current(&self) -> Option<&Session> {
        self.sessions.iter().find(|session| session.id == self.active)
    }

    fn current_mut(&mut self) -> Option<&mut Session> {
        self.sessions.iter_mut().find(|session| session.id == self.active)
    }

    fn is_running(&self) -> bool {
        self.current().is_some_and(|session| match session.content {
            Content::Example => matches!(session.status, Status::Running | Status::Waiting),
            Content::Empty => false,
            Content::Log(_) => session.status == Status::Running,
        })
    }

    pub fn example_note(&self) -> Option<&'static str> {
        let example = self.sessions.iter().find(|session| session.content == Content::Example)?;

        match example.status {
            Status::Waiting => Some("waiting for approval"),
            Status::Running => Some("running"),
            _ => None,
        }
    }

    pub fn finish_example(&mut self) {
        self.permission = Some(Permission::Once);
        self.sessions.iter_mut().filter(|session| session.content == Content::Example).for_each(
            |session| {
                session.status = Status::Done;
                session.work = Work::default();
            },
        );
    }

    pub fn select(&mut self, id: &str) {
        self.active = id.into();
    }

    pub fn new_session(&mut self, now: f64) {
        let id = match self.sessions.iter().find(|session| session.is_empty()) {
            Some(empty) => empty.id.clone(),
            None => {
                self.sessions.push(Session::empty());
                self.opened = now;
                self.sessions[self.sessions.len() - 1].id.clone()
            }
        };
        self.active = id;
    }

    fn send(&mut self, now: f64) {
        let text = self.composer.text.text.trim();
        let question = match self.composer.skill.take() {
            Some(skill) => format!("/{skill} {text}").trim().to_owned(),
            None => text.to_owned(),
        };
        self.composer.text.replace_text("");
        let id = format!("chat-{}", self.sessions.len());

        if question.is_empty() {
            return;
        }

        match self.current_mut() {
            Some(session) if session.is_empty() => {
                session.ask(id.clone(), &question, now);
                self.active = id;
            }
            Some(session) => session.ask_again(&question, now),
            None => {}
        }
    }

    fn queue(&mut self) {
        let text = self.composer.text.text.trim().to_owned();
        self.composer.text.replace_text("");

        if text.is_empty() {
            return;
        }

        if let Some(Session { content: Content::Log(log), .. }) = self.current_mut() {
            log.push((session::Author::You, text));
        } else {
            self.queued.push(text);
        }
    }

    pub fn stop(&mut self, now: f64) {
        if let Some(session) = self.current_mut() {
            session.stop(now);
        }
    }

    fn answer(&mut self, permission: Permission) {
        self.permission = Some(permission);

        if let Some(session) = self.current_mut()
            && session.status == Status::Waiting
        {
            session.status = Status::Running;
            session.thinking_ticks = Some(RUN_TICKS);
        }
    }

    fn close(&mut self, id: &str) {
        self.sessions.retain(|session| session.id != id);

        if self.active == id {
            self.active =
                self.sessions.first().map(|session| session.id.clone()).unwrap_or_default();
        }
    }

    fn start_renaming(&mut self, id: &str) {
        if let Some(session) = self.sessions.iter().find(|session| session.id == id) {
            self.renaming = Some((session.id.clone(), TextEdit::new(session.title.clone())));
        }
    }

    fn finish_renaming(&mut self) {
        let Some((id, edit)) = self.renaming.take() else { return };
        let title = edit.text.trim();

        if let Some(session) = self.sessions.iter_mut().find(|session| session.id == id)
            && !title.is_empty()
        {
            session.title = title.into();
        }
    }

    fn agent_hint(&self) -> &'static str {
        AGENTS[self.composer.agent].1
    }
}

impl Composer {
    fn skill_query(&self) -> Option<&str> {
        let text = &self.text.text;

        if self.skill.is_some() || self.dismissed.as_ref() == Some(text) {
            return None;
        }

        let (before, query) = text.rsplit_once('/')?;
        let starts_a_word = before.is_empty() || before.ends_with(char::is_whitespace);
        let is_name = query.chars().all(|letter| letter.is_alphanumeric() || "_-".contains(letter));

        (starts_a_word && is_name).then_some(query)
    }

    fn choose_skill(&mut self, name: &str) {
        let kept = self.text.text.rsplit_once('/').map_or("", |(before, _)| before).to_owned();
        self.text.replace_text(&kept);
        self.skill = Some(name.into());
        self.picked = 0;
    }
}

#[cfg(test)]
mod tests {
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
        let session = chat.current().unwrap();
        let Content::Log(log) = &session.content else { panic!() };
        assert_eq!(session.title, "Clear the finished ones");
        assert_eq!(log[1].1, data::REPLY);
        assert_eq!(session.status, Status::Done);
    }

    #[test]
    fn finds_the_skill_being_typed() {
        let mut composer = Chat::default().composer;
        let query = |composer: &mut Composer, text: &str| {
            composer.text = TextEdit::new(text);
            composer.skill_query().map(str::to_owned)
        };

        assert_eq!(query(&mut composer, "/rel"), Some("rel".into()));
        assert_eq!(query(&mut composer, "please /"), Some("".into()));
        assert_eq!(query(&mut composer, "src/todos"), None);
        assert_eq!(query(&mut composer, "/rel notes"), None);

        composer.text = TextEdit::new("now /rel");
        composer.choose_skill("release-notes");
        assert_eq!(composer.text.text, "now ");
        assert_eq!(composer.skill_query(), None);
    }

    #[test]
    fn closing_the_active_session_shows_another() {
        let mut chat = Chat::default();
        chat.close("s1");
        assert_eq!(chat.active, "s2");
    }
}
