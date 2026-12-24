use rune::{El, Link, Tx, col, rich, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use rune_theme_opencode::icons;

use super::edits::edits;
use super::limit::limit_card;
use super::permission::permission_step;
use super::queued::queued_messages;
use super::restore::{Restore, restored_notice};
use super::steps::files_read;
use super::tasks::tasks;
use crate::app::{App, ModelStatus};
use crate::features::chat::messages::{agent_row, agent_text, bubble, marked_up};
use crate::features::chat::sessions::{Session, Status};
use crate::features::chat::status::status_row;
use crate::features::git::checkpoint_card;
use crate::shared::eyes::Mood;

const GAP: f32 = 16.0;
const RESTORE_GAP: f32 = 4.0;
const REQUEST: &str = "Let me mark a todo as done by clicking it. Add a test.";
const INTRO: &str = "Todos are saved in `storage.ts:9`, so I'll add `toggle()` next to `add()` and save the same way.";
const INTRO_LINK: &str = "src/storage.ts";
const END: &str = "You can click a todo to mark it as done. Click again to undo.";

pub fn example(app: &App, session: &Session, kit: &Kit) -> El {
    if app.chat.example.restore == Restore::Restored {
        return col().gap(GAP).children([restored_notice(kit), bubble(REQUEST, kit)]);
    }

    let reply = [
        intro(kit),
        files_read(app, kit),
        edits(app, kit),
        tasks(app, session.status == Status::Done, kit),
        permission_step(app, kit),
        agent_text(END, kit),
    ];

    col()
        .gap(GAP)
        .child(request(kit))
        .child(agent_row(Mood::Resting, app.now, reply))
        .child(agent_status(app, session, kit))
        .children(queued_messages(app, kit))
}

fn request(kit: &Kit) -> El {
    let restore = Button::new("Restore files")
        .icon(&icons::RESET)
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .on_press(|app: &mut App, _: &mut Tx| app.chat.example.restore = Restore::Asking)
        .build(kit);

    col()
        .w_full()
        .gap(RESTORE_GAP)
        .child(bubble(REQUEST, kit))
        .child(row().w_full().justify_end().group_opacity(0.0, 1.0).child(restore))
        .hover_group()
}

fn intro(kit: &Kit) -> El {
    let (words, spans) = marked_up(INTRO, kit);
    let link = spans[0].start as usize..spans[0].end as usize;

    rich(words, spans)
        .font(kit.ty.body)
        .color(kit.c.text_base)
        .wrap()
        .link(Link::new(link, INTRO_LINK))
        .on_link(|app: &mut App, path, _| app.open_file(path))
}

fn agent_status(app: &App, session: &Session, kit: &Kit) -> El {
    if app.model_status == ModelStatus::Limited {
        return limit_card(app, kit);
    }

    match session.status {
        Status::Done => checkpoint_card(app, kit),
        Status::Stopped => {
            col().gap(GAP).children([status_row(app, session, kit), checkpoint_card(app, kit)])
        }
        _ => status_row(app, session, kit),
    }
}
