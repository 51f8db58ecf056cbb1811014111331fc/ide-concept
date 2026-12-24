mod general;
mod model;
mod parts;
mod places;
mod skills;

use rune::{El, ScrollSpec, col};
use rune_kit::Kit;

use super::{Agents, Item, Kind};

pub use general::NAME;
pub use parts::project_input;

pub fn item_form(agents: &Agents, item: &Item, kit: &Kit, menus: &mut Vec<El>) -> El {
    let mut sections =
        vec![general::general(agents, item, kit), general::instructions(agents, item, kit)];

    if item.kind == Kind::Agent {
        sections.push(skills::skills(agents, item, kit, menus));
        sections.push(model::model(agents, item, kit, menus));
    }

    sections.push(places::where_it_lives(agents, item, kit));

    if item.kind == Kind::Agent {
        sections.push(places::memory(&item.name, kit));
    }

    col()
        .key(format!("item form {}", item.id))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(sections)
}
