use super::Terminal;
use crate::shared::sizes::TITLE_BAR;

const SIZE: [f32; 2] = [640.0, 400.0];
const MIN_SIZE: [f32; 2] = [480.0, 260.0];
const EDGE: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub at: [f32; 2],
    pub size: [f32; 2],
}

impl Rect {
    pub fn kept_in(self, window: [f32; 2]) -> Self {
        let near = [EDGE, TITLE_BAR];
        let size = [0, 1].map(|axis| {
            let space = window[axis] - EDGE - near[axis];

            self.size[axis].max(MIN_SIZE[axis]).min(space)
        });
        let at =
            [0, 1].map(|axis| self.at[axis].min(window[axis] - EDGE - size[axis]).max(near[axis]));

        Self { at, size }
    }
}

impl Terminal {
    pub(super) fn rect_in(&self, window: [f32; 2]) -> Rect {
        let under_the_button = Rect { at: [window[0], TITLE_BAR], size: SIZE };

        self.rect.unwrap_or(under_the_button).kept_in(window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_inside_the_window() {
        let window = [1000.0, 700.0];
        let rect = Rect { at: [2000.0, -50.0], size: [100.0, 5000.0] }.kept_in(window);

        assert_eq!(rect.size, [MIN_SIZE[0], 700.0 - EDGE - TITLE_BAR]);
        assert_eq!(rect.at, [1000.0 - EDGE - MIN_SIZE[0], TITLE_BAR]);
    }
}
