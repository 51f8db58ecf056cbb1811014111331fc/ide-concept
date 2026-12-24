use super::Layout;

pub const HANDLE: f32 = 8.0;
pub const TREE_MIN: f32 = 180.0;
pub const EDITOR_MIN: f32 = 320.0;
pub const CHAT_MIN: f32 = 360.0;
const SPEED: f64 = 15.0;
const DURATION: f64 = 0.55;

pub struct Splits {
    pub chat: f32,
    pub tree: f32,
    pub tree_beside_code: f32,
}

impl Default for Splits {
    fn default() -> Self {
        Self { chat: 0.64, tree: 0.28, tree_beside_code: 0.18 }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shares {
    code: f32,
    split: f32,
    chat: f32,
    pub tree: f32,
}

impl Shares {
    pub fn of(layout: Layout, has_tree: bool) -> Self {
        let share = |other| f32::from(u8::from(layout == other));

        Self {
            code: share(Layout::Code),
            split: share(Layout::Split),
            chat: share(Layout::Chat),
            tree: f32::from(u8::from(has_tree)),
        }
    }

    fn towards(self, to: Self, amount: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * amount;

        Self {
            code: mix(self.code, to.code),
            split: mix(self.split, to.split),
            chat: mix(self.chat, to.chat),
            tree: mix(self.tree, to.tree),
        }
    }
}

pub struct Slide {
    from: Shares,
    to: Shares,
    started: f64,
}

impl Slide {
    pub fn resting(at: Shares) -> Self {
        Self { from: at, to: at, started: f64::NEG_INFINITY }
    }

    pub fn go_to(&mut self, to: Shares, now: f64) {
        if to != self.to {
            *self = Self { from: self.at(now), to, started: now };
        }
    }

    pub fn is_moving(&self, now: f64) -> bool {
        now - self.started < DURATION
    }

    pub fn end(&self) -> Shares {
        self.to
    }

    pub fn at(&self, now: f64) -> Shares {
        if !self.is_moving(now) {
            return self.to;
        }

        let passed = (now - self.started) * SPEED;
        let amount = 1.0 - (1.0 + passed) * (-passed).exp();

        self.from.towards(self.to, amount as f32)
    }
}

#[derive(PartialEq, Debug)]
pub struct Panels {
    pub files: f32,
    pub chat: f32,
    pub tree: f32,
    pub files_left: f32,
    pub tree_left: f32,
}

impl Panels {
    pub fn new(shares: Shares, splits: &Splits, width: f32) -> Self {
        let sized = |ratio: f32, room: f32, first_min: f32, second_min: f32| {
            (ratio * room).min(room - second_min).max(first_min)
        };
        let room = width - HANDLE;
        let files_beside_chat = sized(splits.chat, room, EDITOR_MIN, CHAT_MIN);
        let chat_beside_files = room - files_beside_chat;
        let tree_beside_chat = sized(splits.tree, files_beside_chat - HANDLE, TREE_MIN, EDITOR_MIN);
        let tree_beside_code = sized(splits.tree_beside_code, room, TREE_MIN, EDITOR_MIN);
        let tree = tree_beside_code * shares.code + tree_beside_chat * (1.0 - shares.code);

        Self {
            files: width * shares.code + files_beside_chat * (1.0 - shares.code),
            chat: width * shares.chat + chat_beside_files * (1.0 - shares.chat),
            tree,
            files_left: -(files_beside_chat + HANDLE) * shares.chat,
            tree_left: -(tree + HANDLE) * (1.0 - shares.tree),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: f32 = 1344.0;

    fn panels(layout: Layout, has_tree: bool) -> Panels {
        Panels::new(Shares::of(layout, has_tree), &Splits::default(), WIDTH)
    }

    #[test]
    fn code_pushes_the_chat_past_the_right_edge() {
        assert_eq!(panels(Layout::Code, true).files, WIDTH);
    }

    #[test]
    fn chat_pushes_the_files_past_the_left_edge() {
        let panels = panels(Layout::Chat, true);

        assert_eq!(panels.chat, WIDTH);
        assert_eq!(panels.files_left, -(panels.files + HANDLE));
    }

    #[test]
    fn split_fills_the_window() {
        let panels = panels(Layout::Split, false);

        assert_eq!(panels.files + HANDLE + panels.chat, WIDTH);
        assert_eq!(panels.tree_left, -(panels.tree + HANDLE));
    }

    #[test]
    fn a_new_layout_starts_from_where_the_panels_are() {
        let code = Shares::of(Layout::Code, true);
        let mut slide = Slide::resting(code);

        slide.go_to(Shares::of(Layout::Chat, true), 1.0);
        let halfway = slide.at(1.1);
        assert!(halfway != code && halfway != slide.end());

        slide.go_to(code, 1.1);
        assert_eq!(slide.at(1.1), halfway);
        assert_eq!(slide.at(1.1 + DURATION), code);
    }
}
