mod moods;
mod motion;
mod outline;

use rune::{Color, El, Shape, ShapeGradient, el};

use motion::{Face, GAP, SETTLE_SECONDS};
use outline::{Point, round, smile};

const LAGOON: [u32; 2] = [0x9E_F7_E6, 0x18_9E_C8];
const MIST: [u32; 2] = [0xD5_DE_E6, 0x6F_85_96];
const AMBER: [u32; 2] = [0xFF_E0_8F, 0xF2_94_22];
const MINT: [u32; 2] = [0xC2_F7_B4, 0x2C_B6_73];
const STONE: [u32; 2] = [0xEC_EC_EC, 0x8C_8C_8C];
const VIOLET: [u32; 2] = [0xDC_CB_FF, 0x7C_69_E6];
const SKY: [u32; 2] = [0xC4_E0_FF, 0x46_82_F5];
const CORAL: [u32; 2] = [0xFF_C6_B4, 0xEA_57_48];
const VIEW: [f32; 2] = [1.8, 1.2];

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Work {
    pub started: Option<f64>,
    pub stopped: Option<f64>,
}

impl Work {
    pub fn started_at(now: f64) -> Self {
        Self { started: Some(now), stopped: None }
    }

    pub fn stop(&mut self, now: f64) {
        if self.started.is_some() && self.stopped.is_none() {
            self.stopped = Some(now);
        }
    }

    pub fn seconds(&self, now: f64) -> f32 {
        self.started.map_or(0.0, |started| (self.stopped.unwrap_or(now) - started) as f32)
    }

    pub fn is_moving(&self, now: f64) -> bool {
        match (self.started, self.stopped) {
            (Some(_), None) => true,
            (Some(_), Some(stopped)) => now - stopped < f64::from(SETTLE_SECONDS),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Resting,
    Starting,
    Asking,
    Stopped,
    Asleep,
    Searching,
    Looking,
    Worried,
    Happy,
    Intro(f64),
    Working(Work),
    WorkingThenHappy(Work),
}

fn working_face(work: Work, now: f64, stays_happy: bool) -> Face {
    let worked = work.seconds(now);

    match work.stopped {
        Some(stopped) => motion::after_work(worked, (now - stopped) as f32, stays_happy),
        None => motion::working(worked),
    }
}

pub fn eyes(mood: Mood, now: f64, width: f32) -> El {
    let (eyes, colors) = outlines(mood, now);

    draw(eyes, colors.map(Color::srgb), width)
}

pub fn plain_eyes(mood: Mood, now: f64, width: f32, color: Color) -> El {
    draw(outlines(mood, now).0, [color; 2], width)
}

fn draw(eyes: [Vec<Point>; 2], [top, bottom]: [Color; 2], width: f32) -> El {
    let scale = width / VIEW[0];
    let place = |[x, y]: Point| [(x + VIEW[0] / 2.0) * scale, (y + VIEW[1] / 2.0) * scale];
    let shape = eyes.into_iter().fold(Shape::new(), |shape, eye| {
        let points: Vec<Point> = eye.into_iter().map(place).collect();

        shape.fill_gradient(points, ShapeGradient::vertical(top, bottom))
    });

    el().size(width, width * VIEW[1] / VIEW[0]).shape(shape).a11y_hidden()
}

fn outlines(mood: Mood, now: f64) -> ([Vec<Point>; 2], [u32; 2]) {
    match mood {
        Mood::Starting => (moods::starting(now), MIST),
        Mood::Asking => (moods::asking(now), AMBER),
        Mood::Stopped => (moods::stopped(), STONE),
        Mood::Asleep => (moods::asleep(now), VIOLET),
        Mood::Searching => (moods::searching(now), SKY),
        Mood::Looking => (moods::looking(now), LAGOON),
        Mood::Worried => (moods::worried(now), CORAL),
        Mood::Resting => face_outlines(&motion::resting(), LAGOON),
        Mood::Happy => face_outlines(&motion::happy(), MINT),
        Mood::Intro(since) => face_outlines(&motion::intro((now - since).max(0.0) as f32), LAGOON),
        Mood::Working(work) => worked_outlines(&working_face(work, now, false)),
        Mood::WorkingThenHappy(work) => worked_outlines(&working_face(work, now, true)),
    }
}

fn worked_outlines(face: &Face) -> ([Vec<Point>; 2], [u32; 2]) {
    face_outlines(face, if face.smile > 0.0 { MINT } else { LAGOON })
}

fn face_outlines(face: &Face, colors: [u32; 2]) -> ([Vec<Point>; 2], [u32; 2]) {
    let eyes = if face.smile > 0.0 {
        [-GAP, GAP].map(|x| smile(x, face.smile))
    } else {
        face.eyes.map(|eye| round(|angle| eye.point(angle)))
    };

    (eyes, colors)
}
