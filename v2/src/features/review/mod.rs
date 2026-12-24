mod diff;
mod file;
mod hunk;
mod lines;
mod toolbar;
mod view;

use std::collections::HashMap;

pub use view::diff_view;

use diff::hunks;

#[derive(Clone, Copy, Default, PartialEq)]
enum Scope {
    #[default]
    Session,
    Turn,
    Branch,
    Unstaged,
}

impl Scope {
    const ALL: [Self; 4] = [Self::Session, Self::Turn, Self::Branch, Self::Unstaged];

    fn title(self) -> &'static str {
        match self {
            Self::Session => "This session",
            Self::Turn => "Last turn only",
            Self::Branch => "Branch vs main",
            Self::Unstaged => "Unstaged",
        }
    }

    fn note(self) -> Option<&'static str> {
        match self {
            Self::Session => None,
            Self::Turn => Some("The last turn only touched this file."),
            Self::Branch => Some("Nothing else differs from main yet."),
            Self::Unstaged => Some("All of these changes are unstaged."),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
enum Answer {
    #[default]
    Pending,
    Kept,
    Undone,
}

#[derive(Default)]
pub struct Review {
    scope: Scope,
    hides_whitespace: bool,
    is_split: bool,
    is_viewed: bool,
    answers: HashMap<usize, Answer>,
}

impl Review {
    fn answer(&self, hunk: usize) -> Answer {
        self.answers.get(&hunk).copied().unwrap_or_default()
    }

    fn answer_all(&mut self, answer: Answer) {
        let changed = hunks(self.hides_whitespace).into_iter().filter(|hunk| hunk.is_changed);
        self.answers = changed.map(|hunk| (hunk.id, answer)).collect();
    }

    fn count(&self, answer: Answer) -> usize {
        hunks(self.hides_whitespace)
            .iter()
            .filter(|hunk| hunk.is_changed && self.answer(hunk.id) == answer)
            .count()
    }
}
