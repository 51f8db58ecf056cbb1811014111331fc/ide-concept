use rune::{Cx, Drag, El, Phase, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{Kit, SegmentedControl, Select, SelectAppearance, Switch, TextInput};
use rune_theme_opencode::icons;

use super::{Settings, Theme};
use crate::app::App;
use crate::features::chat::data::{AGENTS, MODELS, REASONING};
use crate::shared::glass;
use crate::shared::widgets::{icon_button, label, line, muted, pressable_row};

const SIZE: [f32; 2] = [780.0, 560.0];
const EDGE: f32 = 16.0;
const NAV: f32 = 200.0;
const PADDING: f32 = 8.0;
const HEADER: f32 = 44.0;
const CONTENT_SIDES: f32 = 28.0;
const ROW: f32 = 52.0;
const SECTION_GAP: f32 = 24.0;
const SMALL_SELECT: f32 = 110.0;
const LARGE_SELECT: f32 = 220.0;
const PAGE: &str = "settings page";
const THEMES: [(&str, Theme); 3] =
    [("Light", Theme::Light), ("Dark", Theme::Dark), ("System", Theme::System)];
const FONT_SIZES: [(&str, f32); 4] =
    [("12 px", 12.0), ("13 px", 13.0), ("14 px", 14.0), ("15 px", 15.0)];

struct Section {
    title: &'static str,
    hint: &'static str,
    settings: Vec<Setting>,
}

struct Setting {
    title: &'static str,
    hint: &'static str,
    control: El,
}

pub fn settings_window(app: &App, cx: &mut Cx<App>, kit: &Kit, layer: &mut Vec<El>) {
    if !app.settings.is_open {
        return;
    }

    let window: [f32; 2] = cx.window_size().into();
    let size = [0, 1].map(|axis| SIZE[axis].min(window[axis] - EDGE * 2.0));
    let at = [0, 1].map(|axis| {
        let space = window[axis] - size[axis];

        (space / 2.0 + app.settings.moved[axis]).clamp(0.0, space)
    });
    let mut menus = vec![];
    let sections = sections(&app.settings, kit, &mut menus);
    let titles: Vec<_> = sections.iter().map(|section| section.title).collect();
    let view = row()
        .key("settings window")
        .absolute(at[0], at[1])
        .size(size[0], size[1])
        .radius(kit.radius.xl)
        .role("dialog")
        .label("Settings")
        .child(navigation(app, &titles, kit))
        .child(page(app, sections, kit));

    layer.push(glass::floating(view, kit));
    layer.extend(menus);
}

fn drag_window(app: &mut App, drag: &mut Drag, _: &mut Tx) {
    if matches!(drag.phase, Phase::Move) {
        app.settings.moved[0] += drag.dx;
        app.settings.moved[1] += drag.dy;
    }
}

fn navigation(app: &App, titles: &[&'static str], kit: &Kit) -> El {
    let search = TextInput::new(&app.settings.query)
        .label("Search settings")
        .placeholder("Search settings")
        .leading_icon(&icons::MAGNIFYING_GLASS)
        .width(None)
        .on_edit(|app: &mut App| &mut app.settings.query)
        .build(kit);
    let rows = titles.iter().enumerate().map(|(index, title)| {
        let title = *title;
        let is_current = app.settings.section == index;
        let color = if is_current { kit.c.text_base } else { kit.c.text_muted };

        pressable_row(title, is_current, kit).child(label(title, kit).color(color)).on_press(
            move |app: &mut App, tx: &mut Tx| {
                app.settings.section = index;
                tx.scroll_into_view_in(PAGE, title);
            },
        )
    });
    let title = text("Settings").font(kit.ty.ui_medium).color(kit.c.text_base);
    let header =
        row().w_full().h(HEADER - PADDING).px(PADDING).center_y().on_drag(drag_window).child(title);

    col()
        .w(NAV)
        .h_full()
        .padding(PADDING)
        .child(header)
        .child(search.mb(PADDING))
        .child(col().w_full().gap(2.0).children(rows))
}

fn page(app: &App, sections: Vec<Section>, kit: &Kit) -> El {
    let query = app.settings.query.text.trim().to_lowercase();
    let sections: Vec<El> = sections
        .into_iter()
        .filter_map(|mut section| {
            section.settings.retain(|setting| {
                format!("{} {}", setting.title, setting.hint).to_lowercase().contains(&query)
            });

            (!section.settings.is_empty()).then(|| section_view(section, kit))
        })
        .collect();
    let nothing = sections.is_empty().then(|| {
        text(format!("No settings match \"{query}\".")).font(kit.ty.ui).color(kit.c.text_muted)
    });
    let close = icon_button(
        "close settings",
        &icons::XMARK_SMALL,
        "Close settings",
        false,
        kit,
        |app: &mut App, _: &mut Tx| app.settings.is_open = false,
    );
    let header = row()
        .w_full()
        .h(HEADER)
        .px(PADDING)
        .center_y()
        .justify_end()
        .on_drag(drag_window)
        .child(close);
    let content = col()
        .key(PAGE)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(CONTENT_SIDES)
        .pb(CONTENT_SIDES)
        .gap(SECTION_GAP)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(sections)
        .children(nothing);
    let panel = col()
        .w_full()
        .h_full()
        .radius(kit.radius.lg)
        .clip_soft(0.0)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_muted)
        .children([header, content]);

    el().grow(1.0).min_w(0.0).h_full().py(PADDING).pr(PADDING).child(panel)
}

fn section_view(section: Section, kit: &Kit) -> El {
    let hint = (!section.hint.is_empty()).then(|| muted(section.hint, kit));
    let rows = section.settings.into_iter().map(|setting| {
        let hint = (!setting.hint.is_empty()).then(|| muted(setting.hint, kit));
        let words = col().grow(1.0).min_w(0.0).child(label(setting.title, kit)).children(hint);
        let row = row().w_full().h(ROW).center_y().children([words, setting.control]);

        col().w_full().child(row).child(line(kit))
    });

    col()
        .key(section.title)
        .w_full()
        .child(text(section.title).font(kit.ty.body_medium).color(kit.c.text_base))
        .children(hint)
        .children(rows)
}

fn sections(settings: &Settings, kit: &Kit, menus: &mut Vec<El>) -> Vec<Section> {
    let theme = THEMES.iter().position(|(_, theme)| *theme == settings.theme).unwrap_or(0);
    let themes = segments("Theme", &THEMES.map(|(title, _)| title), theme, kit, |app, index| {
        app.settings.theme = THEMES[index].1;
    });
    let size = FONT_SIZES.iter().position(|(_, size)| *size == settings.font_size).unwrap_or(0);
    let sizes = select(
        settings,
        "Code font size",
        &FONT_SIZES.map(|(title, _)| title),
        size,
        SMALL_SELECT,
        kit,
        menus,
        |app, index| app.settings.font_size = FONT_SIZES[index].1,
    );
    let numbers = Switch::new(settings.shows_line_numbers)
        .label("Show line numbers")
        .hide_label()
        .on_toggle(|app: &mut App| {
            app.settings.shows_line_numbers = !app.settings.shows_line_numbers;
        })
        .build(kit);
    let model = select(
        settings,
        "Default model",
        &MODELS,
        settings.model,
        LARGE_SELECT,
        kit,
        menus,
        |app, index| app.settings.model = index,
    );
    let reasoning =
        segments("Default reasoning", &REASONING, settings.reasoning, kit, |app, index| {
            app.settings.reasoning = index;
        });
    let agent = segments(
        "Default agent",
        &AGENTS.map(|(name, _)| name),
        settings.agent,
        kit,
        |app, index| app.settings.agent = index,
    );

    vec![
        Section {
            title: "Appearance",
            hint: "How the app looks on this computer",
            settings: vec![
                Setting { title: "Theme", hint: "", control: themes },
                Setting { title: "Code font size", hint: "", control: sizes },
                Setting { title: "Show line numbers", hint: "", control: numbers },
            ],
        },
        Section {
            title: "Models",
            hint: "",
            settings: vec![
                Setting {
                    title: "Default model",
                    hint: "New sessions start with this",
                    control: model,
                },
                Setting { title: "Default reasoning", hint: "", control: reasoning },
            ],
        },
        Section {
            title: "Agents and permissions",
            hint: "",
            settings: vec![Setting {
                title: "Default agent",
                hint: AGENTS[settings.agent].1,
                control: agent,
            }],
        },
    ]
}

fn segments(
    name: &str,
    options: &[&str],
    selected: usize,
    kit: &Kit,
    pick: fn(&mut App, usize),
) -> El {
    SegmentedControl::new(options, Some(selected))
        .label(name)
        .fit()
        .on_pick(move |app: &mut App, index, _| pick(app, index))
        .build(kit)
}

#[allow(clippy::too_many_arguments)]
fn select(
    settings: &Settings,
    name: &'static str,
    options: &[&'static str],
    current: usize,
    width: f32,
    kit: &Kit,
    menus: &mut Vec<El>,
    pick: fn(&mut App, usize),
) -> El {
    let known = options.to_vec();

    Select::new(name, options)
        .label(name)
        .appearance(SelectAppearance::Field)
        .width(width)
        .current(Some(options[current]))
        .open(settings.open_select == Some(name))
        .on_toggle(move |app: &mut App| {
            app.settings.open_select = (app.settings.open_select != Some(name)).then_some(name);
        })
        .on_close(|app: &mut App| app.settings.open_select = None)
        .on_choose(move |app: &mut App, chosen: &str, _| {
            app.settings.open_select = None;

            if let Some(index) = known.iter().position(|option| *option == chosen) {
                pick(app, index);
            }
        })
        .build(kit, menus)
}
