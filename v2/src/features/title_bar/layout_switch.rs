use rune::{Color, El};
use rune_kit::{Kit, SegmentedControl, SegmentedLook, SegmentedMetrics};

use super::{GROUP_HEIGHT, GROUP_PADDING};
use crate::app::{App, Layout};
use crate::shared::glass;
use crate::shared::icons;

const SEGMENT_WIDTH: f32 = 36.0;
const SEGMENT_GAP: f32 = 2.0;
const LAYOUTS: [Layout; 3] = [Layout::Code, Layout::Split, Layout::Chat];

pub fn layout_switch(app: &App, kit: &Kit) -> El {
    let selected = LAYOUTS.iter().position(|layout| *layout == app.layout);
    let chat = chat_label(app);
    let items = [
        ("Code layout", &icons::CODE),
        ("Split layout", &icons::SIDE_BY_SIDE),
        (chat.as_str(), &icons::COMMENT),
    ];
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
        .build(&switch_kit(kit));

    glass::bar_group(control, kit)
}

fn chat_label(app: &App) -> String {
    match app.chat.example_note() {
        Some(note) if app.layout == Layout::Code => format!("Chat layout, the agent is {note}"),
        _ => "Chat layout".to_owned(),
    }
}

fn switch_kit(kit: &Kit) -> Kit {
    let mut switch = kit.clone();
    switch.metrics.segmented = Some(SegmentedMetrics {
        radius: kit.radius.lg,
        inset: GROUP_PADDING,
        gap: SEGMENT_GAP,
        ..SegmentedMetrics::kit(kit)
    });

    switch
}
