use rune::{El, Tx, col, el, row};
use rune_kit::{Kit, Placement, Popover};
use rune_theme_opencode::icons;

use super::commit_panel::commit_panel;
use super::push_panel::push_panel;
use super::push_status::{pushed, pushing};
use super::{PUSH_SECONDS, Phase};
use crate::app::{App, Popup};
use crate::project::changed_files;
use crate::shared::widgets::{muted, small_icon};

const PANEL_WIDTH: f32 = 380.0;
const PANEL_PADDING: f32 = 6.0;
const HEIGHT: f32 = 24.0;
const SIDES: f32 = 6.0;
const GAP: f32 = 5.0;

pub fn changes_button(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    match app.git.phase {
        Phase::Dirty | Phase::Committed => button(app, kit, layer),
        Phase::Pushing { since } => pushing(((app.now - since) / PUSH_SECONDS) as f32, kit),
        Phase::Pushed { .. } => pushed(&app.git.sha, kit),
        Phase::Clean => clean(kit),
    }
}

fn clean(kit: &Kit) -> El {
    row()
        .h(HEIGHT)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .children([small_icon(&icons::CHECK, kit), muted("Clean", kit)])
}

fn button(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let is_open = app.popup == Some(Popup::Changes);
    let is_committed = app.git.phase == Phase::Committed;
    let mut menus = vec![];
    let content = match (is_open, is_committed) {
        (false, _) => el(),
        (true, true) => push_panel(app, kit),
        (true, false) => commit_panel(app, kit, &mut menus),
    };
    let button = Popover::new("changes")
        .label("Commit and push")
        .trigger(trigger(is_open, is_committed, kit))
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

fn trigger(is_open: bool, is_committed: bool, kit: &Kit) -> El {
    let mark = is_committed.then(|| small_icon(&icons::ARROW_UP, kit));
    let name = if is_committed {
        "1 to push".to_owned()
    } else {
        format!("{} changes", changed_files().count())
    };
    let view = row()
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

    if is_open { view.fill(kit.c.layer_03) } else { view }
}
