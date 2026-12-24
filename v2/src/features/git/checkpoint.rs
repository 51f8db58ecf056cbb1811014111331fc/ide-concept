use rune::{Color, El, Icon, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use rune_theme_opencode::icons;

use super::commit_panel::message_field;
use super::{Git, Phase, changed_files};
use crate::app::App;
use crate::features::activity::line_counts;
use crate::features::editor::CHANGES;
use crate::shared::colors::{accent, added};
use crate::shared::widgets::{SMALL_ICON, card, label, muted};

const PADDING: f32 = 10.0;
const GAP: f32 = 8.0;
const LINE_HEIGHT: f32 = 36.0;

pub fn checkpoint_card(app: &App, kit: &Kit) -> El {
    if !app.has_git {
        return not_tracked(kit);
    }

    match app.git.phase {
        Phase::Dirty => commit_card(app, kit),
        phase => committed_line(app, phase, kit),
    }
}

fn review_button(kit: &Kit) -> El {
    small_button("Review changes", ButtonVariant::Ghost, false, kit, |app| app.open_file(CHANGES))
}

fn small_button(
    title: &str,
    variant: ButtonVariant,
    is_disabled: bool,
    kit: &Kit,
    action: fn(&mut App),
) -> El {
    Button::new(title)
        .variant(variant)
        .control_size(ControlSize::Small)
        .disabled(is_disabled)
        .on_press(move |app: &mut App, _: &mut Tx| action(app))
        .build(kit)
}

fn not_tracked(kit: &Kit) -> El {
    let count = changed_files().count();
    let words = col()
        .grow(1.0)
        .min_w(0.0)
        .child(label(format!("{count} files changed"), kit))
        .child(muted("Not tracked by git, so this can't be undone here", kit).truncate());

    card(kit)
        .padding(PADDING)
        .child(row().w_full().gap(GAP).center_y().children([words, review_button(kit)]))
}

fn commit_card(app: &App, kit: &Kit) -> El {
    let files: Vec<_> = app.git.included().collect();
    let add = files.iter().map(|file| file.add).sum();
    let del = files.iter().map(|file| file.del).sum();
    let is_disabled = !app.git.can_commit();
    let title = row()
        .w_full()
        .gap(GAP)
        .center_y()
        .child(icon(&icons::BRANCH, SMALL_ICON).color(accent(kit)))
        .child(text("Ready to commit").font(kit.ty.ui_medium).color(kit.c.text_base).nowrap())
        .child(muted(format!("{} files", files.len()), kit))
        .child(line_counts(add, del, kit))
        .child(el().grow(1.0))
        .child(review_button(kit));
    let commit = small_button("Commit", ButtonVariant::Neutral, is_disabled, kit, |app| {
        app.git.commit(app.now);
    });
    let push = small_button("Commit & Push", ButtonVariant::Contrast, is_disabled, kit, |app| {
        app.git.commit_and_push(app.now);
    });
    let form = row()
        .w_full()
        .gap(GAP)
        .center_y()
        .child(message_field(app, kit).build(kit).grow(1.0).min_w(0.0))
        .children([commit, push]);

    card(kit).padding(PADDING).gap(GAP).children([title, form])
}

fn committed_line(app: &App, phase: Phase, kit: &Kit) -> El {
    let undo: (&str, fn(&mut App)) = ("Undo", |app| app.git.undo());
    let push: (&str, fn(&mut App)) = ("Push", |app| app.git.push(app.now));
    let (image, color, before, after, action): (&'static Icon, Color, _, _, _) = match phase {
        Phase::Committed => (&icons::ARROW_UP, kit.c.icon_muted, "Committed", "", Some(push)),
        Phase::Pushing { .. } => (&icons::ARROW_UP, accent(kit), "Pushing", "to origin", None),
        _ => (&icons::CHECK, added(kit), "Pushed", "to origin", Some(undo)),
    };
    let action =
        action.map(|(title, run)| small_button(title, ButtonVariant::Ghost, false, kit, run));

    card(kit).child(
        row()
            .w_full()
            .h(LINE_HEIGHT)
            .px(PADDING)
            .gap(GAP)
            .center_y()
            .child(icon(image, SMALL_ICON).color(color).a11y_hidden())
            .child(muted(before, kit))
            .child(sha(&app.git, kit))
            .child(muted(after, kit))
            .child(el().grow(1.0))
            .children(action)
            .role("status"),
    )
}

fn sha(git: &Git, kit: &Kit) -> El {
    text(git.sha.clone()).font(kit.ty.mono).color(kit.c.text_base).nowrap()
}
