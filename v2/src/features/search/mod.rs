mod actions;
mod field;
mod palette;
mod preview;
mod result_list;
mod results;
mod target;

use rune::TextEdit;

pub use palette::search_palette;

#[derive(Clone, Copy, Default, PartialEq)]
enum Scope {
    #[default]
    All,
    Files,
    Code,
    Sessions,
    Commands,
}

impl Scope {
    const ALL: [Self; 5] = [Self::All, Self::Files, Self::Code, Self::Sessions, Self::Commands];

    fn title(self) -> &'static str {
        match self {
            Self::All => "Everything",
            Self::Files => "Files",
            Self::Code => "Code",
            Self::Sessions => "Sessions",
            Self::Commands => "Commands",
        }
    }

    fn includes(self, other: Self) -> bool {
        self == Self::All || self == other
    }
}

#[derive(Clone, Copy, PartialEq)]
enum OpenMenu {
    Scope,
    Actions,
}

#[derive(Default)]
pub struct Search {
    pub is_open: bool,
    pub query: TextEdit,
    scope: Scope,
    selected: usize,
    menu: Option<OpenMenu>,
}

impl Search {
    pub fn opened() -> Self {
        Self { is_open: true, ..Self::default() }
    }

    fn toggle(&mut self, menu: OpenMenu) {
        self.menu = (self.menu != Some(menu)).then_some(menu);
    }
}
