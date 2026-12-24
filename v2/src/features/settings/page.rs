use rune::{El, ScrollSpec, Tx, col, el, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use super::sections::{Section, Setting};
use super::window::{HEADER, PADDING, drag_window};
use crate::app::App;
use crate::shared::widgets::{icon_button, label, line, muted};

pub const PAGE: &str = "settings page";
const CONTENT_SIDES: f32 = 28.0;
const ROW: f32 = 52.0;
const SECTION_GAP: f32 = 24.0;

pub fn page(app: &App, sections: Vec<Section>, kit: &Kit) -> El {
    let query = app.settings.query.text.trim().to_lowercase();
    let sections: Vec<El> = sections
        .into_iter()
        .filter_map(|section| section.matching(&query))
        .map(|section| section_view(section, kit))
        .collect();
    let nothing = sections.is_empty().then(|| {
        text(format!("No settings match \"{query}\".")).font(kit.ty.ui).color(kit.c.text_muted)
    });
    let content = col()
        .key(PAGE)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(CONTENT_SIDES)
        .pb(CONTENT_SIDES)
        .gap(SECTION_GAP)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(sections)
        .children(nothing);
    let panel = col()
        .w_full()
        .h_full()
        .radius(kit.radius.lg)
        .clip_soft(0.0)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_muted)
        .children([header(kit), content]);

    el().grow(1.0).min_w(0.0).h_full().py(PADDING).pr(PADDING).child(panel)
}

fn header(kit: &Kit) -> El {
    let close = icon_button(
        "close settings",
        &icons::XMARK_SMALL,
        "Close settings",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.settings.is_open = false,
    );

    row().w_full().h(HEADER).px(PADDING).center_y().justify_end().on_drag(drag_window).child(close)
}

fn section_view(section: Section, kit: &Kit) -> El {
    col()
        .key(section.title)
        .w_full()
        .child(text(section.title).font(kit.ty.body_medium).color(kit.c.text_base))
        .children(section.hint.map(|hint| muted(hint, kit)))
        .children(section.settings.into_iter().map(|setting| setting_view(setting, kit)))
}

fn setting_view(setting: Setting, kit: &Kit) -> El {
    let hint = setting.hint.map(|hint| muted(hint, kit));
    let words = col().grow(1.0).min_w(0.0).child(label(setting.title, kit)).children(hint);
    let row = row().w_full().h(ROW).center_y().children([words, setting.control]);

    col().w_full().child(row).child(line(kit))
}
