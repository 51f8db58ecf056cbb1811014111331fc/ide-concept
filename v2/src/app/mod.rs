mod frame;
mod panels;
mod reconnect;
mod scenes;
mod shortcuts;
mod slide;
mod state;
mod view;
mod window;

use rune::{Tx, Waker};

use crate::features::agents::Agents;
use crate::features::chat::Chat;
use crate::features::editor::{CHANGES, Editor};
use crate::features::explorer::Explorer;
use crate::features::git::Git;
use crate::features::review::Review;
use crate::features::search::Search;
use crate::features::settings::{Settings, Theme};
use crate::features::start::Start;
use crate::features::terminal::Terminal;
use panels::Splits;
use slide::{Shares, Slide};

pub use state::{Connection, Layout, ModelStatus, Popup, Screen};
pub use window::run;

const NAME: &str = "concept-c91e";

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
    splits: Splits,
    slide: Slide,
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
            splits: Splits::default(),
            slide: Slide::resting(Shares::of(Layout::default(), true)),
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

    pub fn open_changes(&mut self) {
        self.open_file(CHANGES);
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
}
