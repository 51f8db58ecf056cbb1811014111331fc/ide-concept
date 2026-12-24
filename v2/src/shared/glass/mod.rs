mod kit;

use rune::{Color, El, MacVisualEffectMaterial, MaterialParams, SystemMaterial, el};
use rune_kit::Kit;

pub use kit::kit;

const WINDOW_TINT: [f32; 2] = [0.84, 0.6];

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

fn see_through(amounts: [f32; 2], is_dark: bool) -> f32 {
    amounts[usize::from(!is_dark)]
}
