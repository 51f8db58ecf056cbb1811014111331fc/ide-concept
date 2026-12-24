mod view;

use rune::TextEdit;

use crate::features::chat::data::AUTO;

pub use view::settings_window;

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
    query: TextEdit,
    section: usize,
    model: usize,
    reasoning: usize,
    agent: usize,
    open_select: Option<&'static str>,
    moved: [f32; 2],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            is_open: false,
            theme: Theme::Dark,
            font_size: FONT_SIZE,
            shows_line_numbers: true,
            query: TextEdit::new(""),
            section: 0,
            model: AUTO,
            reasoning: AUTO,
            agent: AUTO,
            open_select: None,
            moved: [0.0; 2],
        }
    }
}
