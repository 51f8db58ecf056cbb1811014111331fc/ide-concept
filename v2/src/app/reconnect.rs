use rune::{El, Tx, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use rune_theme_opencode::icons;

use super::{App, Connection};
use crate::shared::colors::modified;
use crate::shared::sizes::WINDOW_EDGE;

const HEIGHT: f32 = 36.0;
const DOT: f32 = 7.0;
const GAP: f32 = 10.0;

pub fn reconnect_bar(kit: &Kit) -> El {
    let dot = el().size(DOT, DOT).radius(DOT / 2.0).fill(modified(kit)).a11y_hidden();
    let note = text("Lost the connection to OpenCode. Reconnecting…")
        .font(kit.ty.ui)
        .color(kit.c.text_base)
        .truncate()
        .grow(1.0)
        .min_w(0.0);
    let retry = Button::new("Try now")
        .icon(&icons::REFRESH)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.connection = Connection::Ready)
        .build(kit);
    let bar = row()
        .w_full()
        .h(HEIGHT)
        .px(GAP)
        .gap(GAP)
        .center_y()
        .radius(kit.radius.lg)
        .fill(kit.c.warning.bg)
        .role("status")
        .children([dot, note, retry]);

    row().w_full().px(WINDOW_EDGE).pb(WINDOW_EDGE).child(bar.grow(1.0).min_w(0.0))
}
