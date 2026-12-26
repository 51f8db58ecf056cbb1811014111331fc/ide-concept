use super::slide::Shares;

pub const HANDLE: f32 = 8.0;
pub const TREE_MIN: f32 = 180.0;
pub const EDITOR_MIN: f32 = 320.0;
pub const CHAT_MIN: f32 = 360.0;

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
    use crate::app::Layout;

    const WIDTH: f32 = 1344.0;

    fn panels(layout: Layout, has_tree: bool) -> Panels {
        Panels::new(Shares::of(layout, has_tree, false), &Splits::default(), WIDTH)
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
}
