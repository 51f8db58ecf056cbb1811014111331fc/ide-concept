use rune::{El, Tx, col, icon, row, text};
use rune_kit::Kit;

use super::Composer;
use crate::app::App;
use crate::features::agents::Item;
use crate::shared::colors::accent;
use crate::shared::glass;
use crate::shared::icons::SKILL;
use crate::shared::rows::pressable_row;
use crate::shared::widgets::{SMALL_ICON, chip, muted};

const PADDING: f32 = 6.0;
const GAP: f32 = 4.0;
const CHIP: f32 = 22.0;
const PICKER_TITLE: f32 = 22.0;

pub fn matching_skills(app: &App) -> Vec<&Item> {
    let Some(query) = app.chat.composer.skill_query() else { return vec![] };

    app.agents.skills().filter(|skill| skill.is_on && skill.name.starts_with(query)).collect()
}

pub fn chosen_skill(composer: &Composer, kit: &Kit) -> Option<El> {
    let color = accent(kit);
    let name = text(composer.skill.clone()?).font(kit.ty.small_medium).color(color).nowrap();
    let mark = icon(&SKILL, SMALL_ICON).color(color);

    Some(chip([mark, name], kit).h(CHIP).fill(kit.c.info.bg))
}

pub fn skill_picker(app: &App, kit: &Kit) -> Option<El> {
    let skills = matching_skills(app);

    if skills.is_empty() {
        return None;
    }

    let picked = app.chat.composer.picked.min(skills.len() - 1);
    let rows = skills.iter().enumerate().map(|(index, skill)| {
        let is_picked = index == picked;
        let color = if is_picked { accent(kit) } else { kit.c.icon_muted };
        let name = skill.name.clone();

        pressable_row(name.clone(), is_picked, kit)
            .child(icon(&SKILL, SMALL_ICON).color(color).a11y_hidden())
            .child(text(name.clone()).font(kit.ty.mono).color(kit.c.text_base).nowrap())
            .child(muted(skill.when.clone(), kit).truncate())
            .on_press(move |app: &mut App, _: &mut Tx| app.chat.composer.choose_skill(&name))
    });
    let title = row().h(PICKER_TITLE).px(PADDING + 2.0).center_y().child(muted("Skills", kit));
    let view = col()
        .w_full()
        .padding(GAP)
        .radius(kit.radius.lg)
        .role("listbox")
        .label("Skills")
        .child(title)
        .children(rows);

    Some(glass::floating(view, kit))
}
