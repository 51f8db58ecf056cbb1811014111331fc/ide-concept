mod panels;
mod reconnect;
mod scenes;
mod shortcuts;
mod view;
mod window;

use rune::{ColorScheme, Tx, Waker};

use crate::features::agents::Agents;
use crate::features::chat::Chat;
use crate::features::editor::Editor;
use crate::features::explorer::Explorer;
use crate::features::git::Git;
use crate::features::review::Review;
use crate::features::search::Search;
use crate::features::settings::{Settings, Theme};
use crate::features::start::Start;
use crate::features::terminal::Terminal;

pub use view::{BAR_HEIGHT, EDGE};
pub use window::run;

const NAME: &str = "concept-c91e";

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Screen {
    #[default]
    Start,
    Workspace,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Layout {
    Code,
    #[default]
    Split,
    Chat,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Connection {
    #[default]
    Ready,
    Starting,
    Reconnecting,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ModelStatus {
    #[default]
    Ready,
    Limited,
    Gone,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Popup {
    AddToMessage,
    Changes,
    Crumb(usize),
    DiffScope,
    NoGit,
    Projects,
    QuickOpen,
    SessionActions,
    Worktrees,
}

pub struct App {
    pub screen: Screen,
    pub layout: Layout,
    pub connection: Connection,
    pub model_status: ModelStatus,
    pub has_git: bool,
    pub popup: Option<Popup>,
    pub now: f64,
    pub editor: Editor,
    pub explorer: Explorer,
    pub review: Review,
    pub git: Git,
    pub chat: Chat,
    pub search: Search,
    pub agents: Agents,
    pub settings: Settings,
    pub terminal: Terminal,
    pub start: Start,
    pub waker: Option<Waker>,
    splits: panels::Splits,
    slide: panels::Slide,
    has_started: bool,
    revealed_tabs: [String; 2],
    window_theme: Option<Theme>,
}

impl Default for App {
    fn default() -> Self {
        let mut app = Self {
            screen: Screen::default(),
            layout: Layout::default(),
            connection: Connection::default(),
            model_status: ModelStatus::default(),
            has_git: true,
            popup: None,
            now: 0.0,
            editor: Editor::default(),
            explorer: Explorer::default(),
            review: Review::default(),
            git: Git::default(),
            chat: Chat::default(),
            search: Search::default(),
            agents: Agents::default(),
            settings: Settings::default(),
            terminal: Terminal::default(),
            start: Start::default(),
            waker: None,
            splits: panels::Splits::default(),
            slide: panels::Slide::resting(panels::Shares::of(Layout::default(), true)),
            has_started: false,
            revealed_tabs: Default::default(),
            window_theme: None,
        };
        app.explorer.select(app.editor.active.as_deref());

        app
    }
}

impl App {
    pub fn toggle_popup(&mut self, popup: Popup) {
        self.popup = (self.popup != Some(popup)).then_some(popup);
    }

    pub fn close_popup(&mut self, popup: Popup) {
        if self.popup == Some(popup) {
            self.popup = None;
        }
    }

    pub fn open_file(&mut self, id: &str) {
        self.popup = None;
        self.editor.open(id);
        self.explorer.select(Some(id));
        self.show_files();
    }

    pub fn show_files(&mut self) {
        if self.layout == Layout::Chat {
            self.layout = Layout::Split;
        }
    }

    pub fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        self.popup = None;
    }

    pub fn open_search(&mut self) {
        self.popup = None;
        self.search = Search::opened();
    }

    pub fn toggle_terminal(&mut self, tx: &mut Tx) {
        self.popup = None;
        self.terminal.toggle(tx);
    }

    pub fn agent_note(&self) -> Option<&'static str> {
        self.chat.example_note()
    }

    fn reveal_active_tabs(&mut self, tx: &mut Tx) {
        let active = [self.chat.active.clone(), self.editor.active.clone().unwrap_or_default()];

        for ((strip, id), revealed) in
            ["sessions", "files"].iter().zip(&active).zip(&self.revealed_tabs)
        {
            if id != revealed {
                tx.scroll_into_view_in(format!("{strip}-scroll"), format!("t-{id}"));
            }
        }

        self.revealed_tabs = active;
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

    fn advance(&mut self, now: f64, tx: &mut Tx) -> bool {
        self.match_window_theme(tx);

        if self.screen == Screen::Start {
            return false;
        }

        let shares = panels::Shares::of(self.layout, self.explorer.is_open);

        if !self.has_started {
            self.slide = panels::Slide::resting(shares);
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
}

const FRAME: std::time::Duration = std::time::Duration::from_millis(16);
