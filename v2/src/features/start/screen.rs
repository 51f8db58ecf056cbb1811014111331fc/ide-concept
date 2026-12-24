use rune::{Cx, El, Player, SurfaceFit, Tx, col, el, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use rune_theme_opencode::icons;

use crate::app::{App, Screen};
use crate::features::title_bar;
use crate::shared::eyes::{Mood, eyes};

const FILM_SHAPE: f32 = 16.0 / 9.0;
const FILM_SIDES: f32 = 64.0;
const FILM_ABOVE_AND_BELOW: f32 = 144.0;
const FILM_WIDTHS: (f32, f32) = (160.0, 1100.0);
const FILM_TO_BUTTON: f32 = 24.0;
const BUTTON_WIDTH: f32 = 164.0;
const EYES: f32 = 72.0;
const TAGLINE: &str = "Your editor when you want it, your agent when you don't";

pub fn start_screen(app: &App, cx: &Cx<App>, kit: &Kit) -> El {
    let introduction = if cx.is_reduced_motion() {
        still(app, kit)
    } else {
        film_view(&app.start.film.play(app.waker.as_ref()), cx.window_size())
    };
    let open = Button::new("Open demo")
        .icon(&icons::CUBE)
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::ExtraLarge)
        .on_press(|app: &mut App, _: &mut Tx| {
            app.open_demo();
        })
        .build(kit)
        .w(BUTTON_WIDTH);

    col().w_full().center().gap(FILM_TO_BUTTON).pb(title_bar::HEIGHT).children([introduction, open])
}

fn film_view(film: &Player, (width, height): (f32, f32)) -> El {
    let fitting = (width - FILM_SIDES)
        .min((height - title_bar::HEIGHT - FILM_ABOVE_AND_BELOW) * FILM_SHAPE)
        .clamp(FILM_WIDTHS.0, FILM_WIDTHS.1);

    el().size(fitting, fitting / FILM_SHAPE).video(film, SurfaceFit::Fit).label(TAGLINE)
}

fn still(app: &App, kit: &Kit) -> El {
    let tagline = text(TAGLINE).font(kit.ty.body_medium).color(kit.c.text_base);

    col().items_center().gap(FILM_TO_BUTTON).children([eyes(Mood::Resting, app.now, EYES), tagline])
}

impl App {
    pub fn open_demo(&mut self) -> &mut Self {
        self.screen = Screen::Workspace;
        self.start.film.stop();

        self
    }
}
