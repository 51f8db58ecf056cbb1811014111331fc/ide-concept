mod activity;
mod badges;
mod files;
mod sample_files;

pub use activity::{Activity, ChangedFile, activity_of, changed_files, files_read};
pub use badges::{activity_badge, line_counts};
pub use files::{FOLDERS, children_of, folder_of, lines_of, name_of};
pub use sample_files::{Change, FILES, Line};

pub const NAME: &str = "todo-app";
pub const PATH: &str = "~/code/todo-app";
pub const BRANCH: &str = "mark-done";
