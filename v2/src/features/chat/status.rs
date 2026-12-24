use rune::{El, row, text};
use rune_kit::Kit;

use super::messages::agent_row;
use super::sessions::{Session, Status};
use crate::app::{App, Connection, ModelStatus};
use crate::shared::eyes::Mood;
use crate::shared::widgets::muted;

const TIME_GAP: f32 = 6.0;

pub fn mood(app: &App, session: &Session) -> Mood {
    match (session.status, app.connection, app.model_status) {
        (Status::Stopped, ..) => Mood::Stopped,
        (Status::Done, ..) if session.work.started.is_some() => {
            Mood::WorkingThenHappy(session.work)
        }
        (Status::Done, ..) => Mood::Happy,
        (_, Connection::Starting, _) => Mood::Starting,
        (_, Connection::Reconnecting, _) => Mood::Searching,
        (_, _, ModelStatus::Gone) => Mood::Worried,
        (_, _, ModelStatus::Limited) => Mood::Asleep,
        (Status::Waiting, ..) => Mood::Asking,
        (Status::Running, ..) => Mood::Working(session.work),
        (Status::Idle, ..) => Mood::Intro(0.0),
    }
}

pub fn status_row(app: &App, session: &Session, kit: &Kit) -> El {
    let mood = mood(app, session);

    agent_row(mood, app.now, [status_words(mood, app, session, kit)])
}

pub fn status_words(mood: Mood, app: &App, session: &Session, kit: &Kit) -> El {
    let words = match mood {
        Mood::Asking => "Waiting for your OK",
        Mood::Searching => "Waiting for OpenCode to come back",
        Mood::Stopped => "Stopped",
        _ => return working_time(session, app.now, kit),
    };

    muted(words, kit).font(kit.ty.body).role("status")
}

fn working_time(session: &Session, now: f64, kit: &Kit) -> El {
    let seconds = session.work.seconds(now).floor();

    row()
        .gap(TIME_GAP)
        .role("status")
        .child(text("Working…").font(kit.ty.body).color(kit.c.text_muted).nowrap())
        .child(text(format!("{seconds}s")).font(kit.ty.body).color(kit.c.text_faint).nowrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moods(app: &App) -> Vec<Mood> {
        app.chat.sessions.all.iter().map(|session| mood(app, session)).collect()
    }

    #[test]
    fn follows_the_chat_the_model_and_the_connection() {
        let mut app = App::default();
        assert!(matches!(moods(&app)[..], [Mood::Asking, Mood::Working(_), Mood::Happy]));

        app.model_status = ModelStatus::Limited;
        assert!(moods(&app) == [Mood::Asleep, Mood::Asleep, Mood::Happy]);

        app.connection = Connection::Reconnecting;
        app.chat.sessions.all[0].stop(1.0);
        assert!(moods(&app) == [Mood::Stopped, Mood::Searching, Mood::Happy]);
    }
}
