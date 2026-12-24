mod page;
mod sections;
mod window;

use rune::TextEdit;

use crate::shared::run_options::RunOptions;

pub use window::settings_window;

const FONT_SIZE: f32 = 12.0;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Theme {
    Light,
    #[default]
    Dark,
    System,
}

pub struct Settings {
    pub is_open: bool,
    pub theme: Theme,
    pub font_size: f32,
    pub shows_line_numbers: bool,
    defaults: RunOptions,
    query: TextEdit,
    section: usize,
    moved: [f32; 2],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            is_open: false,
            theme: Theme::default(),
            font_size: FONT_SIZE,
            shows_line_numbers: true,
            defaults: RunOptions::default(),
            query: TextEdit::new(""),
            section: 0,
            moved: [0.0; 2],
        }
    }
}
