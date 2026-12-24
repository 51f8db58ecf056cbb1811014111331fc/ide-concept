use rune::{El, Tx, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use rune_theme_opencode::icons;

use super::commit_panel::{SIDES, footer_row};
use crate::app::{App, Popup};
use crate::shared::widgets::{SMALL_ICON, label, line, muted};

const GAP: f32 = 6.0;

pub fn push_panel(app: &App, kit: &Kit) -> El {
    let title = muted("1 commit not pushed yet", kit).px(SIDES).py(GAP);
    let commit = row()
        .w_full()
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .child(icon(&icons::STATUS, SMALL_ICON).color(kit.c.icon_muted))
        .child(label(app.git.message.text.clone(), kit).truncate().grow(1.0).min_w(0.0))
        .child(text(app.git.sha.clone()).font(kit.ty.mono).color(kit.c.text_muted));
    let push = Button::new("Push")
        .icon(&icons::ARROW_UP)
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| {
            app.git.push(app.now);
            app.close_popup(Popup::Changes);
        })
        .build(kit);

    col().w_full().gap(GAP).children([title, commit, line(kit), footer_row([push], kit)])
}
