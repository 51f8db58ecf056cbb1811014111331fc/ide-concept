use rune::{El, Icon, icon};
use rune_kit::Kit;
use rune_theme_opencode::tree_icons;

const FILE_ICON: f32 = 14.0;

pub fn file_icon(path: &str, kit: &Kit) -> El {
    let file_type = tree_icons::file(path);

    icon(file_type.icon(), FILE_ICON).color(file_type.color(kit.dark)).a11y_hidden()
}

// From Pierre (github.com/pierrecomputer/icons), licence in assets/icons/LICENSE.
// Changed to take the text colour, and some are turned to point another way.
// The agent icon is Pierre's rounded square with Bo's eyes inside.
macro_rules! pierre {
    ($($name:ident = $file:literal,)*) => {
        $(pub static $name: Icon =
            Icon::svg($file, include_str!(concat!("../../assets/icons/", $file, ".svg")));)*
    };
}

pierre! {
    AGENT = "agent",
    ARCHIVE = "box-tape",
    ARROW_DOWN = "arrow-down",
    ARROW_LEFT = "arrow-left",
    ARROW_RIGHT = "arrow-right",
    ARROW_UP = "arrow-up",
    BRANCH = "branch",
    CHECK = "check",
    CHECK_ALL = "check-check",
    CHECKLIST = "list-check",
    CHEVRON_DOWN = "chevron-down",
    CHEVRON_LEFT = "chevron-left",
    CHEVRON_RIGHT = "chevron-right",
    CHEVRON_UP = "chevron-up",
    CIRCLE_CLOSE = "circle-x",
    CLOCK = "clock-arrow",
    CLOSE = "x",
    CODE = "code",
    CODE_LINES = "code-block",
    COMMAND = "terminal-bash",
    COMMENT = "comment",
    COMMIT = "commit-arrow",
    COPY = "copy",
    DOTS = "ellipsis",
    DOWNLOAD = "download",
    EYE = "eye",
    FILE = "file-text",
    FILE_TREE = "file-tree",
    FILTER = "filter",
    FOLDER = "folder",
    FOLDER_PLUS = "folder-plus",
    FOLD_ALL = "chevrons-close",
    GEAR = "gear",
    GITHUB = "github",
    IMAGE = "image",
    LAYERS = "layers",
    MERGED = "merged",
    PENCIL = "pencil",
    PLUS = "plus",
    REFRESH = "refresh",
    REVIEW = "diffstat",
    SEARCH = "search",
    SIDEBAR = "sidebar-left",
    SIDE_BY_SIDE = "sidebar-right",
    SKILL = "extensions",
    SPLIT = "diff-split",
    STOP = "squircle",
    SWITCHES = "switches",
    TERMINAL = "terminal",
    TEXT_WRAP = "word-wrap",
    TRASH = "trash",
    UNDO = "reply",
    UNFOLD_ALL = "chevrons",
    WORKFLOW = "workflow",
}
