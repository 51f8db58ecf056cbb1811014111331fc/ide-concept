#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Activity {
    Changed { add: u32, del: u32, is_live: bool, is_new: bool },
    Read,
}

const ACTIVITY: [(&str, Activity); 5] = [
    ("src/todos.ts", Activity::Changed { add: 8, del: 3, is_live: true, is_new: false }),
    ("src/ui/item.ts", Activity::Changed { add: 3, del: 1, is_live: false, is_new: false }),
    ("test/todos.test.ts", Activity::Changed { add: 8, del: 0, is_live: false, is_new: true }),
    ("src/storage.ts", Activity::Read),
    ("src/ui/list.ts", Activity::Read),
];

#[derive(Clone, Copy)]
pub struct ChangedFile {
    pub path: &'static str,
    pub add: u32,
    pub del: u32,
    pub is_new: bool,
}

pub fn activity_of(path: &str) -> Option<Activity> {
    ACTIVITY.iter().find(|(file, _)| *file == path).map(|(_, activity)| *activity)
}

pub fn files_read() -> impl Iterator<Item = &'static str> {
    ACTIVITY.iter().filter(|(_, activity)| *activity == Activity::Read).map(|(path, _)| *path)
}

pub fn changed_files() -> impl Iterator<Item = ChangedFile> {
    ACTIVITY.iter().filter_map(|&(path, activity)| match activity {
        Activity::Changed { add, del, is_new, .. } => Some(ChangedFile { path, add, del, is_new }),
        Activity::Read => None,
    })
}
