use super::Layout;

const SPEED: f64 = 15.0;
const DURATION: f64 = 0.55;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shares {
    pub code: f32,
    pub split: f32,
    pub chat: f32,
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

#[cfg(test)]
mod tests {
    use super::*;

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
