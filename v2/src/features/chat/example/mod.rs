mod edits;
mod limit;
mod permission;
mod queued;
mod restore;
mod steps;
mod tasks;
mod view;

use std::collections::HashSet;

use restore::Restore;
use steps::StepGroup;

pub use permission::Permission;
pub use restore::restore_dialog;
pub use view::example;

const FIRST_QUEUED: &str = "Then let me delete a todo";

pub struct Example {
    pub permission: Option<Permission>,
    pub queued: Vec<String>,
    open_groups: HashSet<StepGroup>,
    restore: Restore,
}

impl Default for Example {
    fn default() -> Self {
        Self {
            permission: None,
            queued: vec![FIRST_QUEUED.into()],
            open_groups: HashSet::from([StepGroup::Edit]),
            restore: Restore::default(),
        }
    }
}
