mod changes_button;
mod checkpoint;
mod commit_panel;
mod no_git;

use std::collections::HashSet;

use rune::TextEdit;

use super::activity::{ACTIVITY, Activity};

pub use changes_button::changes_button;
pub use checkpoint::checkpoint_card;
pub use no_git::no_git_button;

pub const BRANCH: &str = "mark-done";
const PUSH_SECONDS: f64 = 1.6;
const PUSHED_SECONDS: f64 = 3.0;
const SHA_LENGTH: usize = 7;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Phase {
    #[default]
    Dirty,
    Committed,
    Pushing {
        since: f64,
    },
    Pushed {
        since: f64,
    },
    Clean,
}

pub struct Git {
    pub phase: Phase,
    pub message: TextEdit,
    sha: String,
    excluded: HashSet<&'static str>,
    pushes_too: bool,
    options_open: bool,
}

impl Default for Git {
    fn default() -> Self {
        Self {
            phase: Phase::Dirty,
            message: TextEdit::new(""),
            sha: String::new(),
            excluded: HashSet::new(),
            pushes_too: true,
            options_open: false,
        }
    }
}

#[derive(Clone, Copy)]
pub struct ChangedFile {
    pub path: &'static str,
    add: u32,
    del: u32,
    pub is_new: bool,
}

pub fn changed_files() -> impl Iterator<Item = ChangedFile> {
    ACTIVITY.iter().filter_map(|&(path, activity)| match activity {
        Activity::Changed { add, del, is_new, .. } => Some(ChangedFile { path, add, del, is_new }),
        Activity::Read => None,
    })
}

impl Git {
    fn included(&self) -> impl Iterator<Item = ChangedFile> {
        changed_files().filter(|file| !self.excluded.contains(file.path))
    }

    fn can_commit(&self) -> bool {
        !self.message.text.trim().is_empty() && self.included().next().is_some()
    }

    fn toggle(&mut self, path: &'static str) {
        if !self.excluded.remove(path) {
            self.excluded.insert(path);
        }
    }

    fn commit(&mut self, now: f64) {
        if self.can_commit() {
            self.phase = Phase::Committed;
            self.sha = made_up_sha(&self.message.text, now);
        }
    }

    fn commit_and_push(&mut self, now: f64) {
        self.commit(now);
        self.push(now);
    }

    fn push(&mut self, now: f64) {
        if self.phase == Phase::Committed {
            self.phase = Phase::Pushing { since: now };
        }
    }

    fn undo(&mut self) {
        self.phase = Phase::Dirty;
    }

    pub fn is_busy(&self) -> bool {
        matches!(self.phase, Phase::Pushing { .. } | Phase::Pushed { .. })
    }

    pub fn advance(&mut self, now: f64) -> bool {
        self.phase = match self.phase {
            Phase::Pushing { since } if now - since >= PUSH_SECONDS => Phase::Pushed { since: now },
            Phase::Pushed { since } if now - since >= PUSHED_SECONDS => Phase::Clean,
            _ => return false,
        };

        true
    }
}

fn made_up_sha(message: &str, now: f64) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    (message, now.to_bits()).hash(&mut hasher);
    let mut sha = format!("{:016x}", hasher.finish());
    sha.truncate(SHA_LENGTH);

    sha
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commits_only_with_a_message_and_a_file() {
        let mut git = Git::default();
        git.commit_and_push(0.0);
        assert_eq!(git.phase, Phase::Dirty);

        git.message = TextEdit::new("Mark todos as done");
        changed_files().for_each(|file| git.toggle(file.path));
        git.commit(0.0);
        assert_eq!(git.phase, Phase::Dirty);

        git.toggle("src/todos.ts");
        git.commit_and_push(1.0);
        assert_eq!(git.phase, Phase::Pushing { since: 1.0 });
        assert_eq!(git.sha.len(), SHA_LENGTH);
    }

    #[test]
    fn push_finishes_by_itself() {
        let mut git = Git { phase: Phase::Pushing { since: 0.0 }, ..Git::default() };
        assert!(!git.advance(1.0));
        assert!(git.advance(1.7));
        assert_eq!(git.phase, Phase::Pushed { since: 1.7 });
        assert!(git.advance(5.0));
        assert_eq!(git.phase, Phase::Clean);
    }
}
