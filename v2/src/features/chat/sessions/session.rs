use crate::shared::eyes::Work;

const THINKING_TICKS: u32 = 26;
const COMMAND_TICKS: u32 = 20;
const SKILL_REPLY: &str = "I added this to `CHANGELOG.md`: \"Click a todo to mark it as done.\"";
pub const REPLY: &str =
    "I'll add a Clear button to `list.ts` that removes the finished todos and saves the rest.";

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

pub type Message = (Author, String);

#[derive(Clone, PartialEq, Debug)]
pub enum Content {
    Example,
    Empty,
    Log(Vec<Message>),
}

pub struct Session {
    pub id: String,
    pub title: String,
    pub age: &'static str,
    pub status: Status,
    pub content: Content,
    pub work: Work,
    thinking_ticks: Option<u32>,
    reply: Vec<&'static str>,
}

impl Session {
    pub fn new(id: &str, title: &str, age: &'static str, status: Status, content: Content) -> Self {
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

    pub fn empty() -> Self {
        Self::new("new", "New session", "now", Status::Idle, Content::Empty)
    }

    pub fn is_empty(&self) -> bool {
        self.content == Content::Empty
    }

    pub fn is_thinking(&self) -> bool {
        self.thinking_ticks.is_some()
    }

    pub fn is_running(&self) -> bool {
        match self.content {
            Content::Example => matches!(self.status, Status::Running | Status::Waiting),
            Content::Empty => false,
            Content::Log(_) => self.status == Status::Running,
        }
    }

    pub fn think(&mut self, ticks: u32, reply: &'static str) {
        self.thinking_ticks = Some(ticks);
        self.reply = reply.split(' ').rev().collect();
    }

    pub fn begin(&mut self, id: String, title: &str) {
        self.id = id;
        self.title = title.into();
        self.content = Content::Log(vec![]);
    }

    pub fn ask(&mut self, question: &str, now: f64) {
        if let Content::Log(log) = &mut self.content {
            log.push((Author::You, question.into()));
            self.status = Status::Running;
            self.work = Work::started_at(now);
            self.think(THINKING_TICKS, if question.starts_with('/') { SKILL_REPLY } else { REPLY });
        }
    }

    pub fn run_command(&mut self) {
        if self.status == Status::Waiting {
            self.status = Status::Running;
            self.thinking_ticks = Some(COMMAND_TICKS);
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

        let is_first_word = self.thinking_ticks.take().is_some();

        if let Some(word) = self.reply.pop() {
            match log.last_mut() {
                Some((Author::Agent, text)) if !is_first_word => {
                    text.push(' ');
                    text.push_str(word);
                }
                _ => log.push((Author::Agent, word.into())),
            }
        }

        if self.reply.is_empty() {
            self.end(Status::Done, now);
        }

        true
    }
}
