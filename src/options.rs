//! What the Options menu changes, kept between sessions in `options.txt` (`<name>
//! <value>` per line) beside the best times. All of it is about how the game looks;
//! none of it touches the physics, so times and ghosts stay comparable.

use crate::progress::data_dir;
use crate::render::Look;
use log::{info, warn};
use std::path::PathBuf;

pub const ZOOM_MIN: f32 = 2.0;
pub const ZOOM_MAX: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub look: Look,
    pub zoom: f32,
    /// Show the ghost of the best run.
    pub ghost: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options { look: Look::Smooth, zoom: 6.0, ghost: true }
    }
}

/// Rows of the menu.
pub const ROWS: usize = 3;

impl Options {
    fn path() -> Option<PathBuf> {
        data_dir().map(|d| d.join("marble-recovery").join("options.txt"))
    }

    pub fn load() -> Options {
        Options::path().and_then(|p| std::fs::read_to_string(p).ok()).map_or_else(Options::default, |t| Options::parse(&t))
    }

    /// Anything unknown or out of range keeps its default.
    fn parse(text: &str) -> Options {
        let mut o = Options::default();
        for l in text.lines() {
            match l.trim().split_once(' ').map(|(k, v)| (k, v.trim())) {
                Some(("picture", v)) => o.look = Look::from_name(v).unwrap_or(o.look),
                Some(("zoom", v)) => {
                    if let Some(z) = v.parse::<f32>().ok().filter(|z| z.is_finite()) {
                        o.zoom = z.round().clamp(ZOOM_MIN, ZOOM_MAX);
                    }
                }
                Some(("ghost", v)) => o.ghost = v != "off",
                _ => {}
            }
        }
        o
    }

    fn text(&self) -> String {
        format!("picture {}\nzoom {}\nghost {}\n", self.look.name(), self.zoom, if self.ghost { "on" } else { "off" })
    }

    pub fn save(&self) {
        info!("options: {self:?}");
        let Some(path) = Options::path() else { return };
        let result = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&path, self.text()));
        if let Err(e) = result {
            warn!("could not save options to {}: {e}", path.display());
        }
    }

    pub fn zoom_by(&mut self, d: i32) {
        self.zoom = (self.zoom + d as f32).clamp(ZOOM_MIN, ZOOM_MAX);
    }

    /// Change row `row` by `d` steps (left is negative).
    pub fn change(&mut self, row: usize, d: i32) {
        match row {
            0 if d % 2 != 0 => self.look = self.look.other(),
            1 => self.zoom_by(d),
            2 if d % 2 != 0 => self.ghost = !self.ghost,
            _ => {}
        }
    }

    /// Enter on a row: the next value, round again from the end.
    pub fn next(&mut self, row: usize) {
        if row == 1 && self.zoom >= ZOOM_MAX {
            self.zoom = ZOOM_MIN;
        } else {
            self.change(row, 1);
        }
    }

    /// Name, value and a word of explanation for each row.
    pub fn rows(&self) -> [(&'static str, String, &'static str); ROWS] {
        [
            (
                "Picture",
                match self.look {
                    Look::Smooth => "Smooth".into(),
                    Look::Classic => "Classic".into(),
                },
                match self.look {
                    Look::Smooth => "round marbles with clean edges",
                    Look::Classic => "marbles edged in Braille dots",
                },
            ),
            ("Zoom", format!("{}", self.zoom), "+ and - work while you play, too"),
            ("Ghost", if self.ghost { "On" } else { "Off" }.into(), "race your best run"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_round_trip_and_survive_garbage() {
        let o = Options { look: Look::Classic, zoom: 4.0, ghost: false };
        assert_eq!(Options::parse(&o.text()), o);
        assert_eq!(Options::parse("picture nope\nzoom NaN\n\nwhat\n"), Options::default());
        assert_eq!(Options::parse("zoom 900").zoom, ZOOM_MAX);
    }

    #[test]
    fn every_row_changes_and_comes_back() {
        for row in 0..ROWS {
            let mut o = Options::default();
            o.change(row, 1);
            assert_ne!(o, Options::default(), "row {row}");
            o.change(row, -1);
            assert_eq!(o, Options::default(), "row {row}");
            for _ in 0..20 {
                o.next(row);
                assert!((ZOOM_MIN..=ZOOM_MAX).contains(&o.zoom));
            }
        }
    }
}
