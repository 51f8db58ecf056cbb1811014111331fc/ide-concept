use rune::{El, Link, Tx, col, rich, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use rune_theme_opencode::icons;

use super::Status;
use super::data::{EXAMPLE_END, EXAMPLE_REQUEST};
use super::log::{agent_row, agent_text, bubble, code_span, padded, queued_bubble};
use super::mood::status_row;
use super::restore::{Restore, restored_notice};
use super::steps::example_steps;
use crate::app::{App, ModelStatus};
use crate::features::git::checkpoint_card;
use crate::shared::eyes::{Mood, eyes};
use crate::shared::widgets::{card, muted};

const GAP: f32 = 16.0;
const SMALL_GAP: f32 = 6.0;
const CARD_PADDING: f32 = 14.0;
const LIMIT_EYES: f32 = 18.0;
const RESTORE_GAP: f32 = 4.0;
const STORAGE: &str = "src/storage.ts";
const INTRO: [(&str, bool); 7] = [
    ("Todos are saved in ", false),
    ("storage.ts:9", true),
    (", so I'll add ", false),
    ("toggle()", true),
    (" next to ", false),
    ("add()", true),
    (" and save the same way.", false),
];

pub fn example(app: &App, kit: &Kit) -> El {
    if app.chat.restore == Restore::Restored {
        return col().gap(GAP).children([restored_notice(kit), bubble(EXAMPLE_REQUEST, kit)]);
    }

    let restore = Button::new("Restore files")
        .icon(&icons::RESET)
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.chat.restore = Restore::Asking)
        .build(kit);
    let request = col()
        .w_full()
        .gap(RESTORE_GAP)
        .child(bubble(EXAMPLE_REQUEST, kit))
        .child(row().w_full().justify_end().group_opacity(0.0, 1.0).child(restore))
        .hover_group();
    let reply = std::iter::once(intro(kit))
        .chain(example_steps(app, kit))
        .chain([agent_text(EXAMPLE_END, kit)]);

    col()
        .gap(GAP)
        .child(request)
        .child(agent_row(Mood::Resting, app.now, reply))
        .children(agent_status(app, kit))
        .children(queued_messages(app, kit))
}

fn intro(kit: &Kit) -> El {
    let mut words = String::new();
    let mut spans = vec![];
    let mut link = 0..0;

    for (part, is_code) in INTRO {
        let start = words.len();

        if is_code {
            words.push_str(&padded(part));
            spans.push(code_span(start, words.len(), kit));
        }

        if !is_code {
            words.push_str(part);
        } else if link.is_empty() {
            link = start..words.len();
        }
    }

    rich(words, spans)
        .font(kit.ty.body)
        .color(kit.c.text_base)
        .wrap()
        .link(Link::new(link, STORAGE))
        .on_link(|app: &mut App, path, _| app.open_file(path))
}

fn agent_status(app: &App, kit: &Kit) -> Option<El> {
    let session = app.chat.current()?;

    Some(if app.model_status == ModelStatus::Limited {
        limit_card(app, kit)
    } else if session.status == Status::Done {
        checkpoint_card(app, kit)
    } else if session.status == Status::Stopped {
        col().gap(GAP).children([status_row(app, session, kit), checkpoint_card(app, kit)])
    } else {
        status_row(app, session, kit)
    })
}

fn limit_card(app: &App, kit: &Kit) -> El {
    let title = row()
        .gap(SMALL_GAP)
        .center_y()
        .child(eyes(Mood::Asleep, app.now, LIMIT_EYES))
        .child(text("Free limit reached").font(kit.ty.ui_medium).color(kit.c.text_base));
    let details = text("Your message is sent when it resets, in 12 minutes.")
        .font(kit.ty.ui)
        .color(kit.c.text_muted)
        .wrap();
    let switch = Button::new("Switch model")
        .icon(&icons::MODELS)
        .variant(ButtonVariant::Neutral)
        .on_press(|app: &mut App, _: &mut Tx| app.chat.shows_settings = true)
        .build(kit);

    card(kit).padding(CARD_PADDING).gap(SMALL_GAP).role("alert").children([
        title,
        details,
        row().pt(SMALL_GAP).child(switch),
    ])
}

fn queued_messages(app: &App, kit: &Kit) -> Vec<El> {
    if !app.chat.is_running() {
        return vec![];
    }

    let action = |title: &str, index: usize| {
        Button::new(title)
            .variant(ButtonVariant::GhostMuted)
            .control_size(ControlSize::Small)
            .on_press(move |app: &mut App, _: &mut Tx| {
                app.chat.queued.remove(index);
            })
            .build(kit)
    };
    let view = |(index, message): (usize, &String)| {
        let actions = row()
            .w_full()
            .justify_end()
            .center_y()
            .child(muted("Queued · runs after this step", kit))
            .children([action("Send now", index), action("Remove", index)]);

        col()
            .key(format!("queued {index}"))
            .w_full()
            .gap(RESTORE_GAP)
            .children([queued_bubble(message, kit), actions])
    };

    app.chat.queued.iter().enumerate().map(view).collect()
}
