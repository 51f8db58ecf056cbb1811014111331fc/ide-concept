use rune::{App as Window, AppSpec, Chrome};

use super::scenes::SCENES;
use super::view::view;
use super::{App, NAME};

const SIZE: (f32, f32) = (1500.0, 900.0);
const MIN_SIZE: (f32, f32) = (900.0, 560.0);
const WINDOW_BUTTONS: (f32, f32) = (16.0, 15.0);

pub fn run() {
    let spec = AppSpec::<App> {
        min_size: Some(MIN_SIZE),
        poll: Some(App::advance),
        on_key: Some(App::key),
        setup: Some(|app, waker| {
            app.waker = Some(waker);
        }),
        scenes: SCENES,
        fonts: rune_theme_opencode::FONTS,
        families: rune_theme_opencode::FAMILIES,
        ..AppSpec::new(NAME, SIZE, App::default, view)
    };
    let chrome = Chrome {
        full_size_content: true,
        traffic_lights: Some(WINDOW_BUTTONS),
        drag_regions: true,
    };

    Window::new(spec).transparent(true).chrome(chrome).run();
}
