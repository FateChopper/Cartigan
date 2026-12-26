//! Memory cards and drives that hold games and can be taken out.
//!
//! A game on a card that is out stays in the collection, with everything that is written down about
//! it. It only looks like a ghost until the card is back.

use cartigan_core::game::Game;

use crate::app::{App, Effect, View};

/// How much of a game shows while its card is out.
const GHOST: f32 = 0.4;

#[derive(Debug, Default)]
pub(crate) struct Cards {
    /// The names of those that are out, or nothing before Android was asked.
    out: Option<Vec<String>>,
    /// One came back during a game, and may have something new on it.
    unread: bool,
}

/// The name of the card that a document is on. Android puts it first in the link to the folder.
fn card_of(uri: &str) -> Option<&str> {
    let (_, folder) = uri.split_once("/tree/")?;
    let (card, _) = folder.split_once("%3A")?;
    Some(card)
}

impl App {
    /// The cards with a chosen folder, and whether each one is in.
    pub fn set_cards(&mut self, cards: Vec<(String, bool)>, now: f64) {
        let (inside, out): (Vec<_>, Vec<_>) = cards.into_iter().partition(|(_, is_in)| *is_in);
        let out: Vec<String> = out.into_iter().map(|(card, _)| card).collect();
        let before = self.cards.out.replace(out.clone());
        if before.as_ref() == Some(&out) {
            return;
        }
        self.touch_state();
        // At the start this is how things are, and no news.
        let Some(before) = before else { return };
        if let Some(gone) = out.iter().find(|card| !before.contains(card)) {
            let on_it = |game: &&Game| card_of(game.document()) == Some(gone);
            let message = match self.games.iter().filter(on_it).count() {
                0 => "The memory card is out.".to_owned(),
                1 => "The memory card is out. The game on it waits until it is back.".to_owned(),
                count => {
                    format!("The memory card is out. Its {count} games wait until it is back.")
                }
            };
            return self.say(message, now);
        }
        if !inside.iter().any(|(card, _)| before.contains(card)) {
            // Its folder isn't used any more.
            return;
        }
        // Pictures that couldn't be read get another chance, and a computer may have put games on it.
        self.art.clear();
        self.say("The memory card is back.", now);
        self.cards.unread = true;
        self.read_cards();
    }

    /// Looks for games on a card that came back, but never while one is played.
    pub(crate) fn read_cards(&mut self) {
        if !matches!(self.view, View::Playing | View::Ritual { .. })
            && std::mem::take(&mut self.cards.unread)
        {
            self.effects.push(Effect::Rescan);
        }
    }

    pub(crate) fn is_out(&self, index: usize) -> bool {
        let Some(out) = self.cards.out.as_ref().filter(|out| !out.is_empty()) else { return false };
        let card = self.games.get(index).and_then(|game| card_of(game.document()));
        card.is_some_and(|card| out.iter().any(|gone| gone == card))
    }

    /// How much of a game there is to see.
    pub(crate) fn solid(&self, index: usize) -> f32 {
        if self.is_out(index) { GHOST } else { 1.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::card_of;

    #[test]
    fn the_link_of_a_game_names_its_card() {
        let start = "content://com.android.externalstorage.documents/tree/";
        let on_card = format!("{start}1A2B-3C4D%3AROMs/document/1A2B-3C4D%3AROMs%2FSNES%2Fa.sfc");
        assert_eq!(card_of(&on_card), Some("1A2B-3C4D"));
        let inside = format!("{start}primary%3AROMs/document/primary%3AROMs%2Fa.sfc");
        assert_eq!(card_of(&inside), Some("primary"));
        assert_eq!(card_of("gamenative://run?appid=620"), None);
    }
}
