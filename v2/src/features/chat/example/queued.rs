use rune::{El, Tx, col, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use crate::app::App;
use crate::features::chat::messages::queued_bubble;
use crate::shared::widgets::muted;

const GAP: f32 = 4.0;

pub fn queued_messages(app: &App, kit: &Kit) -> Vec<El> {
    if !app.chat.is_running() {
        return vec![];
    }

    let action = |title: &str, index: usize| {
        Button::new(title)
            .variant(ButtonVariant::GhostMuted)
            .control_size(ControlSize::Small)
            .on_press(move |app: &mut App, _: &mut Tx| {
                app.chat.example.queued.remove(index);
            })
            .build(kit)
    };
    let view = |(index, message): (usize, &String)| {
        let actions = row()
            .w_full()
            .justify_end()
            .center_y()
            .child(muted("Queued · runs after this step", kit))
            .children([action("Send now", index), action("Remove", index)]);

        col()
            .key(format!("queued {index}"))
            .w_full()
            .gap(GAP)
            .children([queued_bubble(message, kit), actions])
    };

    app.chat.example.queued.iter().enumerate().map(view).collect()
}
