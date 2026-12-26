use rune::{Cursor, Cx, El, col, el, row};
use rune_kit::Kit;
use rune_kit::shell::SplitPane;

use super::panels::{CHAT_MIN, EDITOR_MIN, HANDLE, Panels, Splits, TREE_MIN};
use super::reconnect::reconnect_bar;
use super::{App, Connection, Layout, Screen};
use crate::features::agents::agents_dialog;
use crate::features::chat::chat_panel;
use crate::features::editor::editor_panel;
use crate::features::explorer::explorer_panel;
use crate::features::search::search_palette;
use crate::features::settings::{Theme, settings_window};
use crate::features::start::{onboarding, start_screen};
use crate::features::terminal::terminal_window;
use crate::features::title_bar::title_bar;
use crate::shared::glass;
use crate::shared::sizes::WINDOW_EDGE as EDGE;

pub fn view(app: &App, cx: &mut Cx<App>) -> El {
    cx.press_cursor(Cursor::Pointer);

    let is_at_start = app.screen == Screen::Start;
    let is_dark = match app.settings.theme {
        _ if is_at_start => true,
        Theme::Light => false,
        Theme::Dark => true,
        Theme::System => cx.system_dark(),
    };
    let kit = if is_at_start { rune_theme_opencode::kit(is_dark) } else { glass::kit(is_dark) };
    let mut layer = vec![];
    let page =
        if is_at_start { start_screen(app, cx, kit) } else { workspace(app, cx, kit, &mut layer) };
    let reconnecting = (app.connection == Connection::Reconnecting).then(|| reconnect_bar(kit));
    let body = col()
        .w_full()
        .h_full()
        .child(title_bar(app, kit, &mut layer))
        .children(reconnecting)
        .child(page.grow(1.0).min_h(0.0));

    terminal_window(app, cx, kit, &mut layer);
    search_palette(app, cx, kit, &mut layer);
    agents_dialog(app, cx, kit, &mut layer);
    settings_window(app, cx, kit, &mut layer);
    onboarding(app, kit, &mut layer);

    let backdrop = if is_at_start { glass::solid_window(is_dark) } else { glass::window(is_dark) };
    let window = el().w_full().h_full().children([backdrop, body]);

    rune_kit::root(window, layer.into_iter().map(keep_arrow))
}

/// Popups catch clicks on their own background, which is not a button.
fn keep_arrow(mut popup: El) -> El {
    popup.children = std::mem::take(&mut popup.children).into_iter().map(keep_arrow).collect();

    if popup.role_name() == "none" { popup.cursor(Cursor::Default) } else { popup }
}

fn workspace(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) -> El {
    let shares = if cx.is_reduced_motion() { app.slide.end() } else { app.slide.at(app.now) };
    let panels = Panels::new(shares, &app.splits, cx.window_size().0 - EDGE * 2.0);
    let files = files(app, cx, &panels, shares.quick_open, kit, layer);
    let chat = panel(app.layout == Layout::Code, layer, |layer| {
        glass::card(chat_panel(app, cx, kit, layer), kit)
    });
    let ratio = panels.files / (panels.files + panels.chat);
    let view = split("chat split", ratio, files, chat, (EDITOR_MIN, CHAT_MIN), kit, |splits| {
        &mut splits.chat
    });
    let strip = strip(panels.files_left, panels.files + HANDLE + panels.chat, view);

    row().w_full().px(EDGE).pb(EDGE).child(strip)
}

fn files(
    app: &App,
    cx: &mut Cx<App>,
    panels: &Panels,
    quick_open: f32,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let is_hidden = app.layout == Layout::Chat;
    let editor =
        panel(is_hidden, layer, |layer| glass::card(editor_panel(app, cx, kit, layer), kit));
    let tree = panel(is_hidden || !app.explorer.is_open, layer, |layer| {
        glass::card(explorer_panel(app, cx, quick_open, kit, layer), kit)
    });
    let width = panels.files - panels.tree_left;
    let ratio = panels.tree / (width - HANDLE);
    let ratio_of: fn(&mut Splits) -> &mut f32 = match app.layout {
        Layout::Code => |splits| &mut splits.tree_beside_code,
        _ => |splits| &mut splits.tree,
    };
    let view = split("tree split", ratio, tree, editor, (TREE_MIN, EDITOR_MIN), kit, ratio_of);

    strip(panels.tree_left, width, view)
}

fn panel(is_hidden: bool, layer: &mut Vec<El>, build: impl FnOnce(&mut Vec<El>) -> El) -> El {
    if is_hidden { build(&mut vec![]).inert() } else { build(layer) }
}

fn strip(left: f32, width: f32, view: El) -> El {
    el().grow(1.0).min_w(0.0).h_full().child(el().absolute(left, 0.0).w(width).h_full().child(view))
}

fn split(
    key: &str,
    ratio: f32,
    first: El,
    second: El,
    min_sizes: (f32, f32),
    kit: &Kit,
    ratio_of: fn(&mut Splits) -> &mut f32,
) -> El {
    SplitPane::horizontal(ratio, first, second)
        .key(key)
        .divider_width(HANDLE)
        .handle_size(HANDLE)
        .divider_color(kit.c.bg_deep)
        .hover_color(kit.c.bg_deep)
        .active_color(kit.c.bg_deep)
        .min_sizes(min_sizes.0, min_sizes.1)
        .on_change(move |app: &mut App, ratio| *ratio_of(&mut app.splits) = ratio)
        .build(kit)
}

#[cfg(test)]
mod tests {
    use rune::{Env, Key, KeyEvent, Mods, Runtime};

    use super::*;
    use crate::app::Popup;

    fn cursor_at(app: App, point: (f32, f32)) -> Cursor {
        let mut window = Runtime::new(app, view, (1360.0, 765.0), Env::new(true, 1.0));
        window.frame(0.0);
        window.settle_all();
        window.frame(0.0);
        window.pointer_move(point.0, point.1);

        window.cursor()
    }

    #[test]
    fn only_controls_show_the_hand() {
        let search = || {
            let mut app = App::default();
            app.open_demo().open_search();
            app
        };
        let result = (400.0, 235.0);
        let empty_footer = (680.0, 614.0);
        let behind_the_dialog = (680.0, 720.0);

        assert_eq!(cursor_at(search(), result), Cursor::Pointer);
        assert_eq!(cursor_at(search(), empty_footer), Cursor::Default);
        assert_eq!(cursor_at(search(), behind_the_dialog), Cursor::Default);
    }

    #[test]
    fn quick_open_takes_typing_on_the_first_click_and_closes_on_escape() {
        let mut app = App::default();
        app.open_demo();
        let mut window = Runtime::new(app, view, (1360.0, 765.0), Env::new(true, 1.0));
        let press = |key| KeyEvent { key, mods: Mods::default() };
        window.frame(0.0);
        window.settle_all();
        window.frame(0.0);

        window.pointer_down(100.0, 63.0);
        window.pointer_up(100.0, 63.0);
        window.frame(0.1);
        assert_eq!(window.state.popup, Some(Popup::QuickOpen));

        window.key(press(Key::Text("s".into())));
        window.frame(0.2);
        assert_eq!(window.state.explorer.query(), "s");

        window.key(press(Key::Escape));
        window.frame(0.3);
        assert_eq!(window.state.popup, None);
    }
}
