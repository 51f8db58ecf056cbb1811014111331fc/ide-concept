use rune::{El, Tx, row, text};
use rune_kit::{Button, ButtonVariant, Kit};
use rune_theme_opencode::icons;

use crate::app::App;
use crate::shared::eyes::{Mood, eyes};
use crate::shared::widgets::card;

const GAP: f32 = 6.0;
const PADDING: f32 = 14.0;
const EYES: f32 = 18.0;

pub fn limit_card(app: &App, kit: &Kit) -> El {
    let title = row()
        .gap(GAP)
        .center_y()
        .child(eyes(Mood::Asleep, app.now, EYES))
        .child(text("Free limit reached").font(kit.ty.ui_medium).color(kit.c.text_base));
    let details = text("Your message is sent when it resets, in 12 minutes.")
        .font(kit.ty.ui)
        .color(kit.c.text_muted)
        .wrap();
    let switch = Button::new("Switch model")
        .icon(&icons::MODELS)
        .variant(ButtonVariant::Neutral)
        .on_press(|app: &mut App, _: &mut Tx| app.chat.shows_settings = true)
        .build(kit);

    card(kit).padding(PADDING).gap(GAP).role("alert").children([
        title,
        details,
        row().pt(GAP).child(switch),
    ])
}
