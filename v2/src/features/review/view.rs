use rune::{El, ScrollSpec, col, text};
use rune_kit::Kit;

use super::file::file_diff;
use super::toolbar::toolbar;
use crate::app::App;

const PADDING: f32 = 12.0;
const GAP: f32 = 6.0;

pub fn diff_view(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let note = app.review.scope.note();
    let note = note.map(|note| text(note).font(kit.ty.ui).color(kit.c.text_muted));
    let page = col()
        .key("diff")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(PADDING)
        .gap(GAP)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(note)
        .child(file_diff(&app.review, kit));

    col().w_full().grow(1.0).min_h(0.0).child(toolbar(app, kit, layer)).child(page)
}
