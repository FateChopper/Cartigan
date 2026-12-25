//! Keeps Home usable when a graphics driver doesn't survive the light on the 3D parts.
//!
//! A crash inside of a driver ends the whole app, and Android starts it again right away. So the
//! light that is about to be tried is written down first, and crossed out after enough pictures.

/// Starts that may end during the first pictures. One can be a coincidence, like an empty battery.
const TRIES: u32 = 2;
/// Pictures after which a light counts as working.
const PICTURES: u32 = 4;

#[derive(Debug, Default)]
pub struct Trial {
    /// Every light above this one is left out.
    most: Option<usize>,
    /// What the last start left behind: a light, and how often it was tried.
    before: Option<(usize, u32)>,
    /// The light that is being tried, and how many pictures are still to come.
    now: Option<(usize, u32)>,
}

impl Trial {
    /// `note` is what [`Trial::begin`] gave to an earlier start. Another version starts over.
    pub fn new(note: Option<&str>, version: &str) -> Self {
        let read = |note: &str| {
            let mut words = note.split_whitespace();
            (words.next()? == version).then_some(())?;
            Some((words.next()?.parse().ok()?, words.next()?.parse().ok()?))
        };
        let before: Option<(usize, u32)> = note.and_then(read);
        let failed = before.filter(|(_, tries)| *tries >= TRIES);
        Self { most: failed.map(|(level, _)| level.saturating_sub(1)), before, now: None }
    }

    /// The most that this device can take, if it is known.
    pub fn most(&self) -> Option<usize> {
        self.most
    }

    /// A light is about to be used for the first time. Returns what to write down before that.
    pub fn begin(&mut self, level: usize, version: &str) -> Option<String> {
        // What failed stays written down, and the plainest one has nothing below it.
        if level == 0 || self.most.is_some() || self.now.is_some_and(|(other, _)| other >= level) {
            return None;
        }
        self.now = Some((level, PICTURES));
        let tries = self.before.filter(|(other, _)| *other == level).map_or(0, |(_, tries)| tries);
        Some(format!("{version} {level} {}", tries + 1))
    }

    /// A picture is done. Returns `true` when the note can go.
    pub fn done(&mut self) -> bool {
        let Some((_, left)) = &mut self.now else { return false };
        *left -= 1;
        if *left > 0 {
            return false;
        }
        (self.now, self.before) = (None, None);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_crashes_in_a_row_leave_out_a_light_until_the_next_version() {
        let first = Trial::new(None, "9").begin(1, "9");
        assert_eq!(first.as_deref(), Some("9 1 1"));
        let mut second = Trial::new(first.as_deref(), "9");
        assert_eq!(second.most(), None, "once can be a coincidence");
        let note = second.begin(1, "9");
        assert_eq!(second.begin(1, "9"), None, "the other screen joins in");
        let mut third = Trial::new(note.as_deref(), "9");
        assert_eq!(third.most(), Some(0));
        assert_eq!(third.begin(1, "9"), None, "the note stays as it is");
        assert_eq!(Trial::new(note.as_deref(), "10").most(), None);
    }

    #[test]
    fn a_light_that_works_leaves_no_note() {
        let mut trial = Trial::new(Some("9 1 1"), "9");
        trial.begin(1, "9");
        assert_eq!((0..100).filter(|_| trial.done()).count(), 1);
        // The best one is tried on its own, and starts from one again.
        assert_eq!(trial.begin(2, "9").as_deref(), Some("9 2 1"));
        assert_eq!(Trial::new(Some("nonsense"), "9").most(), None);
    }
}
