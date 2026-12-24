pub const AUTO: usize = 0;

pub const MODELS: [&str; 7] = [
    "Auto",
    "DeepSeek V4.1 Flash Free",
    "Claude Opus 5.5",
    "Claude Sonnet 5.5",
    "Claude Haiku 5.5",
    "GPT-5",
    "Local · qwen3-coder",
];

pub const REASONING: [&str; 5] = ["Auto", "Low", "Medium", "High", "Max"];

pub const AGENTS: [(&str, &str); 4] = [
    ("Auto", "Picks what the task needs"),
    ("Build", "Writes code and runs commands"),
    ("Plan", "Reads and plans, never edits"),
    ("Review", "Reviews the diff and comments"),
];

pub const PERMISSIONS: [(&str, &str); 3] = [
    ("Ask first", "Asks before every edit or command"),
    ("Auto-edit", "Edits files, asks before commands"),
    ("Full access", "Never asks"),
];

pub const SKILL_REPLY: &str =
    "I added this to `CHANGELOG.md`: \"Click a todo to mark it as done.\"";
pub const REPLY: &str =
    "I'll add a Clear button to `list.ts` that removes the finished todos and saves the rest.";

pub const PLAN_QUESTION: &str = "Plan due dates for todos. Don't change anything yet.";
pub const PLAN_START: &str = "I'd add an optional `due` to `Todo` and sort by it in `list.ts`. I'm checking what else uses the list.";
pub const PLAN_REPLY: &str = "Nothing else uses it, so only the type and the sort need to change.";

pub const STORAGE_QUESTION: &str = "Where are todos saved?";
pub const STORAGE_ANSWER: &str = "In the browser, under the key `todos`. `load()` reads them when the app starts and `save()` writes them back after every change. Both are in `storage.ts`.";

pub const EXAMPLE_REQUEST: &str = "Let me mark a todo as done by clicking it. Add a test.";
pub const EXAMPLE_END: &str = "You can click a todo to mark it as done. Click again to undo.";
