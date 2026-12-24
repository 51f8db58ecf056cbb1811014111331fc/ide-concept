use rune::{El, Icon, icon};
use rune_kit::Kit;
use rune_theme_opencode::tree_icons;

const FILE_ICON: f32 = 14.0;

pub fn file_icon(path: &str, kit: &Kit) -> El {
    let file_type = tree_icons::file(path);

    icon(file_type.icon(), FILE_ICON).color(file_type.color(kit.dark)).a11y_hidden()
}

pub static FOLD_ALL: Icon = Icon {
    name: "fold-all",
    view: 20.0,
    body: r#"<path d="M6.5 3.5 10 7l3.5-3.5M6.5 16.5 10 13l3.5 3.5" stroke="currentColor" fill="none"/>"#,
};

pub static UNFOLD_ALL: Icon = Icon {
    name: "unfold-all",
    view: 20.0,
    body: r#"<path d="M6.5 7 10 3.5 13.5 7M6.5 13l3.5 3.5 3.5-3.5" stroke="currentColor" fill="none"/>"#,
};

pub static ARROW_DOWN: Icon = Icon {
    name: "arrow-down",
    view: 20.0,
    body: r#"<path d="M10 3.5v13M5 11.5l5 5 5-5" stroke="currentColor" fill="none"/>"#,
};

pub static CLOCK: Icon = Icon {
    name: "clock",
    view: 20.0,
    body: r#"<circle cx="10" cy="10" r="7.5" stroke="currentColor" fill="none"/><path d="M10 5.5V10l3 2" stroke="currentColor" fill="none"/>"#,
};

pub static SKILL: Icon = Icon {
    name: "skill",
    view: 20.0,
    body: r#"<path d="M10 5.5C8.4 4.2 5.9 3.7 2.5 3.9v11.4c3.4-.2 5.9.3 7.5 1.6 1.6-1.3 4.1-1.8 7.5-1.6V3.9C14.1 3.7 11.6 4.2 10 5.5ZM10 5.5v11.4" stroke-linejoin="round" stroke="currentColor" fill="none"/>"#,
};
