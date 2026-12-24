use rune::{El, Span, col, el, rich, row, text};
use rune_kit::Kit;

use super::mood::status_row;
use super::session::Author;
use super::{Session, Status};
use crate::app::App;
use crate::shared::eyes::{Mood, eyes};

const EYES: f32 = 18.0;
const EYES_TOP: f32 = 4.0;
const EYES_GAP: f32 = 12.0;
const GAP: f32 = 16.0;
const PARAGRAPH_GAP: f32 = 12.0;
const BUBBLE_SHARE: f32 = 0.85;
const BUBBLE_SIDES: f32 = 12.0;
const BUBBLE_TOP: f32 = 8.0;

pub fn message_log(app: &App, log: &[(Author, String)], is_running: bool, kit: &Kit) -> El {
    let Some(session) = app.chat.current() else { return el() };
    let is_thinking = is_running && session.thinking_ticks.is_some();
    let last = log.len() - 1;
    let is_stopped = session.status == Status::Stopped;
    let is_unanswered = is_stopped && log[last].0 == Author::You;
    let messages = log.iter().enumerate().map(|(index, (author, words))| match author {
        Author::You => bubble(words, kit),
        Author::Agent => {
            let has_worked = index == last && !is_thinking && session.work.started.is_some();
            let mood = match has_worked {
                true if is_stopped => Mood::Stopped,
                true => Mood::Working(session.work),
                false => Mood::Resting,
            };

            agent_row(mood, app.now, [agent_text(words, kit)])
        }
    });
    let thinking = (is_thinking || is_unanswered).then(|| status_row(app, session, kit));

    col().gap(GAP).children(messages).children(thinking)
}

pub fn working_time(session: &Session, now: f64, kit: &Kit) -> El {
    let seconds = session.work.seconds(now).floor();

    row()
        .gap(EYES_GAP / 2.0)
        .role("status")
        .child(text("Working…").font(kit.ty.body).color(kit.c.text_muted).nowrap())
        .child(text(format!("{seconds}s")).font(kit.ty.body).color(kit.c.text_faint).nowrap())
}

pub fn agent_row(mood: Mood, now: f64, content: impl IntoIterator<Item = El>) -> El {
    let body = col().grow(1.0).min_w(0.0).gap(PARAGRAPH_GAP).children(content);

    row().w_full().gap(EYES_GAP).child(eyes(mood, now, EYES).mt(EYES_TOP)).child(body)
}

pub fn bubble(words: &str, kit: &Kit) -> El {
    let message = text(words.to_owned()).font(kit.ty.body).color(kit.c.text_base).wrap();
    let bubble = el()
        .max_w_frac(BUBBLE_SHARE)
        .px(BUBBLE_SIDES)
        .py(BUBBLE_TOP)
        .radius(kit.radius.xl)
        .fill(kit.c.layer_02)
        .child(message);

    row().w_full().justify_end().child(bubble)
}

pub fn queued_bubble(words: &str, kit: &Kit) -> El {
    let message = text(words.to_owned()).font(kit.ty.body).color(kit.c.text_muted).wrap();
    let bubble = el()
        .max_w_frac(BUBBLE_SHARE)
        .px(BUBBLE_SIDES)
        .py(BUBBLE_TOP)
        .radius(kit.radius.xl)
        .border(1.0, kit.c.border_strong)
        .border_dash(4.0, 3.0)
        .child(message);

    row().w_full().justify_end().child(bubble)
}

pub fn agent_text(words: &str, kit: &Kit) -> El {
    let mut plain = String::new();
    let mut spans = vec![];

    for (index, part) in words.split('`').enumerate() {
        let start = plain.len();
        if index % 2 == 1 {
            plain.push_str(&padded(part));
            spans.push(code_span(start, plain.len(), kit));
        } else {
            plain.push_str(part);
        }
    }

    rich(plain, spans).font(kit.ty.body).color(kit.c.text_base).wrap()
}

const CODE_PADDING: f32 = 0.0;
const THIN_SPACE: char = '\u{202f}';

pub fn padded(code: &str) -> String {
    format!("{THIN_SPACE}{code}{THIN_SPACE}")
}

pub fn code_span(start: usize, end: usize, kit: &Kit) -> Span {
    Span::new(start, end).mono().size(kit.ty.mono.size).bg(kit.c.layer_03, CODE_PADDING)
}
