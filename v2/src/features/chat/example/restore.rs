use rune::{El, Tx, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Dialog, Kit};
use rune_theme_opencode::icons;

use crate::app::App;
use crate::project::{ChangedFile, changed_files};
use crate::shared::colors::accent;
use crate::shared::icons::file_icon;
use crate::shared::widgets::{SMALL_ICON, card, label, line, muted};

const WIDTH: f32 = 440.0;
const GAP: f32 = 8.0;
const NOTICE_SIDES: f32 = 12.0;
const FILE_ROW: f32 = 36.0;
const FILE_SIDES: f32 = 12.0;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Restore {
    #[default]
    Idle,
    Asking,
    Restored,
}

pub fn restored_notice(kit: &Kit) -> El {
    let note = text("Files are back to before this message. The later messages are hidden.")
        .font(kit.ty.ui)
        .color(kit.c.text_base)
        .wrap()
        .grow(1.0)
        .min_w(0.0);
    let undo = Button::new("Undo restore")
        .icon(&icons::OUTLINE_UNDO)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.chat.example.restore = Restore::Idle)
        .build(kit);

    row()
        .w_full()
        .px(NOTICE_SIDES)
        .py(GAP)
        .gap(GAP)
        .center_y()
        .radius(kit.radius.lg)
        .fill(kit.c.info.bg)
        .role("status")
        .child(icon(&icons::RESET, SMALL_ICON).color(accent(kit)).a11y_hidden())
        .children([note, undo])
}

pub fn restore_dialog(app: &App, kit: &Kit, layer: &mut Vec<El>) {
    let button = |title: &str, variant, next| {
        Button::new(title)
            .variant(variant)
            .on_press(move |app: &mut App, _: &mut Tx| app.chat.example.restore = next)
            .build(kit)
    };
    let buttons = row().w_full().justify_end().gap(GAP).children([
        button("Cancel", ButtonVariant::Ghost, Restore::Idle),
        button("Restore files", ButtonVariant::Contrast, Restore::Restored),
    ]);

    Dialog::new("restore", "Restore files to before this message?")
        .description("Later messages are hidden. Your own changes are kept.")
        .open(app.chat.example.restore == Restore::Asking)
        .width(WIDTH)
        .fit()
        .body_padded(true)
        .child(files(kit))
        .footer(buttons)
        .on_close(|app: &mut App| {
            if app.chat.example.restore == Restore::Asking {
                app.chat.example.restore = Restore::Idle;
            }
        })
        .build(kit, layer);
}

fn files(kit: &Kit) -> El {
    let rows = changed_files().enumerate().flat_map(|(index, file)| {
        let divider = (index > 0).then(|| line(kit));

        divider.into_iter().chain([file_row(file, kit)])
    });

    card(kit).children(rows)
}

fn file_row(file: ChangedFile, kit: &Kit) -> El {
    let outcome = if file.is_new { "Removed" } else { "Restored" };

    row()
        .w_full()
        .h(FILE_ROW)
        .px(FILE_SIDES)
        .gap(GAP)
        .center_y()
        .children([file_icon(file.path, kit), label(file.path, kit)])
        .child(el().grow(1.0))
        .child(muted(outcome, kit))
}
