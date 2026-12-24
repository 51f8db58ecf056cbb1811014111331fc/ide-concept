use rune::{El, Tx, col, icon, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Placement, Popover};
use rune_theme_opencode::icons;

use crate::app::{App, Popup};
use crate::project::{self, Activity, activity_of, children_of, folder_of, line_counts, name_of};
use crate::shared::icons::file_icon;
use crate::shared::rows::menu_row;
use crate::shared::widgets::{SMALL_ICON, line, small_icon};

const HEIGHT: f32 = 30.0;
const SIDES: f32 = 8.0;
const SEPARATOR: f32 = 10.0;
const MENU_WIDTH: f32 = 224.0;
const MENU_PADDING: f32 = 4.0;

struct Crumb<'a> {
    index: usize,
    name: &'a str,
    folder: String,
    file: Option<&'a str>,
}

pub fn breadcrumbs(app: &App, path: &str, kit: &Kit, layer: &mut Vec<El>) -> El {
    let bar = crumbs(path).into_iter().fold(
        row().w_full().h(HEIGHT).px(SIDES).center_y(),
        |bar, crumb| {
            let separator = (crumb.index > 0).then(|| {
                icon(&icons::CHEVRON_RIGHT, SEPARATOR).color(kit.c.icon_faint).a11y_hidden()
            });

            bar.children(separator).child(crumb_view(app, crumb, kit, layer))
        },
    );

    col().w_full().child(bar).child(line(kit))
}

fn crumbs(path: &str) -> Vec<Crumb<'_>> {
    let names: Vec<&str> = path.split('/').collect();
    let project = Crumb { index: 0, name: project::NAME, folder: String::new(), file: None };
    let parts = names.iter().enumerate().map(|(index, name)| {
        let is_file = index + 1 == names.len();
        let folder = if is_file { folder_of(path).to_owned() } else { names[..=index].join("/") };

        Crumb { index: index + 1, name, folder, file: is_file.then_some(path) }
    });

    std::iter::once(project).chain(parts).collect()
}

fn crumb_view(app: &App, crumb: Crumb, kit: &Kit, layer: &mut Vec<El>) -> El {
    let Crumb { index, name, folder, file } = crumb;
    let popup = Popup::Crumb(index);
    let is_open = app.popup == Some(popup);
    let mark = file.map_or_else(|| small_icon(&icons::FOLDER, kit), |path| file_icon(path, kit));
    let shown = app.editor.crumb_folder.as_deref().unwrap_or(&folder);
    let list = folder_list(app, &folder, shown, kit);
    let trigger = Button::new(name)
        .leading(mark)
        .variant(if file.is_some() { ButtonVariant::Ghost } else { ButtonVariant::GhostMuted })
        .control_size(ControlSize::Small)
        .expanded(is_open)
        .on_press(move |app: &mut App, _: &mut Tx| {
            app.editor.crumb_folder = None;
            app.toggle_popup(popup);
        })
        .build(kit);

    Popover::new(format!("crumb {index}"))
        .label("Files in this folder")
        .trigger(trigger)
        .open(is_open)
        .on_close(move |app: &mut App| app.close_popup(popup))
        .placement(Placement::BottomStart)
        .width(MENU_WIDTH)
        .padding(MENU_PADDING)
        .child(list)
        .build(kit, layer)
}

fn folder_list(app: &App, root: &str, shown: &str, kit: &Kit) -> El {
    let up = (shown != root).then(|| {
        let mark = small_icon(&icons::CHEVRON_LEFT, kit);

        menu_row(mark, shown, false, [], kit).on_press(show_folder(folder_of(shown)))
    });
    let rows = children_of(shown).into_iter().map(|(path, is_folder)| {
        if is_folder { folder_row(&path, kit) } else { file_row(app, path, kit) }
    });

    col().w_full().children(up).children(rows)
}

fn folder_row(path: &str, kit: &Kit) -> El {
    let mark = small_icon(&icons::FOLDER, kit);
    let arrow = icon(&icons::CHEVRON_RIGHT, SMALL_ICON).color(kit.c.icon_muted);

    menu_row(mark, name_of(path), false, [arrow], kit).on_press(show_folder(path))
}

fn show_folder(path: &str) -> impl Fn(&mut App, &mut Tx) + 'static {
    let path = path.to_owned();

    move |app, _| app.editor.crumb_folder = Some(path.clone())
}

fn file_row(app: &App, path: String, kit: &Kit) -> El {
    let is_active = app.editor.active.as_deref() == Some(&path);
    let counts = match activity_of(&path) {
        Some(Activity::Changed { add, .. }) => Some(line_counts(add, 0, kit)),
        _ => None,
    };

    menu_row(file_icon(&path, kit), name_of(&path), is_active, counts, kit)
        .on_press(move |app: &mut App, _: &mut Tx| app.open_file(&path))
}
