use rune::{Cx, El, Icon, Key, KeyEvent, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Dialog, Kit, Menu, MenuItem, Placement, TextInput,
};
use rune_theme_opencode::icons;

use super::preview::preview;
use super::results::{Found, Target, go_to, results};
use super::{OpenMenu, Scope};
use crate::app::{App, Layout};
use crate::features::activity::{Activity, activity_of, line_counts};
use crate::features::chat::Status;
use crate::shared::colors::{accent, modified};
use crate::shared::icons::file_icon;
use crate::shared::widgets::{SMALL_ICON, line, muted, small_divider, small_icon, tile};

const WIDTH: f32 = 880.0;
const HEIGHT: f32 = 500.0;
const WINDOW_GAP: f32 = 32.0;
const FIELD: f32 = 48.0;
const FOOTER: f32 = 40.0;
const SIDES: f32 = 12.0;
const GAP: f32 = 8.0;
const LIST_SHARE: f32 = 0.52;
const LIST_PADDING: f32 = 6.0;
const GROUP: f32 = 26.0;
const ROW: f32 = 34.0;
const LIST: &str = "search results";

pub fn search_palette(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) {
    if !app.search.is_open {
        return;
    }

    let (window_width, window_height) = cx.window_size();
    let found = results(app);
    let selected = app.search.selected.min(found.len().saturating_sub(1));
    let current = found.get(selected);
    let mut menus = vec![];
    let list = result_list(app, &found, selected, kit);
    let list = if current.is_some() { list.w_frac(LIST_SHARE) } else { list.w_full() };
    let side = current.map(|found| {
        let border = el().w(1.0).h_full().fill(kit.c.border_muted).a11y_hidden();

        row().grow(1.0).min_w(0.0).h_full().child(border).child(preview(found, kit))
    });
    let body = col()
        .w_full()
        .h_full()
        .child(field(app, kit, &mut menus))
        .child(line(kit))
        .child(row().w_full().grow(1.0).min_h(0.0).child(list).children(side))
        .child(line(kit))
        .child(footer(app, found.len(), current, kit, &mut menus));

    Dialog::new("search", "Search")
        .open(true)
        .header(false)
        .body_padded(false)
        .width(WIDTH.min(window_width - WINDOW_GAP))
        .height(HEIGHT.min(window_height - WINDOW_GAP))
        .child(body)
        .on_close(|app: &mut App| app.search.is_open = false)
        .build(kit, layer);
    layer.extend(menus);
}

fn field(app: &App, kit: &Kit, menus: &mut Vec<El>) -> El {
    let scope = app.search.scope;
    let hint = if scope == Scope::All {
        "Search files, code, sessions and commands".to_owned()
    } else {
        format!("Search {}", scope.title().to_lowercase())
    };
    let input = TextInput::new(&app.search.query)
        .label("Search")
        .placeholder(hint)
        .plain()
        .large()
        .leading_icon(&icons::MAGNIFYING_GLASS)
        .width(None)
        .autofocus()
        .on_edit(|app: &mut App| &mut app.search.query)
        .on_change(|app: &mut App, _: &mut Tx| app.search.selected = 0)
        .on_key(move_selection)
        .on_submit(|app: &mut App, _: &mut Tx| {
            if let Some(found) = results(app).get(app.search.selected) {
                go_to(app, &found.target);
            }
        })
        .build(kit)
        .grow(1.0)
        .min_w(0.0);
    let trigger = Button::new(scope.title())
        .trailing(small_icon(&icons::CHEVRON_DOWN, kit))
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.search.toggle(OpenMenu::Scope))
        .build(kit);
    let scopes = Scope::ALL.into_iter().fold(
        Menu::new("search scope")
            .label("Where to search")
            .trigger(trigger)
            .open(app.search.menu == Some(OpenMenu::Scope))
            .on_close(|app: &mut App| app.search.menu = None)
            .placement(Placement::BottomEnd),
        |menu, choice| {
            menu.item(MenuItem::new(choice.title()).checked(choice == scope).on_select(
                move |app: &mut App| {
                    app.search.scope = choice;
                    app.search.selected = 0;
                },
            ))
        },
    );

    row()
        .w_full()
        .h(FIELD)
        .px(SIDES)
        .gap(GAP)
        .center_y()
        .children([input, scopes.build(kit, menus)])
}

fn move_selection(app: &mut App, event: &KeyEvent, tx: &mut Tx) -> bool {
    let last = results(app).len().saturating_sub(1);

    match event.key {
        Key::Down => app.search.selected = (app.search.selected + 1).min(last),
        Key::Up => app.search.selected = app.search.selected.saturating_sub(1),
        _ => return false,
    }

    tx.scroll_into_view(format!("found {}", app.search.selected));
    true
}

impl super::Search {
    fn toggle(&mut self, menu: OpenMenu) {
        self.menu = (self.menu != Some(menu)).then_some(menu);
    }
}

fn result_list(app: &App, found: &[Found], selected: usize, kit: &Kit) -> El {
    let list = col().key(LIST).h_full().padding(LIST_PADDING).role("listbox").label("Results");

    if found.is_empty() {
        let query = app.search.query.text.trim();
        let note =
            text(format!("No results for \"{query}\"")).font(kit.ty.ui).color(kit.c.text_muted);

        return list.center().child(note);
    }

    let mut rows = vec![];
    let mut group = "";

    for (index, item) in found.iter().enumerate() {
        if item.group != group {
            group = item.group;
            rows.push(row().h(GROUP).px(GAP).center_y().child(muted(group, kit)));
        }

        rows.push(result_row(index, item, index == selected, kit));
    }

    list.scroll(ScrollSpec { stick_bottom: false }).children(rows)
}

fn result_row(index: usize, found: &Found, is_selected: bool, kit: &Kit) -> El {
    let font = if found.group == "In code" { kit.ty.mono } else { kit.ty.ui };
    let target = found.target.clone();
    let title = text(found.title.clone()).font(font).color(kit.c.text_base).truncate().min_w(0.0);
    let view = row()
        .key(format!("found {index}"))
        .w_full()
        .h(ROW)
        .px(GAP)
        .gap(GAP)
        .center_y()
        .radius(kit.radius.md)
        .role("option")
        .label(found.title.clone())
        .child(mark(&found.target, kit))
        .child(title)
        .child(muted(found.detail.clone(), kit))
        .child(el().grow(1.0))
        .children(extra(found, kit))
        .on_hover_change(move |app: &mut App, is_inside: bool, _: &mut Tx| {
            if is_inside {
                app.search.selected = index;
            }
        })
        .on_press(move |app: &mut App, _: &mut Tx| go_to(app, &target));

    if is_selected { view.fill(kit.c.layer_03) } else { view }
}

fn extra(found: &Found, kit: &Kit) -> Option<El> {
    match &found.target {
        Target::File(path) => match activity_of(path)? {
            Activity::Changed { add, del, .. } => Some(line_counts(add, del, kit)),
            Activity::Read => None,
        },
        Target::Line(..) => None,
        Target::Session(..) => Some(muted(found.age, kit)),
        Target::NewSession | Target::Review => Some(muted("Command", kit)),
    }
}

pub fn mark(target: &Target, kit: &Kit) -> El {
    let (image, color) = match target {
        Target::File(path) => return file_icon(path, kit),
        Target::Line(..) => (&icons::CODE_LINES, kit.c.icon_muted),
        Target::Session(_, Status::Running) => (&icons::COMMENT, accent(kit)),
        Target::Session(_, Status::Waiting) => (&icons::COMMENT, modified(kit)),
        Target::Session(..) => (&icons::COMMENT, kit.c.icon_muted),
        Target::NewSession => (&icons::PLUS, kit.c.icon_muted),
        Target::Review => (&icons::REVIEW, kit.c.icon_muted),
    };

    tile(icon(image, SMALL_ICON).color(color).a11y_hidden(), kit)
}

fn footer(app: &App, count: usize, current: Option<&Found>, kit: &Kit, menus: &mut Vec<El>) -> El {
    let bar = row()
        .w_full()
        .h(FOOTER)
        .pl(SIDES)
        .pr(LIST_PADDING)
        .gap(GAP)
        .center_y()
        .child(muted(format!("{count} results"), kit))
        .child(el().grow(1.0));
    let Some(found) = current else { return bar };
    let target = found.target.clone();
    let run = Button::new(target.verb())
        .trailing(small_icon(&icons::ENTER, kit))
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(move |app: &mut App, _: &mut Tx| go_to(app, &target))
        .build(kit);

    bar.children([run, small_divider(kit), actions(app, found, kit, menus)])
}

fn actions(app: &App, found: &Found, kit: &Kit, menus: &mut Vec<El>) -> El {
    let trigger = Button::new("Actions")
        .trailing(small_icon(&icons::OUTLINE_DOTS, kit))
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.search.toggle(OpenMenu::Actions))
        .build(kit);
    let target = found.target.clone();
    let mut menu = Menu::new("search actions")
        .trigger(trigger)
        .open(app.search.menu == Some(OpenMenu::Actions))
        .on_close(|app: &mut App| app.search.menu = None)
        .placement(Placement::TopEnd)
        .group_label(found.title.clone())
        .item(action(found.target.verb(), &icons::ENTER, move |app, _| go_to(app, &target)));

    if let Some(path) = found.target.path() {
        menu = menu
            .item(action("Open beside chat", &icons::SPLIT, move |app, _| {
                app.set_layout(Layout::Split);
                app.search.is_open = false;
                app.open_file(path);
            }))
            .item(action("Ask the agent about this", &icons::COMMENT, |app, _| {
                app.search.is_open = false;
            }))
            .item(action("Reveal in Files", &icons::FILETREE, move |app, _| {
                app.search.is_open = false;
                app.explorer.is_open = true;
                app.explorer.reveal(path);
                app.show_files();
            }))
            .item(action("Copy path", &icons::COPY, move |app, tx| {
                app.search.is_open = false;
                tx.copy(path);
            }));
    }

    menu.build(kit, menus)
}

fn action(
    title: &str,
    image: &'static Icon,
    run: impl Fn(&mut App, &mut Tx) + 'static,
) -> MenuItem {
    MenuItem::new(title).icon(image).on_select_tx(run)
}
