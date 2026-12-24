use rune::{El, Icon, Tx, col, el, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Menu, MenuItem, Placement};
use rune_theme_opencode::icons;

use super::{Answer, Review, Scope};
use crate::app::{App, Popup};
use crate::project::line_counts;
use crate::shared::widgets::{icon_button, line, muted, small_divider, small_icon};

const HEIGHT: f32 = 36.0;
const SIDES: f32 = 12.0;
const GAP: f32 = 6.0;
const TOTAL_ADDED: u32 = 19;
const TOTAL_DELETED: u32 = 4;

pub fn toolbar(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let review = &app.review;
    let status = match review.count(Answer::Pending) {
        0 => "All reviewed".to_owned(),
        pending => format!("{pending} to review"),
    };
    let undo = answer_button("Undo all", &icons::OUTLINE_UNDO, ButtonVariant::Neutral)
        .on_press(|app: &mut App, _: &mut Tx| app.review.answer_all(Answer::Undone))
        .build(kit);
    let keep = answer_button("Keep all", &icons::CHECK_SMALL, ButtonVariant::Contrast)
        .on_press(|app: &mut App, _: &mut Tx| app.review.answer_all(Answer::Kept))
        .build(kit);
    let bar = row()
        .w_full()
        .h(HEIGHT)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(scope_menu(app, kit, layer))
        .children([muted("3 files", kit), line_counts(TOTAL_ADDED, TOTAL_DELETED, kit)])
        .child(muted(status, kit))
        .child(el().grow(1.0))
        .children(view_toggles(review, kit))
        .children([small_divider(kit), undo, keep]);

    col().w_full().child(bar).child(line(kit))
}

fn view_toggles(review: &Review, kit: &Kit) -> [El; 2] {
    let whitespace = icon_button(
        "whitespace",
        &icons::TEXT_WRAP,
        if review.hides_whitespace { "Show whitespace" } else { "Hide whitespace" },
        review.hides_whitespace,
        kit,
        |app: &mut App, _: &mut Tx| app.review.hides_whitespace = !app.review.hides_whitespace,
    );
    let split = icon_button(
        "split",
        &icons::SPLIT,
        if review.is_split { "Unified view" } else { "Split view" },
        review.is_split,
        kit,
        |app: &mut App, _: &mut Tx| app.review.is_split = !app.review.is_split,
    );

    [whitespace, split]
}

pub fn answer_button(title: &str, image: &'static Icon, variant: ButtonVariant) -> Button {
    Button::new(title).icon(image).variant(variant).control_size(ControlSize::Small)
}

fn scope_menu(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let scope = app.review.scope;
    let is_open = app.popup == Some(Popup::DiffScope);
    let trigger = Button::new(scope.title())
        .trailing(small_icon(&icons::CHEVRON_DOWN, kit))
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .expanded(is_open)
        .on_press(|app: &mut App, _: &mut Tx| app.toggle_popup(Popup::DiffScope))
        .build(kit);
    let menu = Menu::new("diff scope")
        .label("Which changes to show")
        .trigger(trigger)
        .open(is_open)
        .on_close(|app: &mut App| app.close_popup(Popup::DiffScope))
        .placement(Placement::BottomStart);
    let option = |choice: Scope| {
        MenuItem::new(choice.title())
            .radio(choice == scope)
            .on_select(move |app: &mut App| app.review.scope = choice)
    };

    Scope::ALL.into_iter().fold(menu, |menu, choice| menu.item(option(choice))).build(kit, layer)
}
