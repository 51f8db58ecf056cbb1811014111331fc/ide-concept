use rune::{El, el, row};
use rune_kit::Kit;

use super::widgets::label;

const ROW_HEIGHT: f32 = 28.0;
const ROW_SIDES: f32 = 8.0;
const ROW_GAP: f32 = 8.0;

pub fn menu_row(
    mark: El,
    title: impl Into<String>,
    is_selected: bool,
    trailing: impl IntoIterator<Item = El>,
    kit: &Kit,
) -> El {
    let title = title.into();
    let view = pressable_row(title.clone(), is_selected, kit)
        .child(mark)
        .child(label(title, kit).truncate());

    view.child(el().grow(1.0)).children(trailing)
}

pub fn pressable_row(name: impl Into<String>, is_selected: bool, kit: &Kit) -> El {
    let view = row()
        .w_full()
        .h(ROW_HEIGHT)
        .px(ROW_SIDES)
        .gap(ROW_GAP)
        .center_y()
        .radius(kit.radius.md)
        .hover_fill(kit.c.hover)
        .role("button")
        .label(name.into());

    if is_selected { view.fill(kit.c.layer_03) } else { view }
}
