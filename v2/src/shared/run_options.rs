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

#[derive(Default)]
pub struct RunOptions {
    pub model: usize,
    pub reasoning: usize,
    pub agent: usize,
    pub permissions: usize,
}
