use rune::El;
use rune_kit::{Kit, SegmentedControl, Select, SelectAppearance};

use crate::app::{App, Popup};

type Pick = fn(&mut App, usize);

pub struct Dropdown<'a> {
    pub name: &'static str,
    pub options: &'a [&'static str],
    pub hints: &'a [&'static str],
    pub selected: usize,
    pub width: f32,
    pub max_height: Option<f32>,
    pub pick: Pick,
}

impl Dropdown<'_> {
    pub fn build(self, app: &App, kit: &Kit, layer: &mut Vec<El>) -> El {
        let Self { name, options, hints, selected, width, max_height, pick } = self;
        let popup = Popup::Dropdown(name);
        let known = options.to_vec();
        let hints: Vec<_> = hints.iter().copied().map(Some).collect();
        let select = Select::new(name, options)
            .label(name)
            .appearance(SelectAppearance::Field)
            .width(width)
            .current(Some(options[selected]))
            .open(app.popup == Some(popup))
            .on_toggle(move |app: &mut App| app.toggle_popup(popup))
            .on_close(move |app: &mut App| app.close_popup(popup))
            .on_choose(move |app: &mut App, chosen: &str, _| {
                app.close_popup(popup);

                if let Some(index) = known.iter().position(|option| *option == chosen) {
                    pick(app, index);
                }
            });
        let select = if hints.is_empty() { select } else { select.details(&hints) };
        let select = max_height.into_iter().fold(select, Select::max_height);

        select.build(kit, layer)
    }
}

pub struct Segments<'a> {
    pub name: &'static str,
    pub options: &'a [&'static str],
    pub selected: usize,
    pub width: Option<f32>,
    pub pick: Pick,
}

impl Segments<'_> {
    pub fn build(self, kit: &Kit) -> El {
        let Self { name, options, selected, width, pick } = self;
        let control = SegmentedControl::new(options, Some(selected)).label(name);
        let control = if width.is_some() { control.width(width) } else { control.fit() };

        control.on_pick(move |app: &mut App, index, _| pick(app, index)).build(kit)
    }
}
