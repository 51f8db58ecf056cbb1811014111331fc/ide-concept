mod project_bar;

use rune::{Color, El, Tx, row};
use rune_kit::{Kit, SegmentedControl, SegmentedLook, SegmentedMetrics};
use rune_theme_opencode::icons;

use crate::app::{App, Layout, Screen};
use crate::shared::glass;
use crate::shared::widgets::icon_button;

use project_bar::project_bar;

pub const HEIGHT: f32 = 44.0;
const WINDOW_BUTTONS: f32 = 90.0;
const SIDES: f32 = 8.0;
const GAP: f32 = 4.0;
const GROUP_HEIGHT: f32 = 30.0;
const GROUP_PADDING: f32 = 3.0;
const SEGMENT_WIDTH: f32 = 36.0;
const SEGMENT_GAP: f32 = 2.0;
const TOOL_GAP: f32 = 2.0;
const LAYOUTS: [Layout; 3] = [Layout::Code, Layout::Split, Layout::Chat];

pub fn title_bar(app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
    let bar = row().w_full().h(HEIGHT).px(SIDES).center_y().window_drag();

    if app.screen == Screen::Start {
        return bar;
    }

    let side = || row().flex_basis(0.0).grow(1.0).min_w(0.0).gap(GAP).center_y();
    let settings = icon_button(
        "settings",
        &icons::SETTINGS_GEAR,
        "Settings",
        app.settings.is_open,
        kit,
        |app: &mut App, _: &mut Tx| app.settings.is_open = !app.settings.is_open,
    );

    let agents = icon_button(
        "agents",
        &icons::CUBE,
        "Agents and skills",
        app.agents.is_open,
        kit,
        |app: &mut App, _: &mut Tx| app.agents.is_open = !app.agents.is_open,
    );
    let terminal = icon_button(
        "terminal",
        &icons::TERMINAL,
        "Terminal",
        app.terminal.is_open,
        kit,
        |app: &mut App, tx: &mut Tx| app.toggle_terminal(tx),
    );
    let left = side().pl(WINDOW_BUTTONS - SIDES).child(layout_switch(app, kit));
    let tools = row()
        .h(GROUP_HEIGHT)
        .px(GROUP_PADDING)
        .gap(TOOL_GAP)
        .center_y()
        .children([terminal, agents, settings]);
    let right = side().justify_end().child(glass::bar_group(tools, kit));

    bar.child(left).child(project_bar(app, kit, layer)).child(right)
}

fn layout_switch(app: &App, kit: &Kit) -> El {
    let selected = LAYOUTS.iter().position(|layout| *layout == app.layout);
    let chat = match app.agent_note() {
        Some(note) if app.layout == Layout::Code => format!("Chat layout, the agent is {note}"),
        _ => "Chat layout".to_owned(),
    };
    let items = [
        ("Code layout", &icons::CODE),
        ("Split layout", &icons::SPLIT),
        (chat.as_str(), &icons::COMMENT),
    ];

    let mut switch = kit.clone();
    switch.metrics.segmented = Some(SegmentedMetrics {
        radius: kit.radius.lg,
        inset: GROUP_PADDING,
        gap: SEGMENT_GAP,
        ..SegmentedMetrics::kit(kit)
    });

    let control = SegmentedControl::icons_only(&items, selected)
        .label("Layout")
        .shortcut(0, "cmd+1")
        .shortcut(1, "cmd+2")
        .shortcut(2, "cmd+3")
        .segment_size(SEGMENT_WIDTH, GROUP_HEIGHT)
        .look(SegmentedLook {
            track_fill: Color::TRANSPARENT,
            track_border_width: 0.0,
            ..kit.metrics.segmented_look.unwrap_or_else(|| SegmentedLook::kit(kit))
        })
        .on_pick(|app: &mut App, index, _| app.set_layout(LAYOUTS[index]))
        .build(&switch);

    glass::bar_group(control, kit)
}
