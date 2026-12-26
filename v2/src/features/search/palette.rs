use rune::{Cx, El, Tx, col, el, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Dialog, Kit};

use super::actions::actions;
use super::field::field;
use super::preview::preview;
use super::result_list::result_list;
use super::results::{Found, results};
use super::target::go_to;
use crate::app::App;
use crate::shared::icons;
use crate::shared::widgets::{line, muted, small_divider, small_icon};

const WIDTH: f32 = 880.0;
const HEIGHT: f32 = 500.0;
const WINDOW_GAP: f32 = 32.0;
const FOOTER: f32 = 40.0;
const SIDES: f32 = 12.0;
const FOOTER_END: f32 = 6.0;
const GAP: f32 = 8.0;
const LIST_SHARE: f32 = 0.52;

pub fn search_palette(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) {
    if !app.search.is_open {
        return;
    }

    let (window_width, window_height) = cx.window_size();
    let found = results(app);
    let selected = app.search.selected.min(found.len().saturating_sub(1));
    let current = found.get(selected);
    let mut menus = vec![];
    let list = result_list(app, &found, selected, kit);
    let list = if current.is_some() { list.w_frac(LIST_SHARE) } else { list.w_full() };
    let side = current.map(|found| {
        let border = el().w(1.0).h_full().fill(kit.c.border_muted).a11y_hidden();

        row().grow(1.0).min_w(0.0).h_full().child(border).child(preview(found, kit))
    });
    let body = col()
        .w_full()
        .h_full()
        .child(field(app, kit, &mut menus))
        .child(line(kit))
        .child(row().w_full().grow(1.0).min_h(0.0).child(list).children(side))
        .child(line(kit))
        .child(footer(app, found.len(), current, kit, &mut menus));

    Dialog::new("search", "Search")
        .open(true)
        .header(false)
        .body_padded(false)
        .width(WIDTH.min(window_width - WINDOW_GAP))
        .height(HEIGHT.min(window_height - WINDOW_GAP))
        .child(body)
        .on_close(|app: &mut App| app.search.is_open = false)
        .build(kit, layer);
    layer.extend(menus);
}

fn footer(app: &App, count: usize, current: Option<&Found>, kit: &Kit, menus: &mut Vec<El>) -> El {
    let bar = row()
        .w_full()
        .h(FOOTER)
        .pl(SIDES)
        .pr(FOOTER_END)
        .gap(GAP)
        .center_y()
        .child(muted(format!("{count} results"), kit))
        .child(el().grow(1.0));
    let Some(found) = current else { return bar };
    let target = found.target.clone();
    let run = Button::new(target.verb())
        .trailing(small_icon(&icons::ARROW_RIGHT, kit))
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(move |app: &mut App, _: &mut Tx| go_to(app, &target))
        .build(kit);

    bar.children([run, small_divider(kit), actions(app, found, kit, menus)])
}
