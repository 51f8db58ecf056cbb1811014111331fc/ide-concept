mod kit;

use rune::{Color, El, MacVisualEffectMaterial, MaterialParams, SystemMaterial, el};
use rune_kit::Kit;

pub use kit::kit;

const WINDOW_TINT: f32 = 0.95;

pub fn window(is_dark: bool) -> El {
    let color = if is_dark { rune_theme_opencode::kit(true).c.bg_deep } else { Color::WHITE };
    let material = MaterialParams::new().macos_material(MacVisualEffectMaterial::Sidebar);
    let tint = whole_window().fill(color.alpha(WINDOW_TINT));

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
    // Rune squares the hover off behind the close icon, and only brightens that icon if hover isn't fully clear.
    kit.c.hover.a = 0.001;

    kit
}

pub fn tab(slot: El, is_active: bool, kit: &Kit) -> El {
    let slot = slot.radius(kit.radius.md);

    if is_active { slot.fill(kit.c.pressed) } else { slot.hover(kit.c.hover) }
}

fn whole_window() -> El {
    el().absolute(0.0, 0.0).w_full().h_full().a11y_hidden()
}

fn rim(view: El, kit: &Kit) -> El {
    view.border_gradient(1.0, kit.c.border_base, kit.c.border_muted)
}
