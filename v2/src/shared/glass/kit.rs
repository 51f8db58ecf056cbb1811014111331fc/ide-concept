use std::sync::OnceLock;

use rune::Color;
use rune_kit::{DialogMetrics, Glyphs, Kit, PopoverMetrics, PopupBackdrop, SegmentedLook};

use crate::shared::icons;

const NO_BLUR: f32 = 0.0;
const CARD_OPACITY: f32 = 0.82;
const CARD_RADIUS: f32 = 14.0;
const POPUP_RADIUS: f32 = 10.0;
const PICKED: f32 = 0.18;

struct Glass {
    card: u8,
    ink: Color,
    layers: [f32; 4],
    borders: [f32; 3],
    texts: [f32; 2],
    icons: [f32; 2],
    hover: f32,
    pressed: f32,
    scrim: f32,
}

impl Glass {
    fn of(is_dark: bool) -> Self {
        if is_dark {
            Self {
                card: 30,
                ink: Color::WHITE,
                layers: [0.055, 0.085, 0.12, 0.16],
                borders: [0.07, 0.12, 0.2],
                texts: [0.72, 0.46],
                icons: [0.7, 0.42],
                hover: 0.07,
                pressed: 0.11,
                scrim: 0.5,
            }
        } else {
            Self {
                card: 243,
                ink: Color::BLACK,
                layers: [0.03, 0.05, 0.075, 0.1],
                borders: [0.07, 0.1, 0.18],
                texts: [0.62, 0.42],
                icons: [0.6, 0.36],
                hover: 0.05,
                pressed: 0.08,
                scrim: 0.25,
            }
        }
    }
}

pub fn kit(is_dark: bool) -> &'static Kit {
    static KITS: [OnceLock<Kit>; 2] = [const { OnceLock::new() }; 2];

    KITS[usize::from(is_dark)].get_or_init(|| build(is_dark))
}

fn build(is_dark: bool) -> Kit {
    let glass = Glass::of(is_dark);
    let solid = rune_theme_opencode::kit(is_dark);
    let mut kit = solid.clone();
    let ink = |amount: f32| glass.ink.alpha(amount);
    let rim = ink(glass.borders[1]);

    kit.c.bg_deep = Color::TRANSPARENT;
    kit.c.bg_base = Color::srgb_u8(glass.card, glass.card, glass.card).alpha(CARD_OPACITY);
    [kit.c.layer_01, kit.c.layer_02, kit.c.layer_03, kit.c.layer_04] = glass.layers.map(ink);
    [kit.c.border_muted, kit.c.border_base, kit.c.border_strong] = glass.borders.map(ink);
    [kit.c.text_muted, kit.c.text_faint] = glass.texts.map(ink);
    [kit.c.icon_muted, kit.c.icon_faint] = glass.icons.map(ink);
    kit.glyph = Glyphs {
        check: &icons::CHECK,
        check_small: &icons::CHECK,
        chevron_down: &icons::CHEVRON_DOWN,
        chevron_up: &icons::CHEVRON_UP,
        caret_right: &icons::CHEVRON_RIGHT,
        triangle_down: &icons::CHEVRON_DOWN,
        triangle_right: &icons::CHEVRON_RIGHT,
        close: &icons::CLOSE,
        clear: &icons::CLOSE,
        copy: &icons::COPY,
        search: &icons::SEARCH,
        circle_x: &icons::CIRCLE_CLOSE,
        ..kit.glyph
    };
    kit.radius.xl = CARD_RADIUS;
    kit.radius.lg = POPUP_RADIUS;
    [kit.c.bg_contrast, kit.c.text_contrast] =
        if is_dark { [Color::WHITE, Color::BLACK] } else { [Color::BLACK, Color::WHITE] };
    kit.c.icon_contrast = kit.c.text_contrast;
    kit.c.hover = ink(glass.hover);
    kit.c.pressed = ink(glass.pressed);
    kit.c.scrim = Color::BLACK.alpha(glass.scrim);
    kit.metrics.popup_backdrop = Some(PopupBackdrop::tinted(NO_BLUR, solid.c.layer_01));
    kit.metrics.segmented_look = Some(SegmentedLook {
        indicator_fill: if is_dark { ink(PICKED) } else { Color::WHITE },
        ..SegmentedLook::kit(&kit)
    });
    kit.metrics.dialog = Some(DialogMetrics {
        radius: CARD_RADIUS,
        fill: Some(solid.c.layer_01),
        border_width: 1.0,
        border_color: Some(rim),
        ..DialogMetrics::kit(&kit)
    });
    kit.metrics.popover = Some(PopoverMetrics {
        border_width: 1.0,
        border_color: Some(rim),
        ..PopoverMetrics::kit(&kit)
    });

    kit
}
