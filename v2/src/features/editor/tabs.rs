use rune::{Color, Cx, El, icon, row};
use rune_kit::Kit;
use rune_kit::shell::{TabItem, TabOrientation, TabOverflow, TabReorder, TabStrip};

use super::{CHANGES, title_of};
use crate::app::App;
use crate::shared::colors::modified;
use crate::shared::glass;
use crate::shared::icons::{self, file_icon};
use crate::shared::widgets::SMALL_ICON;

const SLOT: &str = "file tabs";
const HEIGHT: f32 = 24.0;
const GAP: f32 = 2.0;
const FADE: f32 = 24.0;

pub fn file_tabs(app: &App, cx: &mut Cx<App>, kit: &Kit) -> El {
    let items = app.editor.tabs.iter().map(|id| {
        let is_active = app.editor.active.as_ref() == Some(id);

        TabItem::new(id.as_str(), title_of(id))
            .avatar(item_icon(id, kit))
            .help(id)
            .decorate(move |slot, _| glass::tab(slot, is_active, kit))
    });
    let strip = TabStrip::new("files", TabOrientation::Horizontal)
        .label("Open files")
        .tabs(items)
        .active(app.editor.active.as_deref())
        .viewport_width(cx.layout_size(SLOT).map(|[width, _]| width))
        .overflow(TabOverflow::Scroll { fade_width: FADE })
        .overflow_chevrons(false)
        .row_height(HEIGHT)
        .gap(GAP)
        .close_icon(&icons::CLOSE)
        .hover_none(true)
        .fill(Color::TRANSPARENT)
        .drag_state(&app.editor.drag, |app: &mut App| &mut app.editor.drag)
        .on_select(|app: &mut App, id, _| app.editor.open(id))
        .on_close(|app: &mut App, id, _| app.editor.close(id))
        .on_reorder(|app: &mut App, TabReorder { from, to, .. }, _| {
            let tab = app.editor.tabs.remove(from);
            app.editor.tabs.insert(to, tab);
        })
        .build(&glass::tab_strip_kit(kit));

    row().key(SLOT).grow(1.0).min_w(0.0).child(strip.w_full())
}

pub fn item_icon(id: &str, kit: &Kit) -> El {
    if id == CHANGES {
        return icon(&icons::REVIEW, SMALL_ICON).color(modified(kit)).a11y_hidden();
    }

    file_icon(id, kit)
}
