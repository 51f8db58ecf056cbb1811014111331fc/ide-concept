use std::time::Duration;

use rune::{ColorScheme, Tx};

use super::slide::{Shares, Slide};
use super::{App, Popup, Screen};
use crate::features::settings::Theme;

const FRAME: Duration = Duration::from_millis(16);

impl App {
    pub fn advance(&mut self, now: f64, tx: &mut Tx) -> bool {
        self.match_window_theme(tx);

        if self.screen == Screen::Start {
            self.now = now;
            tx.wake_after(FRAME);

            return true;
        }

        let shares =
            Shares::of(self.layout, self.explorer.is_open, self.popup == Some(Popup::QuickOpen));

        if !self.has_started {
            self.slide = Slide::resting(shares);
            self.has_started = true;
            self.chat.start(now);
        }

        self.slide.go_to(shares, now);
        self.reveal_active_tabs(tx);
        let has_changed = self.chat.advance(now) | self.git.advance(now);
        let is_moving = self.git.is_busy() || self.chat.is_moving(now) || self.slide.is_moving(now);
        self.now = now;

        if is_moving {
            tx.wake_after(FRAME);
        }

        has_changed || is_moving
    }

    fn match_window_theme(&mut self, tx: &mut Tx) {
        let theme = self.settings.theme;

        if self.window_theme.replace(theme) != Some(theme) {
            tx.set_color_scheme(match theme {
                Theme::Light => ColorScheme::Light,
                Theme::Dark => ColorScheme::Dark,
                Theme::System => ColorScheme::System,
            });
        }
    }

    fn reveal_active_tabs(&mut self, tx: &mut Tx) {
        let active =
            [self.chat.sessions.active.clone(), self.editor.active.clone().unwrap_or_default()];

        for ((strip, id), revealed) in
            ["sessions", "files"].iter().zip(&active).zip(&self.revealed_tabs)
        {
            if id != revealed {
                tx.scroll_into_view_in(format!("{strip}-scroll"), format!("t-{id}"));
            }
        }

        self.revealed_tabs = active;
    }
}
