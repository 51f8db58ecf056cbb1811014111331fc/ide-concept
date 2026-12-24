use super::session::{Author, Content, Session, Status};

const PLAN_TICKS: u32 = 130;
const PLAN_QUESTION: &str = "Plan due dates for todos. Don't change anything yet.";
const PLAN_START: &str = "I'd add an optional `due` to `Todo` and sort by it in `list.ts`. I'm checking what else uses the list.";
const PLAN_REPLY: &str = "Nothing else uses it, so only the type and the sort need to change.";
const STORAGE_QUESTION: &str = "Where are todos saved?";
const STORAGE_ANSWER: &str = "In the browser, under the key `todos`. `load()` reads them when the app starts and `save()` writes them back after every change. Both are in `storage.ts`.";

pub fn sessions() -> Vec<Session> {
    let mut plan =
        Session::new("s2", "Due dates", "3m", Status::Running, exchange(PLAN_QUESTION, PLAN_START));
    plan.think(PLAN_TICKS, PLAN_REPLY);

    vec![
        Session::new("s1", "Mark as done", "1m", Status::Waiting, Content::Example),
        plan,
        Session::new(
            "s3",
            "Storage",
            "1h",
            Status::Done,
            exchange(STORAGE_QUESTION, STORAGE_ANSWER),
        ),
    ]
}

fn exchange(question: &str, answer: &str) -> Content {
    Content::Log(vec![(Author::You, question.into()), (Author::Agent, answer.into())])
}
