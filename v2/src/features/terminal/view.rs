use rune::{Cursor, Drag, El, Phase, ScrollSpec, Tx, col, el, icon, row, text, text_input};
use rune::{Cx, Icon};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use super::{INPUT, OUTPUT, Rect};
use crate::app::App;
use crate::features::editor::data::PROJECT;
use crate::shared::colors::added;
use crate::shared::glass;
use crate::shared::widgets::icon_button;

const PROJECT_PATH: &str = "~/code/todo-app";
const HEADER: f32 = 34.0;
const SIDES: f32 = 14.0;
const GAP: f32 = 8.0;
const LINE: f32 = 19.0;
const CORNER: f32 = 18.0;
static RESIZE: Icon = Icon {
    name: "resize",
    view: 12.0,
    body: r#"<path d="M10 3v1a6 6 0 0 1-6 6H3" stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round"/>"#,
};

pub fn terminal_window(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) {
    if !app.terminal.is_open {
        return;
    }

    let window: [f32; 2] = cx.window_size().into();
    let rect = app.terminal.rect_in(window);
    let close = icon_button(
        "close terminal",
        &icons::XMARK_SMALL,
        "Close terminal",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.terminal.is_open = false,
    );
    let title = text(PROJECT_PATH).font(kit.ty.small).color(kit.c.text_muted).nowrap();
    let header = row()
        .w_full()
        .h(HEADER)
        .pl(SIDES)
        .pr(GAP)
        .center_y()
        .cursor(Cursor::Grab)
        .on_drag(move |app: &mut App, drag: &mut Drag, _: &mut Tx| {
            change(app, window, drag, |rect, by| {
                rect.at = [rect.at[0] + by[0], rect.at[1] + by[1]];
            });
        })
        .children([title, el().grow(1.0), close]);
    let corner = el()
        .absolute(rect.size[0] - CORNER, rect.size[1] - CORNER)
        .size(CORNER, CORNER)
        .cursor(Cursor::ResizeNwse)
        .label("Resize terminal")
        .on_drag(move |app: &mut App, drag: &mut Drag, _: &mut Tx| {
            change(app, window, drag, |rect, by| {
                rect.size = [rect.size[0] + by[0], rect.size[1] + by[1]];
            });
        })
        .child(icon(&RESIZE, CORNER - 6.0).color(kit.c.icon_faint));
    let view = col()
        .key("terminal window")
        .absolute(rect.at[0], rect.at[1])
        .size(rect.size[0], rect.size[1])
        .radius(kit.radius.xl)
        .role("dialog")
        .label("Terminal")
        .children([header, output(app, kit), corner]);

    layer.push(glass::floating(view, kit));
}

fn change(app: &mut App, window: [f32; 2], drag: &Drag, move_by: fn(&mut Rect, [f32; 2])) {
    if matches!(drag.phase, Phase::Move) {
        let mut rect = app.terminal.rect_in(window);
        move_by(&mut rect, [drag.dx, drag.dy]);
        app.terminal.rect = Some(rect.kept_in(window));
    }
}

fn output(app: &App, kit: &Kit) -> El {
    let font = kit.ty.mono;
    let lines = app.terminal.lines.iter().map(|line| match line.strip_prefix("$ ") {
        Some(command) => row()
            .h(LINE)
            .gap(GAP)
            .children(prompt(kit))
            .child(text(command.to_owned()).font(font).color(kit.c.text_base).nowrap()),
        None => row().h(LINE).child(text(line.clone()).font(font).color(kit.c.text_muted).nowrap()),
    });
    let input = text_input(&app.terminal.command, font)
        .key(INPUT)
        .grow(1.0)
        .min_w(0.0)
        .color(kit.c.text_base)
        .label(format!("Command in {PROJECT_PATH}"))
        .spellcheck(false)
        .autofocus()
        .on_edit(|app: &mut App| &mut app.terminal.command)
        .on_submit(|app: &mut App, tx: &mut Tx| {
            let command = app.terminal.command.text.clone();
            app.terminal.run(&command);
            tx.scroll_to_bottom(OUTPUT);
        });

    col()
        .key(OUTPUT)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(SIDES)
        .pb(GAP)
        .scroll(ScrollSpec::stick_bottom())
        .on_press(|_: &mut App, tx: &mut Tx| tx.focus(INPUT, false))
        .children(lines)
        .child(row().w_full().h(LINE).gap(GAP).children(prompt(kit)).child(input))
}

fn prompt(kit: &Kit) -> [El; 2] {
    let name = text(PROJECT).font(kit.ty.mono).color(kit.c.text_faint).nowrap();
    let sign = text("$").font(kit.ty.mono).color(added(kit)).nowrap();

    [name, sign]
}
