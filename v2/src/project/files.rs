use super::sample_files::{FILES, Line};

pub const FOLDERS: [&str; 3] = ["src", "src/ui", "test"];

pub fn lines_of(path: &str) -> &'static [Line] {
    FILES.iter().find(|(file, _)| *file == path).map_or(&[], |(_, lines)| lines)
}

pub fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

pub fn children_of(folder: &str) -> Vec<(String, bool)> {
    let is_child = |path: &str| folder_of(path) == folder;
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
