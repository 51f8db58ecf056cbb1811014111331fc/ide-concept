use rune::{Cx, Drag, El, Phase, Tx, col, row, text};
use rune_kit::{Kit, TextInput};
use rune_theme_opencode::icons;

use super::page::{PAGE, page};
use super::sections::sections;
use crate::app::App;
use crate::shared::glass;
use crate::shared::rows::pressable_row;
use crate::shared::widgets::label;

const SIZE: [f32; 2] = [780.0, 560.0];
const EDGE: f32 = 16.0;
const NAV: f32 = 200.0;
const NAV_GAP: f32 = 2.0;
pub const PADDING: f32 = 8.0;
pub const HEADER: f32 = 44.0;

pub fn settings_window(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) {
    if !app.settings.is_open {
        return;
    }

    let window: [f32; 2] = cx.window_size().into();
    let size = [0, 1].map(|axis| SIZE[axis].min(window[axis] - EDGE * 2.0));
    let at = [0, 1].map(|axis| {
        let space = window[axis] - size[axis];

        (space / 2.0 + app.settings.moved[axis]).clamp(0.0, space)
    });
    let mut menus = vec![];
    let sections = sections(app, kit, &mut menus);
    let titles: Vec<_> = sections.iter().map(|section| section.title).collect();
    let view = row()
        .key("settings window")
        .absolute(at[0], at[1])
        .size(size[0], size[1])
        .radius(kit.radius.xl)
        .role("dialog")
        .label("Settings")
        .child(navigation(app, &titles, kit))
        .child(page(app, sections, kit));

    layer.push(glass::floating(view, kit));
    layer.extend(menus);
}

pub fn drag_window(app: &mut App, drag: &mut Drag, _: &mut Tx) {
    if matches!(drag.phase, Phase::Move) {
        app.settings.moved[0] += drag.dx;
        app.settings.moved[1] += drag.dy;
    }
}

fn navigation(app: &App, titles: &[&'static str], kit: &Kit) -> El {
    let search = TextInput::new(&app.settings.query)
        .label("Search settings")
        .placeholder("Search settings")
        .leading_icon(&icons::MAGNIFYING_GLASS)
        .width(None)
        .on_edit(|app: &mut App| &mut app.settings.query)
        .build(kit);
    let rows = titles.iter().enumerate().map(|(index, title)| {
        let title = *title;
        let is_current = app.settings.section == index;
        let color = if is_current { kit.c.text_base } else { kit.c.text_muted };

        pressable_row(title, is_current, kit).child(label(title, kit).color(color)).on_press(
            move |app: &mut App, tx: &mut Tx| {
                app.settings.section = index;
                tx.scroll_into_view_in(PAGE, title);
            },
        )
    });
    let title = text("Settings").font(kit.ty.ui_medium).color(kit.c.text_base);
    let header =
        row().w_full().h(HEADER - PADDING).px(PADDING).center_y().on_drag(drag_window).child(title);

    col()
        .w(NAV)
        .h_full()
        .padding(PADDING)
        .child(header)
        .child(search.mb(PADDING))
        .child(col().w_full().gap(NAV_GAP).children(rows))
}
