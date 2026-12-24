use rune::{El, Tx, el, icon, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use crate::app::App;
use crate::shared::colors::{accent, added, tint};
use crate::shared::widgets::{SMALL_ICON, chip};

const WIDTH: f32 = 146.0;
const HEIGHT: f32 = 20.0;
const SIDES: f32 = 6.0;
const GAP: f32 = 5.0;

pub fn pushing(share: f32, kit: &Kit) -> El {
    let color = accent(kit);
    let label = row()
        .absolute(0.0, 0.0)
        .size(WIDTH, HEIGHT)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(icon(&icons::ARROW_UP, SMALL_ICON).color(color))
        .child(text("Pushing 1 commit").font(kit.ty.small).color(color).nowrap());
    let bar = el().absolute(0.0, 0.0).size(WIDTH * share.clamp(0.0, 1.0), HEIGHT).fill(tint(color));

    el().size(WIDTH, HEIGHT)
        .mx(SIDES)
        .radius(kit.radius.sm)
        .clip_soft(0.0)
        .fill(tint(color))
        .role("status")
        .children([bar, label])
}

pub fn pushed(sha: &str, kit: &Kit) -> El {
    let color = added(kit);
    let sha = sha.to_owned();
    let label = text(format!("Pushed {sha}")).font(kit.ty.small).color(color).nowrap();

    chip([icon(&icons::CHECK_SMALL, SMALL_ICON).color(color), label], kit)
        .h(HEIGHT)
        .mx(SIDES)
        .fill(tint(color))
        .role("button")
        .label(format!("Pushed {sha}. Copy commit id"))
        .help("Copy commit id")
        .on_press(move |_: &mut App, tx: &mut Tx| tx.copy(sha.clone()))
}
