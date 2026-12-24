use rune::{El, el, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use super::activity::{Activity, activity_of};
use crate::shared::colors::{accent, added, modified};
use crate::shared::widgets::{muted, small_icon};

const COUNT_GAP: f32 = 4.0;
const LIVE_DOT: f32 = 6.0;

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

fn live_dot(kit: &Kit) -> El {
    el().size(LIVE_DOT, LIVE_DOT)
        .radius(LIVE_DOT / 2.0)
        .fill(accent(kit))
        .label("The agent is editing")
}
