use rune::El;
use rune_kit::{Kit, Switch};

use super::Theme;
use crate::app::App;
use crate::shared::controls::{Dropdown, Segments};
use crate::shared::run_options::{AGENTS, MODELS, REASONING};

const SMALL_SELECT: f32 = 110.0;
const LARGE_SELECT: f32 = 220.0;
const THEMES: [(&str, Theme); 3] =
    [("Light", Theme::Light), ("Dark", Theme::Dark), ("System", Theme::System)];
const FONT_SIZES: [(&str, f32); 4] =
    [("12 px", 12.0), ("13 px", 13.0), ("14 px", 14.0), ("15 px", 15.0)];

pub struct Section {
    pub title: &'static str,
    pub hint: Option<&'static str>,
    pub settings: Vec<Setting>,
}

pub struct Setting {
    pub title: &'static str,
    pub hint: Option<&'static str>,
    pub control: El,
}

impl Section {
    pub fn matching(mut self, query: &str) -> Option<Self> {
        self.settings.retain(|setting| {
            let words = format!("{} {}", setting.title, setting.hint.unwrap_or_default());

            words.to_lowercase().contains(query)
        });

        (!self.settings.is_empty()).then_some(self)
    }
}

pub fn sections(app: &App, kit: &Kit, menus: &mut Vec<El>) -> Vec<Section> {
    let (_, agent_hint) = AGENTS[app.settings.defaults.agent];
    let setting = |title, hint, control| Setting { title, hint, control };

    vec![
        Section {
            title: "Appearance",
            hint: Some("How the app looks on this computer"),
            settings: vec![
                setting("Theme", None, theme(app, kit)),
                setting("Code font size", None, font_size(app, kit, menus)),
                setting("Show line numbers", None, line_numbers(app, kit)),
            ],
        },
        Section {
            title: "Models",
            hint: None,
            settings: vec![
                setting(
                    "Default model",
                    Some("New sessions start with this"),
                    default_model(app, kit, menus),
                ),
                setting("Default reasoning", None, default_reasoning(app, kit)),
            ],
        },
        Section {
            title: "Agents and permissions",
            hint: None,
            settings: vec![setting("Default agent", Some(agent_hint), default_agent(app, kit))],
        },
    ]
}

fn theme(app: &App, kit: &Kit) -> El {
    let selected = THEMES.iter().position(|(_, theme)| *theme == app.settings.theme);

    Segments {
        name: "Theme",
        options: &THEMES.map(|(title, _)| title),
        selected: selected.unwrap_or_default(),
        width: None,
        pick: |app, index| app.settings.theme = THEMES[index].1,
    }
    .build(kit)
}

fn font_size(app: &App, kit: &Kit, menus: &mut Vec<El>) -> El {
    let selected = FONT_SIZES.iter().position(|(_, size)| *size == app.settings.font_size);

    Dropdown {
        name: "Code font size",
        options: &FONT_SIZES.map(|(title, _)| title),
        hints: &[],
        selected: selected.unwrap_or_default(),
        width: SMALL_SELECT,
        max_height: None,
        pick: |app, index| app.settings.font_size = FONT_SIZES[index].1,
    }
    .build(app, kit, menus)
}

fn line_numbers(app: &App, kit: &Kit) -> El {
    Switch::new(app.settings.shows_line_numbers)
        .label("Show line numbers")
        .hide_label()
        .on_toggle(|app: &mut App| {
            app.settings.shows_line_numbers = !app.settings.shows_line_numbers;
        })
        .build(kit)
}

fn default_model(app: &App, kit: &Kit, menus: &mut Vec<El>) -> El {
    Dropdown {
        name: "Default model",
        options: &MODELS,
        hints: &[],
        selected: app.settings.defaults.model,
        width: LARGE_SELECT,
        max_height: None,
        pick: |app, index| app.settings.defaults.model = index,
    }
    .build(app, kit, menus)
}

fn default_reasoning(app: &App, kit: &Kit) -> El {
    Segments {
        name: "Default reasoning",
        options: &REASONING,
        selected: app.settings.defaults.reasoning,
        width: None,
        pick: |app, index| app.settings.defaults.reasoning = index,
    }
    .build(kit)
}

fn default_agent(app: &App, kit: &Kit) -> El {
    Segments {
        name: "Default agent",
        options: &AGENTS.map(|(name, _)| name),
        selected: app.settings.defaults.agent,
        width: None,
        pick: |app, index| app.settings.defaults.agent = index,
    }
    .build(kit)
}
