use super::projects::Filter;
use super::{Agents, Item, Kind};

impl Agents {
    pub(super) fn is_draft(&self) -> bool {
        self.draft.as_ref().is_some_and(|draft| draft.id == self.selected)
    }

    pub(super) fn is_name_taken(&self) -> bool {
        self.current().is_some_and(|item| {
            !item.name.is_empty()
                && self.items.iter().any(|other| {
                    other.kind == item.kind && other.id != item.id && other.name == item.name
                })
        })
    }

    pub(super) fn can_create(&self) -> bool {
        self.is_draft() && !self.is_name_taken() && !self.form.name.text.is_empty()
    }

    pub(super) fn start_draft(&mut self, kind: Kind) {
        if let Some(draft) = self.draft.as_ref().filter(|draft| draft.kind == kind) {
            return self.select(draft.id);
        }

        let project = match &self.filter {
            Filter::Project(name) => name.clone(),
            _ => self.projects[0].name.clone(),
        };
        let id = self.next_id;
        self.next_id += 1;
        self.draft =
            Some(Item { id, kind, is_on: true, projects: vec![project], ..Item::default() });
        self.select(id);
    }

    pub(super) fn create(&mut self) {
        if self.can_create() {
            self.items.extend(self.draft.take());
        }
    }

    pub(super) fn remove_current(&mut self) {
        let Some(kind) = self.current().map(|item| item.kind) else { return };

        if self.is_draft() {
            self.draft = None;
        } else {
            self.items.retain(|item| item.id != self.selected);
        }

        self.select_first(kind);
    }

    pub(super) fn rename(&mut self) {
        let typed = &self.form.name.text;
        let name = typed.split_whitespace().collect::<Vec<_>>().join("-").to_lowercase();
        let name = if typed.ends_with(' ') { name + "-" } else { name };

        if name != *typed {
            self.form.name.replace_text(&name);
        }

        self.change(|item| item.name = name);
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
}
