mod output;
mod rect;
mod window;

use rune::{TextEdit, Tx};

use rect::Rect;

pub use window::terminal_window;

const INPUT: &str = "terminal input";
const OUTPUT: &str = "terminal output";
const OUTPUTS: [(&str, &[&str]); 3] = [
    (
        "npm test",
        &[
            "",
            " ✓ test/todos.test.ts (1 test)",
            "",
            " Test Files  1 passed (1)",
            "      Tests  1 passed (1)",
            "   Duration  212ms",
            "",
        ],
    ),
    (
        "npm run dev",
        &["", "  VITE ready in 184 ms", "", "  ➜  Local:   http://localhost:5173/", ""],
    ),
    ("git status -s", &[" M src/todos.ts", " M src/ui/item.ts", "?? test/todos.test.ts"]),
];

#[derive(Default)]
pub struct Terminal {
    pub is_open: bool,
    command: TextEdit,
    lines: Vec<String>,
    rect: Option<Rect>,
}

impl Terminal {
    pub fn toggle(&mut self, tx: &mut Tx) {
        self.is_open = !self.is_open;

        if self.is_open {
            tx.focus_when_shown(INPUT, false);
        }
    }

    pub fn run(&mut self, command: &str) {
        let command = command.trim();
        self.command.replace_text("");

        if command == "clear" {
            return self.lines.clear();
        }

        let output = OUTPUTS.iter().find(|(name, _)| *name == command);
        self.lines.push(format!("$ {command}"));

        if let Some((_, lines)) = output {
            self.lines.extend(lines.iter().map(|line| line.to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_and_clears() {
        let mut terminal = Terminal::default();
        terminal.run(" git status -s ");
        assert_eq!(terminal.lines.len(), 4);
        assert_eq!(terminal.lines[0], "$ git status -s");

        terminal.run("clear");
        assert!(terminal.lines.is_empty());
    }
}
