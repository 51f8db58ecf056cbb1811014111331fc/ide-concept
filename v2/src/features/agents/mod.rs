mod data;
mod fields;
mod form;
mod list;
mod places;
mod view;

use rune::TextEdit;

pub use view::agents_dialog;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Kind {
    #[default]
    Agent,
    Skill,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Skill => "skill",
        }
    }
}

#[derive(Clone, Default)]
struct Profile {
    skills: Vec<String>,
    model: usize,
    thinking: usize,
    can_edit: usize,
    can_run: usize,
}

#[derive(Clone, Default)]
pub struct Item {
    id: usize,
    kind: Kind,
    pub name: String,
    pub when: String,
    instructions: String,
    pub is_on: bool,
    is_personal: bool,
    projects: Vec<String>,
    profile: Profile,
}

impl Item {
    fn place(&self) -> String {
        match (self.is_personal, self.projects.is_empty()) {
            (true, _) => "Personal".into(),
            (false, true) => "No project".into(),
            (false, false) => self.projects.join(", "),
        }
    }

    fn toggle_project(&mut self, name: &str) {
        if let Some(index) = self.projects.iter().position(|project| project == name) {
            self.projects.remove(index);
        } else {
            self.projects.push(name.into());
        }
    }
}

#[derive(Clone, Default, PartialEq)]
enum Filter {
    #[default]
    All,
    Personal,
    Project(String),
}

impl Filter {
    fn title(&self) -> &str {
        match self {
            Self::All => "All",
            Self::Personal => "Personal",
            Self::Project(name) => name,
        }
    }

    fn shows(&self, item: &Item) -> bool {
        match self {
            Self::All => true,
            Self::Personal => item.is_personal,
            Self::Project(name) => !item.is_personal && item.projects.contains(name),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Open {
    Filter,
    More,
    AddSkill,
    Model,
    CanEdit,
    CanRun,
}

#[derive(Clone, Copy, PartialEq)]
enum Adding {
    ToFilter,
    ToItem,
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
    projects: Vec<(String, String)>,
    draft: Option<Item>,
    selected: usize,
    next_id: usize,
    form: Form,
    filter: Filter,
    is_searching: bool,
    query: TextEdit,
    open: Option<Open>,
    adding: Option<Adding>,
    path: TextEdit,
}

impl Default for Agents {
    fn default() -> Self {
        let items = data::items();

        Self {
            is_open: false,
            selected: items[0].id,
            next_id: items.len(),
            form: Form::of(&items[0]),
            items,
            projects: data::projects(),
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

    fn is_draft(&self) -> bool {
        self.draft.as_ref().is_some_and(|draft| draft.id == self.selected)
    }

    fn is_name_taken(&self) -> bool {
        self.current().is_some_and(|item| {
            !item.name.is_empty()
                && self.items.iter().any(|other| {
                    other.kind == item.kind && other.id != item.id && other.name == item.name
                })
        })
    }

    fn can_create(&self) -> bool {
        self.is_draft() && !self.is_name_taken() && !self.form.name.text.is_empty()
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

    fn toggle(&mut self, open: Open) {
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

    fn start_draft(&mut self, kind: Kind) {
        if let Some(draft) = self.draft.as_ref().filter(|draft| draft.kind == kind) {
            return self.select(draft.id);
        }

        let project = match &self.filter {
            Filter::Project(name) => name.clone(),
            _ => self.projects[0].0.clone(),
        };
        let id = self.next_id;
        self.next_id += 1;
        self.draft =
            Some(Item { id, kind, is_on: true, projects: vec![project], ..Item::default() });
        self.select(id);
    }

    fn create(&mut self) {
        if self.can_create() {
            self.items.extend(self.draft.take());
        }
    }

    fn remove_current(&mut self) {
        let Some(kind) = self.current().map(|item| item.kind) else { return };

        if self.is_draft() {
            self.draft = None;
        } else {
            self.items.retain(|item| item.id != self.selected);
        }

        self.select_first(kind);
    }

    fn rename(&mut self) {
        let typed = &self.form.name.text;
        let name = typed.split_whitespace().collect::<Vec<_>>().join("-").to_lowercase();
        let name = if typed.ends_with(' ') { name + "-" } else { name };

        if name != *typed {
            self.form.name.replace_text(&name);
        }

        self.change(|item| item.name = name);
    }

    fn stop_adding(&mut self) {
        self.adding = None;
        self.path.replace_text("");
    }

    fn add_project(&mut self) {
        let path = self.path.text.trim().trim_end_matches('/').to_owned();
        let adding = self.adding;
        self.stop_adding();
        let Some(name) = path.rsplit('/').next().filter(|name| !name.is_empty()) else { return };

        if !self.projects.iter().any(|(known, _)| known == name) {
            self.projects.push((name.into(), path.clone()));
        }

        match adding {
            Some(Adding::ToFilter) => self.filter = Filter::Project(name.into()),
            Some(Adding::ToItem) => self.change(|item| {
                if !item.projects.iter().any(|project| project == name) {
                    item.projects.push(name.into());
                }
            }),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_name(agents: &mut Agents, name: &str) {
        agents.form.name.replace_text(name);
        agents.rename();
    }

    #[test]
    fn creates_an_agent_with_a_free_name() {
        let mut agents = Agents::default();
        agents.start_draft(Kind::Agent);
        assert!(!agents.can_create());

        type_name(&mut agents, "reviewer");
        assert!(agents.is_name_taken() && !agents.can_create());

        type_name(&mut agents, "Docs Writer");
        agents.create();
        assert!(!agents.is_draft());
        assert_eq!(agents.shown(Kind::Agent).last().unwrap().name, "docs-writer");
    }

    #[test]
    fn deleting_selects_the_first_item_left() {
        let mut agents = Agents::default();
        agents.remove_current();
        assert_eq!(agents.current().unwrap().name, "release-bot");

        agents.remove_current();
        agents.remove_current();
        assert!(agents.current().is_none());
    }

    #[test]
    fn adds_a_project_to_the_filter_or_the_item() {
        let mut agents = Agents { adding: Some(Adding::ToItem), ..Agents::default() };
        agents.path.replace_text("~/code/blog/");
        agents.add_project();
        assert_eq!(agents.current().unwrap().place(), "todo-app, weather-app, blog");

        agents.filter = Filter::Project("blog".into());
        assert_eq!(agents.shown(Kind::Agent).len(), 1);
    }
}
