mod breadcrumbs;
mod code;
pub mod data;
mod tabs;
mod view;

use rune_kit::shell::TabDragState;

pub use tabs::item_icon;
pub use view::editor_panel;

pub const CHANGES: &str = "changes";
const FIRST_FILE: &str = "src/todos.ts";

pub struct Editor {
    pub tabs: Vec<String>,
    pub active: Option<String>,
    pub history: Vec<String>,
    history_index: usize,
    drag: TabDragState,
    crumb_folder: Option<String>,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            tabs: vec![FIRST_FILE.into()],
            active: Some(FIRST_FILE.into()),
            history: vec![FIRST_FILE.into()],
            history_index: 0,
            drag: TabDragState::default(),
            crumb_folder: None,
        }
    }
}

impl Editor {
    pub fn open(&mut self, id: &str) {
        if !self.tabs.iter().any(|tab| tab == id) {
            self.tabs.push(id.into());
        }

        if self.active.as_deref() == Some(id) {
            return;
        }

        self.history.truncate(self.history_index + 1);
        self.history.push(id.into());
        self.history_index = self.history.len() - 1;
        self.active = Some(id.into());
    }

    fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    fn can_go_forward(&self) -> bool {
        self.history_index + 1 < self.history.len()
    }

    fn go_back(&mut self) {
        if self.can_go_back() {
            self.show_from_history(self.history_index - 1);
        }
    }

    fn go_forward(&mut self) {
        if self.can_go_forward() {
            self.show_from_history(self.history_index + 1);
        }
    }

    fn show_from_history(&mut self, index: usize) {
        let id = self.history[index].clone();
        self.history_index = index;

        if !self.tabs.contains(&id) {
            self.tabs.push(id.clone());
        }

        self.active = Some(id);
    }

    pub fn close(&mut self, id: &str) {
        let Some(index) = self.tabs.iter().position(|tab| tab == id) else { return };
        self.tabs.remove(index);

        if self.active.as_deref() == Some(id) {
            self.active = self.tabs.get(index.saturating_sub(1)).cloned();
        }
    }
}

pub fn title_of(id: &str) -> &str {
    if id == CHANGES { "Changes" } else { name_of(id) }
}

pub fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_back_and_forward() {
        let mut editor = Editor::default();
        editor.open("a.ts");
        editor.open("b.ts");
        editor.go_back();
        assert_eq!(editor.active.as_deref(), Some("a.ts"));

        editor.go_forward();
        assert_eq!(editor.active.as_deref(), Some("b.ts"));

        editor.go_back();
        editor.open("c.ts");
        assert!(!editor.can_go_forward());
    }

    #[test]
    fn closing_the_active_tab_shows_its_neighbour() {
        let mut editor = Editor::default();
        editor.open("a.ts");
        editor.close("a.ts");
        assert_eq!(editor.active.as_deref(), Some(FIRST_FILE));

        editor.go_back();
        editor.close(FIRST_FILE);
        assert_eq!(editor.active, None);
    }
}
