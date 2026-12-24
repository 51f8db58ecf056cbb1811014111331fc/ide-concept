use rune::tok::TextStyle;
use rune::{El, ScrollSpec, col, el, row, text};
use rune_kit::Kit;

use crate::app::App;
use crate::project::{Change, Line, lines_of};
use crate::shared::colors::{added, modified};
use crate::shared::highlight::code_line;

const LINE_GAP: f32 = 8.0;
const NUMBER_SMALLER_BY: f32 = 1.0;
const NUMBERS: f32 = 44.0;
const NO_NUMBERS: f32 = 12.0;
const NUMBER_GAP: f32 = 14.0;
const MARK: f32 = 3.0;
const PADDING: f32 = 6.0;

pub fn code_view(app: &App, path: &str, kit: &Kit) -> El {
    let rows =
        lines_of(path).iter().enumerate().map(|(index, line)| code_row(app, index, line, kit));

    col()
        .key(format!("code {path}"))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .py(PADDING)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(rows)
}

fn code_row(app: &App, index: usize, (code, change): &Line, kit: &Kit) -> El {
    let size = app.settings.font_size;
    let height = size + LINE_GAP;
    let style = TextStyle::new(size, 400.0).mono().lh(height);
    let number_style = TextStyle::new(size - NUMBER_SMALLER_BY, 400.0).mono().lh(height);
    let is_current = *change == Change::Current;
    let mark = match change {
        Change::None => None,
        Change::Added | Change::Current => Some(added(kit)),
        Change::Modified => Some(modified(kit)),
    };
    let mark = mark.into_iter().fold(el().size(MARK, height), |mark, color| mark.fill(color));
    let number_color = if is_current { kit.c.text_base } else { kit.c.text_faint };
    let numbers = if app.settings.shows_line_numbers {
        let number = text((index + 1).to_string()).font(number_style).color(number_color).nowrap();

        row().w(NUMBERS).justify_end().pr(NUMBER_GAP).child(number).a11y_hidden()
    } else {
        el().w(NO_NUMBERS)
    };
    let line =
        row().w_full().h(height).child(mark).child(numbers).child(code_line(code, kit).font(style));

    if is_current { line.fill(kit.c.hover) } else { line }
}
