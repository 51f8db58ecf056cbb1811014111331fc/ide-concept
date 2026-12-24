use rune::{El, Icon, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{Kit, Placement, Popover, TextInput};
use rune_theme_opencode::icons;

use super::RELATED;
use crate::app::{App, Popup};
use crate::features::activity::{activity_badge, files_read};
use crate::features::editor::data::FILES;
use crate::features::editor::{folder_of, item_icon, name_of, title_of};
use crate::shared::icons::CLOCK;
use crate::shared::widgets::{label, line, muted, pressable_row, small_icon};

const WIDTH: f32 = 480.0;
const MAX_HEIGHT: f32 = 460.0;
const MAX_RECENT: usize = 5;
const PADDING: f32 = 6.0;
const GROUP_HEIGHT: f32 = 24.0;
const FIELD_HEIGHT: f32 = 26.0;

struct Group {
    title: String,
    icon: &'static Icon,
    files: Vec<String>,
}

pub fn quick_open(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let is_open = app.popup == Some(Popup::QuickOpen);
    let trigger = pressable_row("Find a file", is_open, kit)
        .expanded(is_open)
        .h(FIELD_HEIGHT)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_base)
        .child(small_icon(&icons::MAGNIFYING_GLASS, kit))
        .child(label("Find a file", kit).color(kit.c.text_muted).truncate())
        .on_press(|app: &mut App, _: &mut Tx| {
            app.explorer.query.replace_text("");
            app.toggle_popup(Popup::QuickOpen);
        });

    Popover::new("quick open")
        .label("Quick open")
        .trigger(trigger)
        .open(is_open)
        .on_close(|app: &mut App| app.close_popup(Popup::QuickOpen))
        .placement(Placement::BottomStart)
        .width(WIDTH)
        .padding(0.0)
        .child(if is_open { content(app, kit) } else { el() })
        .build(kit, layer)
}

fn content(app: &App, kit: &Kit) -> El {
    let query = app.explorer.query.text.trim().to_owned();
    let groups = groups(&query, app.editor.active.as_deref(), &app.editor.history);
    let first = groups.first().and_then(|group| group.files.first()).cloned();
    let field = TextInput::new(&app.explorer.query)
        .label("Search files")
        .placeholder("Go to file, or pick from what the agent touched")
        .plain()
        .leading_icon(&icons::MAGNIFYING_GLASS)
        .large()
        .autofocus()
        .width(None)
        .on_edit(|app: &mut App| &mut app.explorer.query)
        .on_submit(move |app: &mut App, _: &mut Tx| {
            if let Some(file) = &first {
                app.open_file(file);
            }
        })
        .build(kit);
    let nothing = groups.is_empty().then(|| {
        text(format!("No files match \"{query}\"."))
            .font(kit.ty.ui)
            .color(kit.c.text_muted)
            .padding(PADDING * 2.0)
    });
    let lists = groups.into_iter().map(|group| group_view(app, group, kit));
    let results = col()
        .w_full()
        .max_h(MAX_HEIGHT)
        .padding(PADDING)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(lists)
        .children(nothing);

    col().w_full().child(field).child(line(kit)).child(results)
}

fn group_view(app: &App, group: Group, kit: &Kit) -> El {
    let title = row()
        .h(GROUP_HEIGHT)
        .px(PADDING + 2.0)
        .gap(PADDING)
        .center_y()
        .children([small_icon(group.icon, kit), muted(group.title, kit)]);
    let files = group.files.into_iter().map(|path| {
        let is_active = app.editor.active.as_deref() == Some(&path);

        pressable_row(path.clone(), is_active, kit)
            .child(item_icon(&path, kit))
            .child(label(title_of(&path), kit))
            .child(muted(folder_of(&path), kit))
            .child(el().grow(1.0))
            .children(activity_badge(&path, kit))
            .on_press(move |app: &mut App, _: &mut Tx| app.open_file(&path))
    });

    col().w_full().child(title).children(files)
}

fn groups(query: &str, active: Option<&str>, history: &[String]) -> Vec<Group> {
    let group = |title: String, icon, files: Vec<String>| Group { title, icon, files };
    let owned = |files: &[&str]| files.iter().map(|file| file.to_string()).collect();
    let mut groups = vec![];

    if query.is_empty() {
        groups.push(group("Recent".into(), &CLOCK, recent(active, history)));

        if let Some(related) = RELATED.iter().find(|related| Some(related.file) == active) {
            let name = name_of(related.file);
            let imported = format!("Imported by {name}");
            groups.push(group(imported, &icons::DOWNLOAD, owned(related.imports)));
            groups.push(group("Uses it".into(), &icons::FORK, owned(related.used_by)));
            groups.push(group("Tests".into(), &icons::FLASK, owned(related.tests)));
        }

        let read = files_read().map(str::to_owned).collect();
        groups.push(group("Agent read".into(), &icons::EYE, read));
    } else {
        groups.push(group("Files".into(), &icons::MAGNIFYING_GLASS, matching(query)));
    }

    groups.retain(|group| !group.files.is_empty());
    groups
}

fn matching(query: &str) -> Vec<String> {
    let query = query.to_lowercase();

    FILES
        .iter()
        .filter(|(path, _)| path.to_lowercase().contains(&query))
        .map(|(path, _)| path.to_string())
        .collect()
}

fn recent(active: Option<&str>, history: &[String]) -> Vec<String> {
    let mut files: Vec<String> = vec![];

    for file in history.iter().rev() {
        if Some(file.as_str()) != active && !files.contains(file) {
            files.push(file.clone());
        }
    }

    files.truncate(MAX_RECENT);
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_related_files_until_something_is_typed() {
        let titles = |query| -> Vec<String> {
            groups(query, Some("src/todos.ts"), &["src/todos.ts".into()])
                .into_iter()
                .map(|group| group.title)
                .collect()
        };

        assert_eq!(titles(""), ["Imported by todos.ts", "Uses it", "Tests", "Agent read"]);
        assert_eq!(titles("TODOS"), ["Files"]);
        assert!(titles("nothing").is_empty());
    }

    #[test]
    fn recent_files_are_newest_first_without_repeats() {
        let history = ["a", "b", "a", "c"].map(String::from);

        assert_eq!(recent(Some("c"), &history), ["a", "b"]);
    }
}
