use rune::Icon;
use rune_theme_opencode::icons;

use super::related::RELATED;
use crate::project::{FILES, files_read, name_of};
use crate::shared::icons::CLOCK;

const MAX_RECENT: usize = 5;

pub struct Group {
    pub title: String,
    pub icon: &'static Icon,
    pub files: Vec<String>,
}

pub fn suggestions(query: &str, active: Option<&str>, history: &[String]) -> Vec<Group> {
    let mut groups = if query.is_empty() {
        without_a_query(active, history)
    } else {
        vec![group("Files", &icons::MAGNIFYING_GLASS, matching(query))]
    };
    groups.retain(|group| !group.files.is_empty());

    groups
}

fn without_a_query(active: Option<&str>, history: &[String]) -> Vec<Group> {
    let related = RELATED.iter().find(|related| Some(related.file) == active);
    let related = related.into_iter().flat_map(|related| {
        let imported = format!("Imported by {}", name_of(related.file));

        [
            group(imported, &icons::DOWNLOAD, owned(related.imports)),
            group("Uses it", &icons::FORK, owned(related.used_by)),
            group("Tests", &icons::FLASK, owned(related.tests)),
        ]
    });

    std::iter::once(group("Recent", &CLOCK, recent(active, history)))
        .chain(related)
        .chain([group("Agent read", &icons::EYE, files_read().map(str::to_owned).collect())])
        .collect()
}

fn group(title: impl Into<String>, icon: &'static Icon, files: Vec<String>) -> Group {
    Group { title: title.into(), icon, files }
}

fn owned(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| file.to_string()).collect()
}

fn matching(query: &str) -> Vec<String> {
    let query = query.to_lowercase();

    FILES
        .iter()
        .filter(|(path, _)| path.to_lowercase().contains(&query))
        .map(|(path, _)| path.to_string())
        .collect()
}

fn recent(active: Option<&str>, history: &[String]) -> Vec<String> {
    let mut files: Vec<String> = vec![];

    for file in history.iter().rev() {
        if Some(file.as_str()) != active && !files.contains(file) {
            files.push(file.clone());
        }
    }

    files.truncate(MAX_RECENT);
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_related_files_until_something_is_typed() {
        let titles = |query| -> Vec<String> {
            suggestions(query, Some("src/todos.ts"), &["src/todos.ts".into()])
                .into_iter()
                .map(|group| group.title)
                .collect()
        };

        assert_eq!(titles(""), ["Imported by todos.ts", "Uses it", "Tests", "Agent read"]);
        assert_eq!(titles("TODOS"), ["Files"]);
        assert!(titles("nothing").is_empty());
    }

    #[test]
    fn recent_files_are_newest_first_without_repeats() {
        let history = ["a", "b", "a", "c"].map(String::from);

        assert_eq!(recent(Some("c"), &history), ["a", "b"]);
    }
}
