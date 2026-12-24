use super::data::{
    PLAN_QUESTION, PLAN_REPLY, PLAN_START, REPLY, SKILL_REPLY, STORAGE_ANSWER, STORAGE_QUESTION,
};
use crate::features::git::BRANCH;
use crate::shared::eyes::Work;

const THINKING_TICKS: u32 = 26;
const PLAN_TICKS: u32 = 130;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Status {
    Idle,
    Waiting,
    Running,
    Stopped,
    Done,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Author {
    You,
    Agent,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Content {
    Example,
    Empty,
    Log(Vec<(Author, String)>),
}

pub struct Session {
    pub id: String,
    pub title: String,
    pub age: &'static str,
    pub status: Status,
    pub content: Content,
    pub work: Work,
    pub thinking_ticks: Option<u32>,
    reply: Vec<&'static str>,
}

impl Session {
    fn new(id: &str, title: &str, age: &'static str, status: Status, content: Content) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            age,
            status,
            content,
            work: Work::default(),
            thinking_ticks: None,
            reply: vec![],
        }
    }

    pub fn samples() -> Vec<Self> {
        let mut plan = Self::new(
            "s2",
            "Due dates",
            "3m",
            Status::Running,
            Content::Log(vec![
                (Author::You, PLAN_QUESTION.into()),
                (Author::Agent, PLAN_START.into()),
            ]),
        );
        plan.think(PLAN_TICKS, PLAN_REPLY);

        vec![
            Self::new("s1", "Mark as done", "1m", Status::Waiting, Content::Example),
            plan,
            Self::new(
                "s3",
                "Storage",
                "1h",
                Status::Done,
                Content::Log(vec![
                    (Author::You, STORAGE_QUESTION.into()),
                    (Author::Agent, STORAGE_ANSWER.into()),
                ]),
            ),
        ]
    }

    pub fn empty() -> Self {
        Self::new("new", "New session", "now", Status::Idle, Content::Empty)
    }

    pub fn branch(&self) -> &'static str {
        BRANCH
    }

    pub fn is_empty(&self) -> bool {
        self.content == Content::Empty
    }

    fn think(&mut self, ticks: u32, reply: &'static str) {
        self.thinking_ticks = Some(ticks);
        self.reply = reply.split(' ').rev().collect();
    }

    pub fn ask(&mut self, id: String, question: &str, now: f64) {
        let reply = if question.starts_with('/') { SKILL_REPLY } else { REPLY };
        self.id = id;
        self.title = question.into();
        self.status = Status::Running;
        self.content = Content::Log(vec![(Author::You, question.into())]);
        self.work = Work::started_at(now);
        self.think(THINKING_TICKS, reply);
    }

    pub fn ask_again(&mut self, question: &str, now: f64) {
        if let Content::Log(log) = &mut self.content {
            let reply = if question.starts_with('/') { SKILL_REPLY } else { REPLY };
            log.push((Author::You, question.into()));
            self.status = Status::Running;
            self.work = Work::started_at(now);
            self.think(THINKING_TICKS, reply);
        }
    }

    pub fn stop(&mut self, now: f64) {
        self.end(Status::Stopped, now);
    }

    fn end(&mut self, status: Status, now: f64) {
        self.status = status;
        self.work.stop(now);
    }

    pub fn tick(&mut self, now: f64) -> bool {
        if self.status != Status::Running {
            return false;
        }

        if let Some(ticks) = self.thinking_ticks.filter(|ticks| *ticks > 0) {
            self.thinking_ticks = Some(ticks - 1);
            return false;
        }

        let Content::Log(log) = &mut self.content else {
            self.end(Status::Done, now);
            return true;
        };

        if let Some(word) = self.reply.pop() {
            match log.last_mut() {
                Some((Author::Agent, text)) if self.thinking_ticks.is_none() => {
                    text.push(' ');
                    text.push_str(word);
                }
                _ => log.push((Author::Agent, word.into())),
            }
        }

        self.thinking_ticks = None;

        if self.reply.is_empty() {
            self.end(Status::Done, now);
        }

        true
    }
}
