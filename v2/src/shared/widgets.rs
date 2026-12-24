use rune::{El, Icon, IntoPressHandler, col, el, icon, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit};

const DIVIDER_HEIGHT: f32 = 14.0;
const CHIP_HEIGHT: f32 = 16.0;
const CHIP_SIDES: f32 = 5.0;
pub const CHIP_RADIUS: f32 = 4.0;
pub const SMALL_ICON: f32 = 14.0;
const TILE: f32 = 22.0;

pub fn icon_button<M>(
    key: &str,
    image: &'static Icon,
    label: &str,
    is_on: bool,
    kit: &Kit,
    action: impl IntoPressHandler<M>,
) -> El {
    let button = IconButton::new(image)
        .variant(IconButtonVariant::GhostMuted)
        .label(label)
        .help(label)
        .on_press(action);
    let button = if is_on { button.pressed(true) } else { button };

    button.build(kit).key(key)
}

pub fn small_divider(kit: &Kit) -> El {
    el().size(1.0, DIVIDER_HEIGHT).fill(kit.c.border_base).a11y_hidden()
}

pub fn line(kit: &Kit) -> El {
    el().w_full().h(1.0).fill(kit.c.border_muted).a11y_hidden()
}

pub fn small_icon(image: &'static Icon, kit: &Kit) -> El {
    icon(image, SMALL_ICON).color(kit.c.icon_muted).a11y_hidden()
}

pub fn chip(content: impl IntoIterator<Item = El>, kit: &Kit) -> El {
    row()
        .h(CHIP_HEIGHT)
        .px(CHIP_SIDES)
        .gap(CHIP_SIDES)
        .center_y()
        .radius(CHIP_RADIUS)
        .fill(kit.c.layer_03)
        .children(content)
}

pub fn tile(content: El, kit: &Kit) -> El {
    el().size(TILE, TILE).radius(kit.radius.md).fill(kit.c.layer_03).center().child(content)
}

pub fn card(kit: &Kit) -> El {
    kit.elevate(
        col().w_full().radius(kit.radius.lg).fill(kit.c.layer_01).border(1.0, kit.c.border_base),
        &kit.elevation.raised,
    )
}

pub fn muted(content: impl Into<String>, kit: &Kit) -> El {
    text(content.into()).font(kit.ty.small).color(kit.c.text_muted).nowrap()
}

pub fn label(content: impl Into<String>, kit: &Kit) -> El {
    text(content.into()).font(kit.ty.ui).color(kit.c.text_base).nowrap()
}
