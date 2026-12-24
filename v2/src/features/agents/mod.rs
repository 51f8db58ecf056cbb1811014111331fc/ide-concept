mod dialog;
mod drafts;
mod form;
mod item;
mod list;
mod projects;
mod samples;

use rune::TextEdit;

use projects::{Adding, Filter, Project};

pub use dialog::agents_dialog;
pub use item::{Item, Kind};

#[derive(Clone, Copy, PartialEq)]
enum OpenMenu {
    Filter,
    More,
    AddSkill,
    Model,
    CanEdit,
    CanRun,
}

struct Form {
    name: TextEdit,
    when: TextEdit,
    instructions: TextEdit,
}

impl Form {
    fn of(item: &Item) -> Self {
        Self {
            name: TextEdit::new(&item.name),
            when: TextEdit::new(&item.when),
            instructions: TextEdit::new(&item.instructions),
        }
    }
}

pub struct Agents {
    pub is_open: bool,
    items: Vec<Item>,
    projects: Vec<Project>,
    draft: Option<Item>,
    selected: usize,
    next_id: usize,
    form: Form,
    filter: Filter,
    is_searching: bool,
    query: TextEdit,
    open: Option<OpenMenu>,
    adding: Option<Adding>,
    path: TextEdit,
}

impl Default for Agents {
    fn default() -> Self {
        let items = samples::items();

        Self {
            is_open: false,
            selected: items[0].id,
            next_id: items.len(),
            form: Form::of(&items[0]),
            items,
            projects: samples::projects(),
            draft: None,
            filter: Filter::All,
            is_searching: false,
            query: TextEdit::new(""),
            open: None,
            adding: None,
            path: TextEdit::new(""),
        }
    }
}

impl Agents {
    pub fn skills(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|item| item.kind == Kind::Skill)
    }

    fn current(&self) -> Option<&Item> {
        self.draft.iter().chain(&self.items).find(|item| item.id == self.selected)
    }

    fn change(&mut self, change: impl FnOnce(&mut Item)) {
        let id = self.selected;

        if let Some(item) = self.draft.iter_mut().chain(&mut self.items).find(|item| item.id == id)
        {
            change(item);
        }
    }

    fn shown(&self, kind: Kind) -> Vec<&Item> {
        let query = self.query.text.trim().to_lowercase();

        self.items
            .iter()
            .filter(|item| item.kind == kind && self.filter.shows(item))
            .filter(|item| {
                let words = format!("{} {}", item.name, item.when).to_lowercase();

                !self.is_searching || words.contains(&query)
            })
            .collect()
    }

    fn toggle(&mut self, open: OpenMenu) {
        self.open = (self.open != Some(open)).then_some(open);
    }

    fn select(&mut self, id: usize) {
        self.selected = id;

        if !self.is_draft() {
            self.draft = None;
        }

        if let Some(form) = self.current().map(Form::of) {
            self.form = form;
        }
    }

    fn select_first(&mut self, kind: Kind) {
        let first = self.items.iter().find(|item| item.kind == kind).map(|item| item.id);

        self.select(first.unwrap_or(self.next_id));
    }

    fn stop_searching(&mut self) {
        self.is_searching = false;
        self.query.replace_text("");
    }
}
