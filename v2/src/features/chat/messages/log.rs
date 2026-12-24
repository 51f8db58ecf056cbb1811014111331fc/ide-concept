use rune::{El, col};
use rune_kit::Kit;

use super::{agent_row, agent_text, bubble};
use crate::app::App;
use crate::features::chat::sessions::{Author, Message, Session, Status};
use crate::features::chat::status::status_row;
use crate::shared::eyes::Mood;

const GAP: f32 = 16.0;

pub fn message_log(
    app: &App,
    session: &Session,
    log: &[Message],
    is_running: bool,
    kit: &Kit,
) -> El {
    let is_thinking = is_running && session.is_thinking();
    let is_stopped = session.status == Status::Stopped;
    let is_unanswered = is_stopped && log.last().is_some_and(|(author, _)| *author == Author::You);
    let last = log.len() - 1;
    let messages = log.iter().enumerate().map(|(index, (author, words))| match author {
        Author::You => bubble(words, kit),
        Author::Agent => {
            let is_latest = index == last && !is_thinking;
            let mood = if is_latest { reply_mood(session) } else { Mood::Resting };

            agent_row(mood, app.now, [agent_text(words, kit)])
        }
    });
    let status = (is_thinking || is_unanswered).then(|| status_row(app, session, kit));

    col().gap(GAP).children(messages).children(status)
}

fn reply_mood(session: &Session) -> Mood {
    if session.work.started.is_none() {
        Mood::Resting
    } else if session.status == Status::Stopped {
        Mood::Stopped
    } else {
        Mood::Working(session.work)
    }
}
