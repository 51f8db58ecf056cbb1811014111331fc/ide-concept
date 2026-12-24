use rune::{Cx, El, Tx, col, el, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit};
use rune_theme_opencode::icons;

use super::breadcrumbs::breadcrumbs;
use super::code::code_view;
use super::tabs::file_tabs;
use super::{CHANGES, Editor};
use crate::app::{App, BAR_HEIGHT};
use crate::features::review::diff_view;
use crate::shared::widgets::{icon_button, small_divider};

const BAR_SIDES: f32 = 8.0;
const BAR_GAP: f32 = 4.0;

pub fn editor_panel(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) -> El {
    let page = match app.editor.active.as_deref() {
        None => no_file(kit),
        Some(CHANGES) => diff_view(app, kit, layer),
        Some(path) => col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(breadcrumbs(app, path, kit, layer))
            .child(code_view(app, path, kit)),
    };

    col().w_full().h_full().child(bar(app, cx, kit)).child(page)
}

fn bar(app: &App, cx: &mut Cx<App>, kit: &Kit) -> El {
    let show_tree = (!app.explorer.is_open).then(|| {
        icon_button(
            "show tree",
            &icons::SIDEBAR,
            "Show project tree",
            false,
            kit,
            |app: &mut App, _: &mut Tx| app.explorer.is_open = true,
        )
    });
    let back = step_button("Back", app.editor.can_go_back(), Editor::go_back, kit);
    let forward = step_button("Forward", app.editor.can_go_forward(), Editor::go_forward, kit);

    row()
        .w_full()
        .h(BAR_HEIGHT)
        .px(BAR_SIDES)
        .gap(BAR_GAP)
        .center_y()
        .children(show_tree)
        .children([back, forward, small_divider(kit)])
        .child(file_tabs(app, cx, kit))
}

fn step_button(label: &str, is_possible: bool, step: fn(&mut Editor), kit: &Kit) -> El {
    let image = if label == "Back" { &icons::ARROW_LEFT } else { &icons::ARROW_RIGHT };

    IconButton::new(image)
        .variant(IconButtonVariant::GhostMuted)
        .label(label)
        .help(label)
        .disabled(!is_possible)
        .on_press(move |app: &mut App, _: &mut Tx| step(&mut app.editor))
        .build(kit)
        .key(label)
}

fn no_file(kit: &Kit) -> El {
    let note = text("No open files. Choose one from the project tree.")
        .font(kit.ty.ui)
        .color(kit.c.text_muted);

    el().w_full().grow(1.0).center().child(note)
}
