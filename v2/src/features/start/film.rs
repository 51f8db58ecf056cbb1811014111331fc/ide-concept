use std::cell::RefCell;
use std::path::{Path, PathBuf};

use rune::{Player, Waker};

const FOLDER: &str = "film";
const SOURCE: &str = "assets/film";
const FILE: &str = "film.mp4";
const RESOURCES: &str = "Resources";
const CONTENTS_ABOVE_PROGRAM: usize = 2;

#[derive(Default)]
pub struct Film {
    player: RefCell<Option<Player>>,
}

impl Film {
    pub fn play(&self, waker: Option<&Waker>) -> Player {
        self.player.borrow_mut().get_or_insert_with(|| start(waker)).clone()
    }

    pub fn stop(&self) {
        self.player.take();
    }
}

fn start(waker: Option<&Waker>) -> Player {
    let player = Player::video_only(folder().join(FILE));
    player.set_looping(true);

    if let Some(waker) = waker {
        player.set_waker(waker.clone());
    }

    player.play();

    player
}

fn folder() -> PathBuf {
    let program = std::env::current_exe().and_then(|path| path.canonicalize()).unwrap_or_default();
    let contents = program.ancestors().nth(CONTENTS_ABOVE_PROGRAM);
    let bundled = contents.map(|folder| folder.join(RESOURCES).join(FOLDER));

    bundled
        .filter(|folder| folder.is_dir())
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join(SOURCE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_film() {
        assert!(folder().join(FILE).is_file());
    }
}
