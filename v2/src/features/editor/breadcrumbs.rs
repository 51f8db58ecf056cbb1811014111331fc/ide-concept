use rune::{El, Tx, icon, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Placement, Popover};
use rune_theme_opencode::icons;

use super::{folder_of, name_of};
use crate::app::{App, Popup};
use crate::features::activity::{Activity, activity_of, line_counts};
use crate::features::editor::data::PROJECT;
use crate::features::explorer::children_of;
use crate::shared::icons::file_icon;
use crate::shared::widgets::{SMALL_ICON, line, menu_row, small_icon};

const HEIGHT: f32 = 30.0;
const SIDES: f32 = 8.0;
const SEPARATOR: f32 = 10.0;
const MENU_WIDTH: f32 = 224.0;
const MENU_PADDING: f32 = 4.0;

pub fn breadcrumbs(app: &App, path: &str, kit: &Kit, layer: &mut Vec<El>) -> El {
    let names: Vec<&str> = path.split('/').collect();
    let last = names.len() - 1;
    let mut bar = row().w_full().h(HEIGHT).px(SIDES).center_y();
    bar = bar.child(crumb(app, 0, PROJECT, None, String::new(), kit, layer));

    for (index, name) in names.iter().enumerate() {
        let is_file = index == last;
        let folder = if is_file { folder_of(path).to_owned() } else { names[..=index].join("/") };
        let separator =
            icon(&icons::CHEVRON_RIGHT, SEPARATOR).color(kit.c.icon_faint).a11y_hidden();
        let file = is_file.then_some(path);
        bar = bar.child(separator).child(crumb(app, index + 1, name, file, folder, kit, layer));
    }

    rune::col().w_full().child(bar).child(line(kit))
}

fn crumb(
    app: &App,
    index: usize,
    name: &str,
    file: Option<&str>,
    folder: String,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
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
        let parent = folder_of(shown).to_owned();

        menu_row(small_icon(&icons::CHEVRON_LEFT, kit), shown, false, [], kit).on_press(
            move |app: &mut App, _: &mut Tx| app.editor.crumb_folder = Some(parent.clone()),
        )
    });
    let rows = children_of(shown).into_iter().map(|(path, is_folder)| {
        let name = name_of(&path).to_owned();

        if is_folder {
            let arrow = icon(&icons::CHEVRON_RIGHT, SMALL_ICON).color(kit.c.icon_muted);

            return menu_row(small_icon(&icons::FOLDER, kit), name, false, [arrow], kit).on_press(
                move |app: &mut App, _: &mut Tx| app.editor.crumb_folder = Some(path.clone()),
            );
        }

        let is_active = app.editor.active.as_deref() == Some(&path);
        let counts = match activity_of(&path) {
            Some(Activity::Changed { add, .. }) => Some(line_counts(add, 0, kit)),
            _ => None,
        };

        menu_row(file_icon(&path, kit), name, is_active, counts, kit)
            .on_press(move |app: &mut App, _: &mut Tx| app.open_file(&path))
    });

    rune::col().w_full().children(up).children(rows)
}
