mod permissions;
mod welcome;

use rune::{El, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use rune_theme_opencode::icons;

use crate::app::App;
use permissions::choose_permissions;
use welcome::welcome;

const WIDTH: f32 = 540.0;
const PADDING: f32 = 28.0;
const GAP: f32 = 8.0;
const SECTION_GAP: f32 = 18.0;
const DOT: f32 = 6.0;
const CURRENT_DOT: f32 = 18.0;
const STEPS: usize = 2;

pub fn onboarding(app: &App, kit: &Kit, layer: &mut Vec<El>) {
    let Some(step) = app.start.step else { return };
    let content = match step {
        0 => welcome(app, kit),
        _ => choose_permissions(app, kit),
    };

    Dialog::new("onboarding", "Get started")
        .open(true)
        .header(false)
        .body_padded(false)
        .click_outside(false)
        .width(WIDTH)
        .fit()
        .child(col().w_full().padding(PADDING).gap(SECTION_GAP).children(content))
        .footer(footer(step, kit))
        .on_close(|_: &mut App| {})
        .build(kit, layer);
}

fn footer(step: usize, kit: &Kit) -> El {
    let button = |title: &str, image, variant, next: Option<usize>| {
        Button::new(title)
            .icon(image)
            .variant(variant)
            .on_press(move |app: &mut App, _: &mut Tx| app.start.step = next)
            .build(kit)
    };
    let back = step
        .checked_sub(1)
        .map(|previous| button("Back", &icons::ARROW_LEFT, ButtonVariant::Ghost, Some(previous)));
    let next = if step + 1 == STEPS {
        button("Start", &icons::CHECK_SMALL, ButtonVariant::Contrast, None)
    } else {
        button("Continue", &icons::ARROW_RIGHT, ButtonVariant::Contrast, Some(step + 1))
    };

    row()
        .w_full()
        .gap(GAP)
        .center_y()
        .child(progress(step, kit))
        .child(el().grow(1.0))
        .children(back)
        .child(next)
}

fn progress(step: usize, kit: &Kit) -> El {
    let dots = (0..STEPS).map(|index| {
        let (width, color) =
            if index == step { (CURRENT_DOT, kit.c.text_base) } else { (DOT, kit.c.text_faint) };

        el().size(width, DOT).radius(DOT / 2.0).fill(color).a11y_hidden()
    });

    row().gap(DOT).label(format!("Step {} of {STEPS}", step + 1)).children(dots)
}

fn heading(title: &str, details: &str, kit: &Kit) -> El {
    col()
        .w_full()
        .gap(GAP)
        .child(text(title.to_owned()).font(kit.ty.body_medium).color(kit.c.text_base))
        .child(text(details.to_owned()).font(kit.ty.ui).color(kit.c.text_muted).wrap())
}
