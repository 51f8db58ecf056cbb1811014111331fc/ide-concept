use super::{Item, Kind, Profile};

pub const ACCESS: [&str; 3] = ["Ask first", "Allow", "Never"];
pub const THINKING: [&str; 4] = ["Auto", "Low", "Medium", "High"];
const PROJECTS: [(&str, &str); 3] = [
    ("todo-app", "~/code/todo-app"),
    ("weather-app", "~/code/weather-app"),
    ("portfolio", "~/code/portfolio"),
];

struct Sample {
    kind: Kind,
    name: &'static str,
    when: &'static str,
    projects: &'static [&'static str],
    is_on: bool,
    instructions: &'static str,
    skills: &'static [&'static str],
    can_run: usize,
}

const SAMPLES: [Sample; 8] = [
    Sample {
        kind: Kind::Agent,
        name: "reviewer",
        when: "Reviews diffs the way the team does",
        projects: &["todo-app", "weather-app"],
        is_on: true,
        instructions: "Review like the team does: bugs first, then naming.\nQuote the line for every comment.\nNever block on style alone.",
        skills: &["review-pr", "commit-style"],
        can_run: 0,
    },
    Sample {
        kind: Kind::Agent,
        name: "release-bot",
        when: "Cuts a release and writes the notes",
        projects: &["todo-app"],
        is_on: true,
        instructions: "Tag the release, then write notes from merged PRs.",
        skills: &["release-notes"],
        can_run: 1,
    },
    Sample {
        kind: Kind::Agent,
        name: "tester",
        when: "Writes the tests and runs them",
        projects: &[],
        is_on: false,
        instructions: "Every change needs a test.",
        skills: &["write-tests"],
        can_run: 0,
    },
    Sample {
        kind: Kind::Skill,
        name: "release-notes",
        when: "Use when writing release notes from merged changes",
        projects: &["todo-app"],
        is_on: true,
        instructions: "## Steps\n1. Read merged PRs since the last tag\n2. Group them as Added, Changed, Fixed\n3. One line per change, user-facing words\n4. Link each line to its PR\n\n## Avoid\n- Internal refactors and test-only changes",
        skills: &[],
        can_run: 0,
    },
    Sample {
        kind: Kind::Skill,
        name: "review-pr",
        when: "Use when reviewing a pull request for bugs and style",
        projects: &["todo-app"],
        is_on: true,
        instructions: "## Steps\n1. Read the diff against the base branch\n2. Flag bugs first, then style\n3. Quote the line for each comment\n\n## Avoid\n- Nits on generated files",
        skills: &[],
        can_run: 0,
    },
    Sample {
        kind: Kind::Skill,
        name: "write-tests",
        when: "Use when adding or changing tests",
        projects: &["todo-app"],
        is_on: false,
        instructions: "- One behavior per test\n- Name the test after what the user sees",
        skills: &[],
        can_run: 0,
    },
    Sample {
        kind: Kind::Skill,
        name: "commit-style",
        when: "Use when writing commit messages",
        projects: &[],
        is_on: true,
        instructions: "- Imperative subject under 60 characters\n- Body explains why",
        skills: &[],
        can_run: 0,
    },
    Sample {
        kind: Kind::Skill,
        name: "explain-code",
        when: "Use when asked how a piece of code works",
        projects: &[],
        is_on: true,
        instructions: "- Start from the entry point\n- Name the files you read",
        skills: &[],
        can_run: 0,
    },
];

pub fn projects() -> Vec<(String, String)> {
    PROJECTS.map(|(name, path)| (name.into(), path.into())).to_vec()
}

pub fn items() -> Vec<Item> {
    SAMPLES
        .iter()
        .enumerate()
        .map(|(id, sample)| Item {
            id,
            kind: sample.kind,
            name: sample.name.into(),
            when: sample.when.into(),
            instructions: sample.instructions.into(),
            is_on: sample.is_on,
            is_personal: sample.projects.is_empty(),
            projects: owned(sample.projects),
            profile: Profile {
                skills: owned(sample.skills),
                can_run: sample.can_run,
                ..Profile::default()
            },
        })
        .collect()
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}
