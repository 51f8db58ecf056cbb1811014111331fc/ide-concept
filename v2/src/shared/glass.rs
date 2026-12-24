use std::sync::OnceLock;

use rune::{Color, El, MacVisualEffectMaterial, MaterialParams, SystemMaterial, el};
use rune_kit::{DialogMetrics, Kit, PopoverMetrics, PopupBackdrop, SegmentedLook};

const NO_BLUR: f32 = 0.0;
const WINDOW_TINT: [f32; 2] = [0.84, 0.6];
const CARD: [f32; 2] = [0.82, 0.8];
const DARK_CARD: u8 = 30;
const CARD_RADIUS: f32 = 14.0;
const POPUP_RADIUS: f32 = 10.0;
const PICKED: f32 = 0.18;

struct Glass {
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
    kit.c.bg_base = card_color(solid, is_dark).alpha(see_through(CARD, is_dark));
    [kit.c.layer_01, kit.c.layer_02, kit.c.layer_03, kit.c.layer_04] = glass.layers.map(ink);
    [kit.c.border_muted, kit.c.border_base, kit.c.border_strong] = glass.borders.map(ink);
    [kit.c.text_muted, kit.c.text_faint] = glass.texts.map(ink);
    [kit.c.icon_muted, kit.c.icon_faint] = glass.icons.map(ink);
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

fn card_color(solid: &Kit, is_dark: bool) -> Color {
    if is_dark { Color::srgb_u8(DARK_CARD, DARK_CARD, DARK_CARD) } else { solid.c.bg_base }
}

fn see_through(amounts: [f32; 2], is_dark: bool) -> f32 {
    amounts[usize::from(!is_dark)]
}

pub fn window(is_dark: bool) -> El {
    let tint = rune_theme_opencode::kit(is_dark).c.bg_deep;
    let material = MaterialParams::new().macos_material(MacVisualEffectMaterial::Sidebar);

    let tint = whole_window().fill(tint.alpha(see_through(WINDOW_TINT, is_dark)));

    whole_window().system_material_with(SystemMaterial::Popover, material).child(tint)
}

pub fn solid_window(is_dark: bool) -> El {
    whole_window().fill(rune_theme_opencode::kit(is_dark).c.bg_base)
}

pub fn card(view: El, kit: &Kit) -> El {
    let view = view.radius(kit.radius.xl).clip_soft(0.0).fill(kit.c.bg_base);

    kit.elevate(rim(view, kit), &kit.elevation.raised)
}

pub fn bar_group(view: El, kit: &Kit) -> El {
    rim(view.radius(kit.radius.lg).fill(kit.c.bg_base), kit)
}

pub fn floating(view: El, kit: &Kit) -> El {
    let view = view.clip_soft(0.0).fill(rune_theme_opencode::kit(kit.dark).c.layer_01);

    kit.elevate(rim(view, kit), &kit.elevation.overlay)
}

pub fn tab_strip_kit(kit: &Kit) -> Kit {
    let mut kit = kit.clone();
    kit.c.pressed = Color::TRANSPARENT;

    kit
}

pub fn tab(slot: El, is_active: bool, kit: &Kit) -> El {
    if is_active { slot.radius(kit.radius.md).fill(kit.c.pressed) } else { slot }
}

fn whole_window() -> El {
    el().absolute(0.0, 0.0).w_full().h_full().a11y_hidden()
}

fn rim(view: El, kit: &Kit) -> El {
    view.border_gradient(1.0, kit.c.border_base, kit.c.border_muted)
}
