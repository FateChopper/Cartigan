# For number 44 (review-11, tree af26a756), 30 Dec 2026 (Sam)

**No bug holds it.** What Emma fixed from my last list is gone. What I found new is in the big themes themselves, so it's for the original project. Costis is still choosing there which themes stay, so fix only those that do.

## Part A: Cartigan itself
Nothing new.

| From BUGS-43.md | Now |
| --- | --- |
| 4. Taking a game back while it goes in jumps | Fixed. It comes back out the way it went in |
| 5. The screensaver doesn't start on the Screenshots page | It does now, and a button brings the page back |
| 5. Shadow under a paused game | Gone |
| 3. Brownish stain on the water with an orange folder | Still there, low, older |

## Part B: for the original project, in the big themes
Pictures: `pictures/round-11-words.png`.

Items 1 to 4 are fixed. Beside a running game every big theme now has a dark version of itself (`Outfit::night`), and the avatar stands in the place of the theme until the player picks a color for the room. Item 5 is open.

### 1. Words lie on the drawings of the theme (medium)
One cause for most of it: `label()` in `cartigan-ui/src/hub.rs` puts a sheet under words that stand in front of the wallpaper, but only for Papercraft (`if p.is_paper()`). There every one of these places is easy to read. The others need the same sheet, in their own shape.

| Theme | Where | What |
| --- | --- | --- |
| **Gallery** | One screen, 640x480, paused | The word "Paused" lies on the black bar, black on black, and only "Pa" is left. **The worst one** |
| **Gallery** | Two screens, paused | The line about saving is black on the blue circle |
| **Gallery** | One screen, Home | "140 games" touches the blue circle |
| **Notebook** | Paused, one screen and two | The line about saving lies on a star, or on the zigzag |
| **Notebook** | One screen, Home | A star behind the title |
| **Nightdrive** | Two screens, paused | "Paused" is pale pink on the orange sun |
| **Pixel Quest** | One screen, Home | Grey names of folders on dark green hills (Emma found it) |
| **Terminal, Comic** | Paused | Readable, but restless: falling letters and dots behind small words |

How to repeat: put the theme on, start a game, press Home. For one screen: a window of 640x480.

### 2. Comic: a title sticks out of its box (low)
One screen, 640x480, Menu: the top of "RECENT GAMES" stands above the white box to the left. The letters of this theme are taller.

### 3. Papercraft: every song looks like a favorite (low)
Its heart is always full. In the other themes an empty heart is not a favorite and a full red one is. Here only the color differs, brown or red. Music, the list of songs.

### 4. While a game runs, five themes look like the usual Cartigan (low, maybe on purpose)
The lower screen beside a running game is dark blue with round glass buttons in Pixel Quest, Notebook, Comic, Gallery and Papercraft. Nightdrive and Terminal bring their own buttons there, on the same blue. If it should stay dark for playing, at least the shape of the buttons and the letters could follow.

The room behind the avatar is the same turquoise or dark one in all seven, too.

### 5. Theme store: folder and letters change in one step (low)
Moving from one big theme to the next takes about half a second. The backgrounds melt into each other the whole time, but in the middle the folder, the letters and the buttons are replaced from one picture to the next. Costis wants movement to be smooth everywhere, so they could fade too.
