mod loading;
mod menu;
mod panel;
mod quick_open;
mod tree;

use rune::TextEdit;
use rune_kit::{FileNode, FileTree, TreeModel};

use crate::project::{FILES, FOLDERS};

pub use panel::explorer_panel;

const OPEN_FOLDERS: [&str; 2] = ["src", "test"];

struct MenuTarget {
    path: Option<String>,
    at: [f32; 2],
}

pub struct Explorer {
    pub is_open: bool,
    tree: TreeModel<FileNode<()>>,
    query: TextEdit,
    menu: Option<MenuTarget>,
}

impl Default for Explorer {
    fn default() -> Self {
        let mut tree = FileTree::new().build(FILES.iter().map(|(path, _)| (*path, ())));
        tree.collapse_all();
        OPEN_FOLDERS.iter().for_each(|folder| tree.set_expanded(folder, true));

        Self { is_open: true, tree, query: TextEdit::new(""), menu: None }
    }
}

impl Explorer {
    #[cfg(test)]
    pub fn query(&self) -> &str {
        &self.query.text
    }

    fn has_open_folder(&self) -> bool {
        FOLDERS.iter().any(|folder| self.tree.is_expanded(folder))
    }

    pub fn reveal(&mut self, path: &str) {
        self.tree.expand_to(path);
        self.select(Some(path));
    }

    pub fn select(&mut self, path: Option<&str>) {
        self.tree.clear_selection();

        if let Some(path) = path.filter(|path| self.tree.contains(path)) {
            self.tree.select(path);
        }
    }
}
