mod film;
mod onboarding;
mod screen;

use crate::app::{App, Screen};
use film::Film;

pub use onboarding::onboarding;
pub use screen::start_screen;

#[derive(Default)]
pub struct Start {
    pub step: Option<usize>,
    film: Film,
}

impl App {
    pub fn open_demo(&mut self) -> &mut Self {
        self.screen = Screen::Workspace;
        self.start.film.stop();

        self
    }
}
