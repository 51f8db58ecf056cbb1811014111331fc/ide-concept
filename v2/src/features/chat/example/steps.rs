use rune::{El, Tx, col, el, icon, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use crate::app::App;
use crate::shared::widgets::{CHIP_RADIUS, SMALL_ICON};

const GAP: f32 = 6.0;
const STEP_GAP: f32 = 8.0;
const GUIDE_LEFT: f32 = 6.5;
const GUIDE_GAP: f32 = 14.0;
const VERB: f32 = 40.0;
const FILES_READ: [&str; 4] =
    ["src/todos.ts", "src/storage.ts", "src/ui/item.ts", "src/ui/list.ts"];

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub enum StepGroup {
    Explore,
    Edit,
    Tasks,
    Run,
}

pub fn files_read(app: &App, kit: &Kit) -> El {
    let files = FILES_READ.map(|path| step("Read", file_link(path, kit), kit));

    group(app, StepGroup::Explore, [summary("Read the code · 4 files", kit)], files, kit)
}

pub fn group(
    app: &App,
    id: StepGroup,
    title: impl IntoIterator<Item = El>,
    steps: impl IntoIterator<Item = El>,
    kit: &Kit,
) -> El {
    let is_open = app.chat.example.open_groups.contains(&id);
    let arrow = if is_open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT };
    let header = row()
        .gap(GAP)
        .center_y()
        .child(icon(arrow, SMALL_ICON).color(kit.c.icon_muted).a11y_hidden())
        .children(title)
        .role("button")
        .expanded(is_open)
        .on_press(move |app: &mut App, _: &mut Tx| {
            if !app.chat.example.open_groups.remove(&id) {
                app.chat.example.open_groups.insert(id);
            }
        });
    let steps = is_open.then(|| {
        let guide = el().w(1.0).self_stretch().fill(kit.c.border_base).a11y_hidden();
        let list = col().grow(1.0).min_w(0.0).gap(STEP_GAP).children(steps);

        row().w_full().pl(GUIDE_LEFT).gap(GUIDE_GAP).child(guide).child(list)
    });

    col().w_full().gap(STEP_GAP).child(header).children(steps)
}

pub fn summary(words: impl Into<String>, kit: &Kit) -> El {
    text(words.into()).font(kit.ty.ui).color(kit.c.text_muted).nowrap()
}

pub fn step(verb: &str, content: El, kit: &Kit) -> El {
    let verb = text(verb).font(kit.ty.ui).color(kit.c.text_muted).w(VERB);

    row().w_full().gap(STEP_GAP).child(verb).child(col().grow(1.0).min_w(0.0).child(content))
}

pub fn file_link(path: &'static str, kit: &Kit) -> El {
    let link = el()
        .px(CHIP_RADIUS)
        .radius(CHIP_RADIUS)
        .fill(kit.c.layer_02)
        .hover_fill(kit.c.layer_03)
        .role("button")
        .label(format!("Open {path}"))
        .child(text(path).font(kit.ty.mono).color(kit.c.text_base).nowrap())
        .on_press(move |app: &mut App, _: &mut Tx| app.open_file(path));

    row().child(link)
}
