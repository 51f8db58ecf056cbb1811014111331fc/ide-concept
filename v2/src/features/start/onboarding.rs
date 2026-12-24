use rune::{El, Icon, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit, RadioGroup, RadioItem};
use rune_theme_opencode::icons;

use crate::app::App;
use crate::features::chat::data::PERMISSIONS;
use crate::shared::colors::added;
use crate::shared::eyes::{Mood, eyes};
use crate::shared::widgets::{SMALL_ICON, card, label, line, muted, tile};

const WIDTH: f32 = 540.0;
const PADDING: f32 = 28.0;
const GAP: f32 = 8.0;
const SECTION_GAP: f32 = 18.0;
const EYES: f32 = 48.0;
const INFO_ROW: f32 = 52.0;
const DOT: f32 = 6.0;
const CURRENT_DOT: f32 = 18.0;
const STEPS: usize = 2;

pub fn onboarding(app: &App, kit: &Kit, layer: &mut Vec<El>) {
    let Some(step) = app.start.step else { return };
    let content = match step {
        0 => welcome(app, kit),
        _ => choose_permissions(app, kit),
    };

    Dialog::new("onboarding", "Get started")
        .open(true)
        .header(false)
        .body_padded(false)
        .click_outside(false)
        .width(WIDTH)
        .fit()
        .child(col().w_full().padding(PADDING).gap(SECTION_GAP).children(content))
        .footer(footer(step, kit))
        .on_close(|_: &mut App| {})
        .build(kit, layer);
}

fn footer(step: usize, kit: &Kit) -> El {
    let dots = (0..STEPS).map(|index| {
        let (width, color) =
            if index == step { (CURRENT_DOT, kit.c.text_base) } else { (DOT, kit.c.text_faint) };

        el().size(width, DOT).radius(DOT / 2.0).fill(color).a11y_hidden()
    });
    let button = |title: &str, image, variant, next: Option<usize>| {
        Button::new(title)
            .icon(image)
            .variant(variant)
            .on_press(move |app: &mut App, _: &mut Tx| app.start.step = next)
            .build(kit)
    };
    let back = step
        .checked_sub(1)
        .map(|previous| button("Back", &icons::ARROW_LEFT, ButtonVariant::Ghost, Some(previous)));
    let next = if step + 1 == STEPS {
        button("Start", &icons::CHECK_SMALL, ButtonVariant::Contrast, None)
    } else {
        button("Continue", &icons::ARROW_RIGHT, ButtonVariant::Contrast, Some(step + 1))
    };

    row()
        .w_full()
        .gap(GAP)
        .center_y()
        .child(row().gap(DOT).label(format!("Step {} of {STEPS}", step + 1)).children(dots))
        .child(el().grow(1.0))
        .children(back)
        .child(next)
}

fn heading(title: &str, details: &str, kit: &Kit) -> El {
    col()
        .w_full()
        .gap(GAP)
        .child(text(title.to_owned()).font(kit.ty.body_medium).color(kit.c.text_base))
        .child(text(details.to_owned()).font(kit.ty.ui).color(kit.c.text_muted).wrap())
}

fn welcome(app: &App, kit: &Kit) -> Vec<El> {
    let facts = card(kit)
        .child(info("OpenCode is installed", "The agent runs through OpenCode 1.19.3", true, kit))
        .child(line(kit))
        .child(info("Open projects from a terminal", "ide .  or  ide ~/code/app", false, kit));

    vec![
        eyes(Mood::Resting, app.now, EYES),
        heading(
            "Welcome",
            "The agent works in your project, and you review and commit its changes.",
            kit,
        ),
        facts,
    ]
}

fn info(title: &str, hint: &str, is_done: bool, kit: &Kit) -> El {
    let (image, color): (&'static Icon, _) = if is_done {
        (&icons::CHECK_SMALL, added(kit))
    } else {
        (&icons::CONSOLE, kit.c.icon_muted)
    };

    row()
        .w_full()
        .h(INFO_ROW)
        .px(GAP * 1.5)
        .gap(GAP * 1.5)
        .center_y()
        .child(tile(icon(image, SMALL_ICON).color(color).a11y_hidden(), kit))
        .child(col().child(label(title, kit)).child(muted(hint, kit)))
}

fn choose_permissions(app: &App, kit: &Kit) -> Vec<El> {
    let choices =
        PERMISSIONS.iter().fold(RadioGroup::new().label("Permissions"), |group, (name, hint)| {
            let hint = if *name == PERMISSIONS[0].0 {
                format!("{hint}. Best to start with.")
            } else {
                hint.to_string()
            };

            group.item(
                RadioItem::new(*name, app.chat.composer.permission_mode == *name)
                    .description(hint)
                    .on_select(|app: &mut App| app.chat.composer.permission_mode = name),
            )
        });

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
