mod view;

use rune::{TextEdit, Tx};

use crate::features::title_bar::HEIGHT as TITLE_BAR;

pub use view::terminal_window;

const SIZE: [f32; 2] = [640.0, 400.0];
const MIN_SIZE: [f32; 2] = [480.0, 260.0];
const EDGE: f32 = 12.0;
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub at: [f32; 2],
    pub size: [f32; 2],
}

pub struct Terminal {
    pub is_open: bool,
    command: TextEdit,
    lines: Vec<String>,
    rect: Option<Rect>,
}

impl Default for Terminal {
    fn default() -> Self {
        Self { is_open: false, command: TextEdit::new(""), lines: vec![], rect: None }
    }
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
        self.lines
            .extend(output.into_iter().flat_map(|(_, lines)| lines.iter().map(|l| l.to_string())));
    }

    fn rect_in(&self, window: [f32; 2]) -> Rect {
        let under_the_button = Rect { at: [window[0], TITLE_BAR], size: SIZE };

        self.rect.unwrap_or(under_the_button).kept_in(window)
    }
}

impl Rect {
    fn kept_in(self, window: [f32; 2]) -> Self {
        let near = [EDGE, TITLE_BAR];
        let size = [0, 1].map(|axis| {
            let space = window[axis] - EDGE - near[axis];

            self.size[axis].max(MIN_SIZE[axis]).min(space)
        });
        let at =
            [0, 1].map(|axis| self.at[axis].min(window[axis] - EDGE - size[axis]).max(near[axis]));

        Self { at, size }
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

    #[test]
    fn stays_inside_the_window() {
        let window = [1000.0, 700.0];
        let rect = Rect { at: [2000.0, -50.0], size: [100.0, 5000.0] }.kept_in(window);

        assert_eq!(rect.size, [MIN_SIZE[0], 700.0 - EDGE - TITLE_BAR]);
        assert_eq!(rect.at, [1000.0 - EDGE - MIN_SIZE[0], TITLE_BAR]);
    }
}
