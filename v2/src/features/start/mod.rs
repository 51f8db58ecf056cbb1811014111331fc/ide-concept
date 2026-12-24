mod film;
mod onboarding;
mod screen;

use film::Film;

pub use onboarding::onboarding;
pub use screen::start_screen;

#[derive(Default)]
pub struct Start {
    pub step: Option<usize>,
    film: Film,
}
