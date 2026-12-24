use rune::{Key, KeyEvent, Tx};

use super::{App, Layout, Screen};

impl App {
    pub fn key(&mut self, key: &KeyEvent, tx: &mut Tx) -> bool {
        if matches!(key.key, Key::Escape) {
            return self.dismiss();
        }

        if self.screen == Screen::Start || key.mods.shift || key.mods.alt {
            return false;
        }

        if key.is_command('s') {
            self.open_search();
        } else if key.is_command('f') {
            self.explorer.is_open = !self.explorer.is_open;
        } else if key.is_command('t') {
            self.toggle_terminal(tx);
        } else if key.is_command('1') {
            self.set_layout(Layout::Code);
        } else if key.is_command('2') {
            self.set_layout(Layout::Split);
        } else if key.is_command('3') {
            self.set_layout(Layout::Chat);
        } else {
            return false;
        }

        true
    }

    fn dismiss(&mut self) -> bool {
        for is_open in
            [&mut self.terminal.is_open, &mut self.settings.is_open, &mut self.chat.shows_settings]
        {
            if std::mem::take(is_open) {
                return true;
            }
        }

        false
    }
}
