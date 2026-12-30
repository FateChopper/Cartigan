# For the update after 0.40.0 (review-13, tree 59d2af97), 30 Dec 2026 (Sam)

**No bug holds it.** Part A comes with this update. Part B was there before. 1 to 3 are worth mending first.

## Part A: new with this update
### 1. The drawn map forgets your way (medium)
In about a dozen games Cartigan draws the map from where the player walks, because the game keeps none that it can read: Zelda and Metroid on the NES, Link's Awakening, both Oracles, The Minish Cap, Metroid II, Phantasy Star and a few more. That way is gone **whenever the handheld sleeps, or after a press of Home**, also for a second.

How to repeat: test `sam_after_sleep`. Walk seven squares, sleep and wake up, answer again: only the square you stand on is left.

Cause: `sync_follow` in `follow.rs` starts with a new `Follow` each time the wish comes back, and it leaves out only `near`. Keep `trails` and `rooms` too, as long as the game (`session.id`) is the same.

### 2. "See your game live here" comes too often (medium)
Emma's question. As long as Network Commands is off, it comes as the first card 15 seconds after **every start** of the 217 games, and again 15 seconds after **every sleep and every visit to Home**, for the same reason as 1. For somebody who doesn't want it, that is many times a day, and it says each time that others on the Wi-Fi could control RetroArch.

What I would change, nothing is changed:
- Come as the first card at the first three starts, all games together, and remember that in the settings.
- After that, only be one of the cards that take turns, and at most once for each start.
- Say there how to turn it off: "Settings, Device, Live from your game".

### 3. Unmute can jump from silence to very loud (low, but unpleasant with headphones)
Mute at a high volume, unmute, go down to nothing with the buttons, then press mute: it jumps back to the old volume, 14 of 15 here. It should go back to something quiet, because the player went down by hand. The same in Cartigan (`mute` in `mixer.rs`, older) and now over every app and in the quick menu (`Rocker.mute`). Forget the kept volume as soon as a step goes down to nothing.

### 4. "Triforce" is cut (low)
On the page of the first Zelda, "Trifo…" in the usual look too, not only in Pixel Quest, at 1240x1080. It fits at 640x480 and 1920x1080.

### 5. If Android answers late (only a handheld can show it)
Up to 119 ms, all is well. From about 120 ms on, one press counts twice and Android's own slider shows as well. I tried this with stand-ins, and Android normally answers at once.

## Part B: older, in 0.40.0 too
### 6. Boxes behind words are too small on one screen (medium for square screens)
Big themes, one screen. At 720x720 in Nightdrive and Comic, and at 640x480 in Comic, the name of the game sticks out of its box on the left and the line below on the right. At 640x480 Nightdrive is right. Picture: `pictures/round-13-boxes-one-screen.png`, this update above, 0.40.0 below.

Cause: `label()` in `hub.rs` never makes a box wider than `p.stage.w - 12`, which is less than the words need there.

### 7. In Comic on a tall phone (1080x2400), the name below an open folder has no box (low)
It lies on the edge of the drawing.

## From BUGS-45.md
| | Now |
| --- | --- |
| A1. Stargazing hides the face | Fixed, the face looks at us |
| A2. Names of poses are cut | Fixed, "Surprised" and "Stargazing" fit |
| A3. Down leads to Start over | Fixed |
| A4. Three small lines without a box | Fixed in 0.40.0 |
