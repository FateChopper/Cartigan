//! Games that wait in their emulators while the player uses Cartigan.
//!
//! Android can keep more than one emulator in the background, but each one can run only one
//! game, and the system may close a background emulator when memory runs low. This list never
//! pretends that a game is still waiting after that.

use crate::prefs::Session;

/// How many games may wait at once, including the one in the slot.
///
/// Each emulator can take hundreds of megabytes. Three is enough to switch among a few games
/// without filling an 8 GB Thor, and Android may still close one when memory runs low.
pub const MOST: usize = 3;

/// The package of an emulator, without a RetroArch core.
pub fn package(player: &str) -> &str {
    cartigan_core::systems::split(player).0
}

/// Whether two choices run in the same emulator process.
pub fn same_emulator(left: Option<&str>, right: Option<&str>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => package(left) == package(right),
        _ => false,
    }
}

/// Why a game could not be left waiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Full {
    /// [`MOST`] games are already waiting.
    Cap,
}

/// Games that are still in their emulators, besides the one in the slot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shelf {
    others: Vec<Session>,
}

impl Shelf {
    /// Restores a saved list. Entries past [`MOST`], counting the slot when `slotted` is true,
    /// are dropped from the end.
    pub fn from_saved(mut sessions: Vec<Session>, slotted: bool) -> Self {
        sessions.truncate(MOST - usize::from(slotted));
        Self { others: sessions }
    }

    /// The waiting games, newest first.
    pub fn others(&self) -> &[Session] {
        &self.others
    }

    /// Whether this game is waiting, and not the one in the slot.
    pub fn holds(&self, id: &str) -> bool {
        self.others.iter().any(|session| session.id == id)
    }

    /// The waiting session of this game.
    pub fn get(&self, id: &str) -> Option<&Session> {
        self.others.iter().find(|session| session.id == id)
    }

    /// How many games wait, counting the slot when `slotted` is true.
    pub fn count(&self, slotted: bool) -> usize {
        self.others.len() + usize::from(slotted)
    }

    /// Whether one more game can wait.
    pub fn room_for_another(&self, slotted: bool) -> bool {
        self.count(slotted) < MOST
    }

    /// Leaves `session` waiting. The same game moves to the front.
    pub fn park(&mut self, session: Session, slotted_after: bool) -> Result<(), Full> {
        self.others.retain(|other| other.id != session.id);
        if self.count(slotted_after) >= MOST {
            return Err(Full::Cap);
        }
        self.others.insert(0, session);
        Ok(())
    }

    /// Takes a waiting game so it can go back in the slot.
    pub fn take(&mut self, id: &str) -> Option<Session> {
        self.drop_id(id)
    }

    /// Forgets a waiting game.
    pub fn drop_id(&mut self, id: &str) -> Option<Session> {
        let at = self.others.iter().position(|session| session.id == id)?;
        Some(self.others.remove(at))
    }

    /// Forgets every waiting game in this emulator. That process can run only one.
    pub fn drop_package(&mut self, wanted: &str) -> Vec<Session> {
        let mut gone = Vec::new();
        self.others.retain(|session| {
            let same = session.player.as_deref().is_some_and(|player| package(player) == wanted);
            if same {
                gone.push(session.clone());
            }
            !same
        });
        gone
    }

    /// Forgets waiting games whose emulator is no longer running.
    pub fn drop_gone(&mut self, alive: impl Fn(&str) -> bool) -> Vec<Session> {
        let mut gone = Vec::new();
        self.others.retain(|session| {
            let live = session.player.as_deref().is_some_and(|player| alive(package(player)));
            if !live {
                gone.push(session.clone());
            }
            live
        });
        gone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, player: &str) -> Session {
        Session { id: id.into(), player: Some(player.into()), ..Session::default() }
    }

    #[test]
    fn a_parked_game_is_waiting() {
        let mut shelf = Shelf::default();
        shelf.park(session("id-0", "com.retroarch.aarch64#snes9x"), true).unwrap();
        assert!(shelf.holds("id-0"));
        assert_eq!(shelf.get("id-0").map(|s| s.id.as_str()), Some("id-0"));
        assert_eq!(shelf.count(true), 2);
        assert_eq!(shelf.others().len(), 1);
    }

    #[test]
    fn parking_the_same_game_again_moves_it_to_the_front() {
        let mut shelf = Shelf::default();
        shelf.park(session("id-0", "org.azahar_emu.azahar"), false).unwrap();
        shelf.park(session("id-2", "dev.eden.eden_emulator"), false).unwrap();
        shelf.park(session("id-0", "org.azahar_emu.azahar"), false).unwrap();
        let ids: Vec<_> = shelf.others().iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["id-0", "id-2"]);
    }

    #[test]
    fn a_fourth_waiting_game_is_refused() {
        let mut shelf = Shelf::default();
        shelf.park(session("id-0", "a"), false).unwrap();
        shelf.park(session("id-2", "b"), false).unwrap();
        shelf.park(session("id-4", "c"), false).unwrap();
        assert_eq!(shelf.count(false), MOST);
        assert!(!shelf.room_for_another(false));
        assert_eq!(shelf.park(session("id-1", "d"), false), Err(Full::Cap));
        assert!(!shelf.holds("id-1"));
    }

    #[test]
    fn the_slot_counts_toward_the_cap() {
        let mut shelf = Shelf::default();
        shelf.park(session("id-0", "a"), true).unwrap();
        shelf.park(session("id-2", "b"), true).unwrap();
        assert_eq!(shelf.count(true), MOST);
        assert!(!shelf.room_for_another(true));
        assert_eq!(shelf.park(session("id-4", "c"), true), Err(Full::Cap));
    }

    #[test]
    fn take_returns_the_game_so_it_can_go_back_in() {
        let mut shelf = Shelf::default();
        shelf.park(session("id-2", "org.azahar_emu.azahar"), false).unwrap();
        let taken = shelf.take("id-2").expect("waiting");
        assert_eq!(taken.id, "id-2");
        assert!(!shelf.holds("id-2"));
        assert_eq!(shelf.count(false), 0);
    }

    #[test]
    fn drop_id_forgets_only_that_game() {
        let mut shelf = Shelf::default();
        shelf.park(session("id-0", "a"), false).unwrap();
        shelf.park(session("id-2", "b"), false).unwrap();
        assert_eq!(shelf.drop_id("id-0").map(|s| s.id), Some("id-0".into()));
        assert!(!shelf.holds("id-0"));
        assert!(shelf.holds("id-2"));
    }

    #[test]
    fn the_same_emulator_cannot_keep_two_games() {
        assert!(same_emulator(
            Some("com.retroarch.aarch64#snes9x"),
            Some("com.retroarch.aarch64#mgba")
        ));
        assert!(!same_emulator(
            Some("com.retroarch.aarch64#snes9x"),
            Some("org.azahar_emu.azahar")
        ));
        assert!(!same_emulator(None, Some("org.azahar_emu.azahar")));

        let mut shelf = Shelf::default();
        shelf.park(session("id-0", "com.retroarch.aarch64#snes9x"), false).unwrap();
        shelf.park(session("id-2", "org.azahar_emu.azahar"), false).unwrap();
        let gone = shelf.drop_package("com.retroarch.aarch64");
        assert_eq!(gone.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["id-0"]);
        assert!(!shelf.holds("id-0"));
        assert!(shelf.holds("id-2"));
    }

    #[test]
    fn a_killed_emulator_is_no_longer_waiting() {
        let mut shelf = Shelf::default();
        shelf.park(session("id-0", "com.retroarch.aarch64#snes9x"), false).unwrap();
        shelf.park(session("id-2", "org.azahar_emu.azahar"), false).unwrap();
        let gone = shelf.drop_gone(|package| package == "org.azahar_emu.azahar");
        assert_eq!(gone.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["id-0"]);
        assert!(!shelf.holds("id-0"));
        assert!(shelf.holds("id-2"));
    }

    #[test]
    fn a_saved_list_never_keeps_more_than_the_cap() {
        let saved = (0..5).map(|i| session(&format!("id-{i}"), "emu")).collect();
        let shelf = Shelf::from_saved(saved, false);
        assert_eq!(shelf.others().len(), MOST);
        assert!(shelf.holds("id-0"));
        assert!(!shelf.holds("id-4"));
    }

    #[test]
    fn a_waiting_game_without_an_emulator_is_dropped_when_checked() {
        let mut shelf = Shelf::default();
        shelf
            .park(Session { id: "id-0".into(), player: None, ..Session::default() }, false)
            .unwrap();
        let gone = shelf.drop_gone(|_| true);
        assert_eq!(gone.len(), 1);
        assert!(!shelf.holds("id-0"));
    }
}
