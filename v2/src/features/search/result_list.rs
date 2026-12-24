use rune::{El, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use super::results::Found;
use super::target::{Target, go_to};
use crate::app::App;
use crate::features::chat::Status;
use crate::project::{Activity, activity_of, line_counts};
use crate::shared::colors::{accent, modified};
use crate::shared::icons::file_icon;
use crate::shared::widgets::{SMALL_ICON, muted, tile};

const GAP: f32 = 8.0;
const PADDING: f32 = 6.0;
const GROUP: f32 = 26.0;
const ROW: f32 = 34.0;
const KEY: &str = "search results";

pub fn result_list(app: &App, found: &[Found], selected: usize, kit: &Kit) -> El {
    let list = col().key(KEY).h_full().padding(PADDING).role("listbox").label("Results");

    if found.is_empty() {
        let query = app.search.query.text.trim();
        let note =
            text(format!("No results for \"{query}\"")).font(kit.ty.ui).color(kit.c.text_muted);

        return list.center().child(note);
    }

    let mut rows = vec![];
    let mut group = "";

    for (index, item) in found.iter().enumerate() {
        if item.group != group {
            group = item.group;
            rows.push(row().h(GROUP).px(GAP).center_y().child(muted(group, kit)));
        }

        rows.push(result_row(index, item, index == selected, kit));
    }

    list.scroll(ScrollSpec { stick_bottom: false }).children(rows)
}

fn result_row(index: usize, found: &Found, is_selected: bool, kit: &Kit) -> El {
    let font = if found.group == "In code" { kit.ty.mono } else { kit.ty.ui };
    let target = found.target.clone();
    let title = text(found.title.clone()).font(font).color(kit.c.text_base).truncate().min_w(0.0);
    let view = row()
        .key(format!("found {index}"))
        .w_full()
        .h(ROW)
        .px(GAP)
        .gap(GAP)
        .center_y()
        .radius(kit.radius.md)
        .role("option")
        .label(found.title.clone())
        .child(mark(&found.target, kit))
        .child(title)
        .child(muted(found.detail.clone(), kit))
        .child(el().grow(1.0))
        .children(extra(found, kit))
        .on_hover_change(move |app: &mut App, is_inside: bool, _: &mut Tx| {
            if is_inside {
                app.search.selected = index;
            }
        })
        .on_press(move |app: &mut App, _: &mut Tx| go_to(app, &target));

    if is_selected { view.fill(kit.c.layer_03) } else { view }
}

fn extra(found: &Found, kit: &Kit) -> Option<El> {
    match &found.target {
        Target::File(path) => match activity_of(path)? {
            Activity::Changed { add, del, .. } => Some(line_counts(add, del, kit)),
            Activity::Read => None,
        },
        Target::Line(..) => None,
        Target::Session(..) => Some(muted(found.age, kit)),
        Target::NewSession | Target::Review => Some(muted("Command", kit)),
    }
}

pub fn mark(target: &Target, kit: &Kit) -> El {
    let (image, color) = match target {
        Target::File(path) => return file_icon(path, kit),
        Target::Line(..) => (&icons::CODE_LINES, kit.c.icon_muted),
        Target::Session(_, Status::Running) => (&icons::COMMENT, accent(kit)),
        Target::Session(_, Status::Waiting) => (&icons::COMMENT, modified(kit)),
        Target::Session(..) => (&icons::COMMENT, kit.c.icon_muted),
        Target::NewSession => (&icons::PLUS, kit.c.icon_muted),
        Target::Review => (&icons::REVIEW, kit.c.icon_muted),
    };

    tile(icon(image, SMALL_ICON).color(color).a11y_hidden(), kit)
}
