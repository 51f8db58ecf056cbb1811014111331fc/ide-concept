mod menu;
mod quick_open;
mod view;

use rune::TextEdit;
use rune_kit::{FileNode, FileTree, TreeModel};

use super::editor::data::FILES;

pub use view::explorer_panel;

const FOLDERS: [&str; 3] = ["src", "src/ui", "test"];
const OPEN_FOLDERS: [&str; 2] = ["src", "test"];

pub struct MenuTarget {
    path: Option<String>,
    at: [f32; 2],
}

pub struct Explorer {
    pub is_open: bool,
    pub tree: TreeModel<FileNode<()>>,
    pub query: TextEdit,
    pub menu: Option<MenuTarget>,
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

struct Related {
    file: &'static str,
    imports: &'static [&'static str],
    used_by: &'static [&'static str],
    tests: &'static [&'static str],
}

const RELATED: [Related; 6] = [
    Related {
        file: "src/todos.ts",
        imports: &["src/storage.ts"],
        used_by: &["src/ui/item.ts", "src/ui/list.ts"],
        tests: &["test/todos.test.ts"],
    },
    Related {
        file: "src/storage.ts",
        imports: &["src/todos.ts"],
        used_by: &["src/todos.ts"],
        tests: &[],
    },
    Related { file: "src/main.ts", imports: &["src/ui/list.ts"], used_by: &[], tests: &[] },
    Related {
        file: "src/ui/item.ts",
        imports: &["src/todos.ts"],
        used_by: &["src/ui/list.ts"],
        tests: &[],
    },
    Related {
        file: "src/ui/list.ts",
        imports: &["src/todos.ts", "src/ui/item.ts"],
        used_by: &["src/main.ts"],
        tests: &[],
    },
    Related { file: "test/todos.test.ts", imports: &["src/todos.ts"], used_by: &[], tests: &[] },
];

pub fn children_of(folder: &str) -> Vec<(String, bool)> {
    let is_child = |path: &str| super::editor::folder_of(path) == folder;
    let folders = FOLDERS.iter().filter(|path| is_child(path)).map(|path| (path.to_string(), true));
    let mut files: Vec<_> = FILES
        .iter()
        .filter(|(path, _)| is_child(path))
        .map(|(path, _)| (path.to_string(), false))
        .collect();
    files.sort();

    folders.chain(files).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_folders_before_files() {
        let names: Vec<_> = children_of("src").into_iter().map(|(path, _)| path).collect();

        assert_eq!(names, ["src/ui", "src/main.ts", "src/storage.ts", "src/todos.ts"]);
    }
}
