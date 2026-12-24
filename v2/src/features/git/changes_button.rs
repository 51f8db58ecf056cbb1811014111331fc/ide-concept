use rune::{El, Tx, col, el, row, text};
use rune_kit::{Kit, Placement, Popover};
use rune_theme_opencode::icons;

use super::commit_panel::{commit_panel, push_panel};
use super::{PUSH_SECONDS, Phase, changed_files};
use crate::app::{App, Popup};
use crate::shared::colors::{accent, added, tint};
use crate::shared::widgets::{SMALL_ICON, chip, muted, small_icon};

const PANEL_WIDTH: f32 = 380.0;
const PANEL_PADDING: f32 = 6.0;
const HEIGHT: f32 = 24.0;
const SIDES: f32 = 6.0;
const GAP: f32 = 5.0;
const PROGRESS_WIDTH: f32 = 146.0;
const PROGRESS_HEIGHT: f32 = 20.0;

pub fn changes_button(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    match app.git.phase {
        Phase::Dirty | Phase::Committed => button(app, kit, layer),
        Phase::Pushing { since } => pushing(((app.now - since) / PUSH_SECONDS) as f32, kit),
        Phase::Pushed { .. } => pushed(app, kit),
        Phase::Clean => row()
            .h(HEIGHT)
            .px(SIDES)
            .gap(GAP)
            .center_y()
            .children([small_icon(&icons::CHECK, kit), muted("Clean", kit)]),
    }
}

fn button(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let is_open = app.popup == Some(Popup::Changes);
    let is_committed = app.git.phase == Phase::Committed;
    let (mark, name) = if is_committed {
        (Some(small_icon(&icons::ARROW_UP, kit)), "1 to push".to_owned())
    } else {
        (None, format!("{} changes", changed_files().count()))
    };
    let trigger = row()
        .h(HEIGHT)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .radius(kit.radius.md)
        .hover_fill(kit.c.hover)
        .role("button")
        .label(name.clone())
        .help("Commit and push")
        .expanded(is_open)
        .children(mark)
        .child(muted(name, kit))
        .on_press(|app: &mut App, _: &mut Tx| app.toggle_popup(Popup::Changes));
    let trigger = if is_open { trigger.fill(kit.c.layer_03) } else { trigger };
    let mut menus = vec![];
    let content = match (is_open, is_committed) {
        (false, _) => el(),
        (true, true) => push_panel(app, kit),
        (true, false) => commit_panel(app, kit, &mut menus),
    };

    let button = Popover::new("changes")
        .label("Commit and push")
        .trigger(trigger)
        .open(is_open)
        .on_close(|app: &mut App| app.close_popup(Popup::Changes))
        .placement(Placement::BottomStart)
        .width(PANEL_WIDTH)
        .padding(PANEL_PADDING)
        .child(col().w_full().child(content))
        .build(kit, layer);
    layer.extend(menus);

    button
}

fn pushing(share: f32, kit: &Kit) -> El {
    let color = accent(kit);
    let label = row()
        .absolute(0.0, 0.0)
        .size(PROGRESS_WIDTH, PROGRESS_HEIGHT)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(rune::icon(&icons::ARROW_UP, SMALL_ICON).color(color))
        .child(text("Pushing 1 commit").font(kit.ty.small).color(color).nowrap());
    let bar = el()
        .absolute(0.0, 0.0)
        .size(PROGRESS_WIDTH * share.clamp(0.0, 1.0), PROGRESS_HEIGHT)
        .fill(tint(color));

    el().size(PROGRESS_WIDTH, PROGRESS_HEIGHT)
        .mx(SIDES)
        .radius(kit.radius.sm)
        .clip_soft(0.0)
        .fill(tint(color))
        .role("status")
        .children([bar, label])
}

fn pushed(app: &App, kit: &Kit) -> El {
    let color = added(kit);
    let sha = app.git.sha.clone();
    let label = text(format!("Pushed {sha}")).font(kit.ty.small).color(color).nowrap();

    chip([rune::icon(&icons::CHECK_SMALL, SMALL_ICON).color(color), label], kit)
        .h(PROGRESS_HEIGHT)
        .mx(SIDES)
        .fill(tint(color))
        .role("button")
        .label(format!("Pushed {sha}. Copy commit id"))
        .help("Copy commit id")
        .on_press(move |_: &mut App, tx: &mut Tx| tx.copy(sha.clone()))
}
