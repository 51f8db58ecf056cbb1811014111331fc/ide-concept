use rune::{El, Icon, col, icon, row};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use super::heading;
use crate::app::App;
use crate::shared::colors::added;
use crate::shared::eyes::{Mood, eyes};
use crate::shared::widgets::{SMALL_ICON, card, label, line, muted, tile};

const EYES: f32 = 48.0;
const ROW: f32 = 52.0;
const GAP: f32 = 12.0;

pub fn welcome(app: &App, kit: &Kit) -> Vec<El> {
    let facts = card(kit)
        .child(info("OpenCode is installed", "The agent runs through OpenCode 1.19.3", true, kit))
        .child(line(kit))
        .child(info("Open projects from a terminal", "ide .  or  ide ~/code/app", false, kit));

    vec![
        eyes(Mood::Resting, app.now, EYES),
        heading(
            "Welcome",
            "The agent works in your project, and you review and commit its changes.",
            kit,
        ),
        facts,
    ]
}

fn info(title: &str, hint: &str, is_done: bool, kit: &Kit) -> El {
    let (image, color): (&'static Icon, _) = if is_done {
        (&icons::CHECK_SMALL, added(kit))
    } else {
        (&icons::CONSOLE, kit.c.icon_muted)
    };

    row()
        .w_full()
        .h(ROW)
        .px(GAP)
        .gap(GAP)
        .center_y()
        .child(tile(icon(image, SMALL_ICON).color(color).a11y_hidden(), kit))
        .child(col().child(label(title, kit)).child(muted(hint, kit)))
}
