use rune::{Cursor, Cx, Drag, El, Icon, Phase, Tx, col, el, icon, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use super::output::output;
use super::rect::Rect;
use crate::app::App;
use crate::project;
use crate::shared::glass;
use crate::shared::widgets::icon_button;

const HEADER: f32 = 34.0;
const HEADER_START: f32 = 14.0;
const HEADER_END: f32 = 8.0;
const CORNER: f32 = 18.0;
const CORNER_MARK: f32 = 12.0;
static RESIZE: Icon = Icon {
    name: "resize",
    view: 12.0,
    body: r#"<path d="M10 3v1a6 6 0 0 1-6 6H3" stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round"/>"#,
};

pub fn terminal_window(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) {
    if !app.terminal.is_open {
        return;
    }

    let window = cx.window_size().into();
    let rect = app.terminal.rect_in(window);
    let view = col()
        .key("terminal window")
        .absolute(rect.at[0], rect.at[1])
        .size(rect.size[0], rect.size[1])
        .radius(kit.radius.xl)
        .role("dialog")
        .label("Terminal")
        .children([header(window, kit), output(app, kit), corner(rect, window, kit)]);

    layer.push(glass::floating(view, kit));
}

fn header(window: [f32; 2], kit: &Kit) -> El {
    let title = text(project::PATH).font(kit.ty.small).color(kit.c.text_muted).nowrap();
    let close = icon_button(
        "close terminal",
        &icons::XMARK_SMALL,
        "Close terminal",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.terminal.is_open = false,
    );

    row()
        .w_full()
        .h(HEADER)
        .pl(HEADER_START)
        .pr(HEADER_END)
        .center_y()
        .cursor(Cursor::Grab)
        .on_drag(move |app: &mut App, drag: &mut Drag, _: &mut Tx| {
            change(app, window, drag, |rect, by| {
                rect.at = [rect.at[0] + by[0], rect.at[1] + by[1]];
            });
        })
        .children([title, el().grow(1.0), close])
}

fn corner(rect: Rect, window: [f32; 2], kit: &Kit) -> El {
    el().absolute(rect.size[0] - CORNER, rect.size[1] - CORNER)
        .size(CORNER, CORNER)
        .cursor(Cursor::ResizeNwse)
        .label("Resize terminal")
        .on_drag(move |app: &mut App, drag: &mut Drag, _: &mut Tx| {
            change(app, window, drag, |rect, by| {
                rect.size = [rect.size[0] + by[0], rect.size[1] + by[1]];
            });
        })
        .child(icon(&RESIZE, CORNER_MARK).color(kit.c.icon_faint))
}

fn change(app: &mut App, window: [f32; 2], drag: &Drag, move_by: fn(&mut Rect, [f32; 2])) {
    if matches!(drag.phase, Phase::Move) {
        let mut rect = app.terminal.rect_in(window);
        move_by(&mut rect, [drag.dx, drag.dy]);
        app.terminal.rect = Some(rect.kept_in(window));
    }
}
