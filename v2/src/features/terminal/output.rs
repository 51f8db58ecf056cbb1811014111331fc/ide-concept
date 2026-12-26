use rune::{Cursor, El, ScrollSpec, Tx, col, row, text, text_input};
use rune_kit::Kit;

use super::{INPUT, OUTPUT};
use crate::app::App;
use crate::project;
use crate::shared::colors::added;

const SIDES: f32 = 14.0;
const GAP: f32 = 8.0;
const LINE: f32 = 19.0;

pub fn output(app: &App, kit: &Kit) -> El {
    let input = row().w_full().h(LINE).gap(GAP).children(prompt(kit)).child(input(app, kit));

    col()
        .key(OUTPUT)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(SIDES)
        .pb(GAP)
        .scroll(ScrollSpec::stick_bottom())
        .on_press(|_: &mut App, tx: &mut Tx| tx.focus(INPUT, false))
        .cursor(Cursor::Text)
        .children(app.terminal.lines.iter().map(|line| line_view(line, kit)))
        .child(input)
}

fn line_view(line: &str, kit: &Kit) -> El {
    let words = |words: &str, color| text(words.to_owned()).font(kit.ty.mono).color(color).nowrap();
    let view = row().h(LINE);

    match line.strip_prefix("$ ") {
        Some(command) => view.gap(GAP).children(prompt(kit)).child(words(command, kit.c.text_base)),
        None => view.child(words(line, kit.c.text_muted)),
    }
}

fn input(app: &App, kit: &Kit) -> El {
    text_input(&app.terminal.command, kit.ty.mono)
        .key(INPUT)
        .grow(1.0)
        .min_w(0.0)
        .color(kit.c.text_base)
        .label(format!("Command in {}", project::PATH))
        .spellcheck(false)
        .autofocus()
        .on_edit(|app: &mut App| &mut app.terminal.command)
        .on_submit(|app: &mut App, tx: &mut Tx| {
            let command = app.terminal.command.text.clone();
            app.terminal.run(&command);
            tx.scroll_to_bottom(OUTPUT);
        })
}

fn prompt(kit: &Kit) -> [El; 2] {
    let name = text(project::NAME).font(kit.ty.mono).color(kit.c.text_faint).nowrap();
    let sign = text("$").font(kit.ty.mono).color(added(kit)).nowrap();

    [name, sign]
}
