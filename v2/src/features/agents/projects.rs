use super::{Agents, Item};

#[derive(Clone, Copy, PartialEq)]
pub enum Adding {
    ToFilter,
    ToItem,
}

#[derive(Clone)]
pub struct Project {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Default, PartialEq)]
pub enum Filter {
    #[default]
    All,
    Personal,
    Project(String),
}

impl Filter {
    pub fn title(&self) -> &str {
        match self {
            Self::All => "All",
            Self::Personal => "Personal",
            Self::Project(name) => name,
        }
    }

    pub fn shows(&self, item: &Item) -> bool {
        match self {
            Self::All => true,
            Self::Personal => item.is_personal,
            Self::Project(name) => !item.is_personal && item.projects.contains(name),
        }
    }
}

impl Agents {
    pub(super) fn stop_adding(&mut self) {
        self.adding = None;
        self.path.replace_text("");
    }

    pub(super) fn add_project(&mut self) {
        let path = self.path.text.trim().trim_end_matches('/').to_owned();
        let adding = self.adding;
        self.stop_adding();
        let Some(name) = path.rsplit('/').next().filter(|name| !name.is_empty()) else { return };
        let name = name.to_owned();

        if !self.projects.iter().any(|known| known.name == name) {
            self.projects.push(Project { name: name.clone(), path });
        }

        match adding {
            Some(Adding::ToFilter) => self.filter = Filter::Project(name),
            Some(Adding::ToItem) => self.change(|item| {
                if !item.projects.contains(&name) {
                    item.projects.push(name);
                }
            }),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::agents::Kind;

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
