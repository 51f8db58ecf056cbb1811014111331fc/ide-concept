use super::Scope;
use crate::app::App;
use crate::features::activity::{Activity, activity_of};
use crate::features::chat::Status;
use crate::features::editor::data::FILES;
use crate::features::editor::{CHANGES, folder_of, name_of};

const MIN_CODE_QUERY: usize = 2;
const FEW_FILES: usize = 5;
const ALL_FILES: usize = 20;
const FEW_LINES: usize = 6;
const ALL_LINES: usize = 30;
const COMMANDS: [(&str, &str, Target); 2] = [
    ("New session", "Start a fresh task in this project", Target::NewSession),
    ("Review changes", "3 files changed by the agent", Target::Review),
];

#[derive(Clone, PartialEq, Debug)]
pub enum Target {
    File(&'static str),
    Line(&'static str, usize),
    Session(String, Status),
    NewSession,
    Review,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Found {
    pub group: &'static str,
    pub title: String,
    pub detail: String,
    pub target: Target,
    pub age: &'static str,
}

impl Target {
    pub fn path(&self) -> Option<&'static str> {
        match self {
            Self::File(path) | Self::Line(path, _) => Some(path),
            _ => None,
        }
    }

    pub fn verb(&self) -> &'static str {
        match self {
            Self::File(_) => "Open file",
            Self::Line(..) => "Open line",
            Self::Session(..) => "Open session",
            Self::NewSession | Self::Review => "Run command",
        }
    }
}

pub fn results(app: &App) -> Vec<Found> {
    let query = app.search.query.text.trim().to_lowercase();
    let scope = app.search.scope;
    let is_short = scope == Scope::All;
    let mut found = vec![];

    if scope.includes(Scope::Files) {
        found.extend(files(&query, if is_short { FEW_FILES } else { ALL_FILES }));
    }

    if scope.includes(Scope::Code) && query.chars().count() >= MIN_CODE_QUERY {
        found.extend(code(&query, if is_short { FEW_LINES } else { ALL_LINES }));
    }

    if scope.includes(Scope::Sessions) {
        found.extend(sessions(app, &query));
    }

    if scope.includes(Scope::Commands) {
        found.extend(commands(&query));
    }

    found
}

fn files(query: &str, limit: usize) -> impl Iterator<Item = Found> {
    let is_wanted = move |path: &str| {
        if query.is_empty() {
            matches!(activity_of(path), Some(Activity::Changed { .. }))
        } else {
            path.to_lowercase().contains(query)
        }
    };
    let group = if query.is_empty() { "Agent changed" } else { "Files" };

    FILES.iter().filter(move |(path, _)| is_wanted(path)).take(limit).map(move |(path, _)| {
        let folder = folder_of(path);

        Found {
            group,
            title: name_of(path).into(),
            detail: if folder.is_empty() { "root" } else { folder }.into(),
            target: Target::File(path),
            age: "",
        }
    })
}

fn code(query: &str, limit: usize) -> impl Iterator<Item = Found> {
    FILES
        .iter()
        .flat_map(|(path, lines)| {
            lines.iter().enumerate().map(move |(line, (code, _))| (*path, line, *code))
        })
        .filter(move |(_, _, code)| code.to_lowercase().contains(query))
        .take(limit)
        .map(|(path, line, code)| Found {
            group: "In code",
            title: code.trim().into(),
            detail: format!("{}:{}", name_of(path), line + 1),
            target: Target::Line(path, line),
            age: "",
        })
}

fn sessions(app: &App, query: &str) -> impl Iterator<Item = Found> {
    let group = if query.is_empty() { "Recent sessions" } else { "Sessions" };
    let sessions = app.chat.sessions.iter().filter(move |session| {
        session.title.to_lowercase().contains(query) || session.branch().contains(query)
    });

    sessions.map(move |session| Found {
        group,
        title: session.title.clone(),
        detail: session.branch().into(),
        target: Target::Session(session.id.clone(), session.status),
        age: session.age,
    })
}

fn commands(query: &str) -> impl Iterator<Item = Found> {
    COMMANDS
        .into_iter()
        .filter(move |(title, detail, _)| {
            format!("{title}\n{detail}").to_lowercase().contains(query)
        })
        .map(|(title, detail, target)| Found {
            group: "Commands",
            title: title.into(),
            detail: detail.into(),
            target,
            age: "",
        })
}

pub fn go_to(app: &mut App, target: &Target) {
    app.search.is_open = false;

    match target {
        Target::File(path) | Target::Line(path, _) => app.open_file(path),
        Target::Session(id, _) => app.chat.select(id),
        Target::NewSession => app.chat.new_session(app.now),
        Target::Review => app.open_file(CHANGES),
    }
}

#[cfg(test)]
mod tests {
    use rune::TextEdit;

    use super::*;

    fn groups(query: &str, scope: Scope) -> Vec<(&'static str, usize)> {
        let mut app = App::default();
        app.search.query = TextEdit::new(query);
        app.search.scope = scope;
        let mut groups: Vec<(&str, usize)> = vec![];

        for found in results(&app) {
            match groups.last_mut() {
                Some((group, count)) if *group == found.group => *count += 1,
                _ => groups.push((found.group, 1)),
            }
        }

        groups
    }

    #[test]
    fn starts_with_changes_sessions_and_commands() {
        let found = groups("", Scope::All);

        assert_eq!(found, [("Agent changed", 3), ("Recent sessions", 3), ("Commands", 2)]);
    }

    #[test]
    fn limits_each_group_until_a_scope_is_chosen() {
        assert_eq!(groups("todo", Scope::All), [("Files", 2), ("In code", 6)]);
        assert!(groups("todo", Scope::Code)[0].1 > FEW_LINES);
        assert!(groups("t", Scope::Code).is_empty());
        assert!(groups("nothing here", Scope::All).is_empty());
    }
}
