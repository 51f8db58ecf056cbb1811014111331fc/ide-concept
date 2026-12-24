use rune::{El, text};
use rune_kit::{Kit, RadioGroup, RadioItem};

use super::heading;
use crate::app::App;
use crate::shared::run_options::PERMISSIONS;

pub fn choose_permissions(app: &App, kit: &Kit) -> Vec<El> {
    let choices = PERMISSIONS.iter().enumerate().fold(
        RadioGroup::new().label("Permissions"),
        |group, (index, (name, hint))| {
            let advice = if index == 0 { ". Best to start with." } else { "" };

            group.item(
                RadioItem::new(*name, app.chat.options.permissions == index)
                    .description(format!("{hint}{advice}"))
                    .on_select(move |app: &mut App| app.chat.options.permissions = index),
            )
        },
    );

    vec![
        heading(
            "What may the agent do without asking?",
            "You can change this for any session in Session settings.",
            kit,
        ),
        choices.build(kit),
        footnote(
            "Your agents and skills are saved with OpenCode: personal ones in ~/.config/opencode, project ones in the project's .opencode folder.",
            kit,
        ),
    ]
}

fn footnote(words: &str, kit: &Kit) -> El {
    text(words.to_owned()).font(kit.ty.small).color(kit.c.text_muted).wrap()
}
