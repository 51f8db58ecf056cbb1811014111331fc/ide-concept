use rune::{El, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use crate::shared::colors::{accent, added, modified};
use crate::shared::widgets::{muted, small_icon};

const COUNT_GAP: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Activity {
    Changed { add: u32, del: u32, is_live: bool, is_new: bool },
    Read,
}

pub const ACTIVITY: [(&str, Activity); 5] = [
    ("src/todos.ts", Activity::Changed { add: 8, del: 3, is_live: true, is_new: false }),
    ("src/ui/item.ts", Activity::Changed { add: 3, del: 1, is_live: false, is_new: false }),
    ("test/todos.test.ts", Activity::Changed { add: 8, del: 0, is_live: false, is_new: true }),
    ("src/storage.ts", Activity::Read),
    ("src/ui/list.ts", Activity::Read),
];

pub fn activity_of(path: &str) -> Option<Activity> {
    ACTIVITY.iter().find(|(file, _)| *file == path).map(|(_, activity)| *activity)
}

pub fn files_read() -> impl Iterator<Item = &'static str> {
    ACTIVITY.iter().filter(|(_, activity)| *activity == Activity::Read).map(|(path, _)| *path)
}

pub fn line_counts(add: u32, del: u32, kit: &Kit) -> El {
    let removed = (del > 0).then(|| muted(format!("−{del}"), kit));

    row().gap(COUNT_GAP).child(muted(format!("+{add}"), kit)).children(removed)
}

pub fn activity_badge(path: &str, kit: &Kit) -> Option<El> {
    Some(match activity_of(path)? {
        Activity::Read => small_icon(&icons::EYE, kit).help("Read by the agent"),
        Activity::Changed { is_live, is_new, .. } => row()
            .gap(COUNT_GAP)
            .center_y()
            .children(is_live.then(|| live_dot(kit)))
            .child(change_letter(is_new, kit)),
    })
}

fn change_letter(is_new: bool, kit: &Kit) -> El {
    let (letter, name, color) =
        if is_new { ("A", "Added", added(kit)) } else { ("M", "Modified", modified(kit)) };

    text(letter).font(kit.ty.small).color(color).label(name)
}

pub fn live_dot(kit: &Kit) -> El {
    const SIZE: f32 = 6.0;

    rune::el().size(SIZE, SIZE).radius(SIZE / 2.0).fill(accent(kit)).label("The agent is editing")
}
