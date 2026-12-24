use rune::Color;
use rune_kit::Kit;
use rune_theme_opencode::scale;

const TEXT_STEP: u8 = 11;
const TINT: f32 = 0.14;
const SOFTENING: f32 = 0.42;

pub fn added(kit: &Kit) -> Color {
    scale("apple", kit.dark, TEXT_STEP)
        .mix(rune_theme_opencode::kit(kit.dark).c.icon_muted, SOFTENING)
}

pub fn modified(kit: &Kit) -> Color {
    scale("amber", kit.dark, TEXT_STEP)
}

pub fn deleted(kit: &Kit) -> Color {
    scale("coral", kit.dark, TEXT_STEP)
}

pub fn accent(kit: &Kit) -> Color {
    scale("blue", kit.dark, TEXT_STEP)
}

pub fn tint(color: Color) -> Color {
    color.alpha(TINT)
}
