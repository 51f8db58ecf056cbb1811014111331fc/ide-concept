use rune::Icon;
use rune_theme_opencode::icons;

use crate::shared::icons::SKILL;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Kind {
    #[default]
    Agent,
    Skill,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Skill => "skill",
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Self::Agent => &icons::CUBE,
            Self::Skill => &SKILL,
        }
    }
}

#[derive(Clone, Default)]
pub struct Profile {
    pub skills: Vec<String>,
    pub model: usize,
    pub thinking: usize,
    pub can_edit: usize,
    pub can_run: usize,
}

#[derive(Clone, Default)]
pub struct Item {
    pub id: usize,
    pub kind: Kind,
    pub name: String,
    pub when: String,
    pub instructions: String,
    pub is_on: bool,
    pub is_personal: bool,
    pub projects: Vec<String>,
    pub profile: Profile,
}

impl Item {
    pub fn place(&self) -> String {
        match (self.is_personal, self.projects.is_empty()) {
            (true, _) => "Personal".into(),
            (false, true) => "No project".into(),
            (false, false) => self.projects.join(", "),
        }
    }

    pub fn toggle_project(&mut self, name: &str) {
        if let Some(index) = self.projects.iter().position(|project| project == name) {
            self.projects.remove(index);
        } else {
            self.projects.push(name.into());
        }
    }
}
