# For 0.42.0 with the RetroArch fix (review-18, tree 24313eff), 30 Dec 2026 (Sam)

**No bug holds it.** All of them are small and can wait for the next update.

### 1. An old RetroArch that can't open files still stays black, and the hint names the wrong reason (low to medium)
A RetroArch without the right to open files, like the one from the Play Store, gets a link now. Only 1.22 and newer can read links. An older one stays black as before, and Cartigan then says that it may need a core. What helps is updating RetroArch.
**Repeat:** a RetroArch below 1.22 without "All files access", start a game, press Home within a minute. Found with stand-ins and in the source (`RetroArch.files` doesn't look at the version).
**Better:** say "Update RetroArch to 1.22 or newer" there.

### 2. The hint doesn't come for a game that was already tried often (low)
"Stayed black?" is left out once a game has two minutes of play time, and time in front of a black screen counts too. Whoever tried the same game several times may not see it. Another game shows it.
**Repeat:** a game with two minutes or more, start it, press Home after 15 seconds: no hint.

### 3. The message about a missing core goes after 4 seconds (low)
It names a core and the way to it in RetroArch, which is much to remember. The other message stays for 8 seconds. It comes again at the next try.

### 4. In Comic on a square screen, a line has no box (very low, older)
At 720x720, while a game waits, "Android can close a paused game when memory runs low..." lies on the yellow drawing. It can be read, but not well. Not from this fix.

### 5. Leaving RetroArch 1.22 at once starts the game again (very low)
Whoever goes back within 2.5 seconds, but not with Home, gets the game once more. Emma knows it and left it.

### 6. In the first three starts, the tip about Network Commands also comes first after each sleep (very low)
Emma left it on purpose, and it ends with the third start.

## From the earlier versions of this list
| | Now |
| --- | --- |
| Review-14 couldn't be built for Android: two native functions called `look` | Fixed. **I had missed it**, the original project found it |
| Terminal had no background: `roll` was there twice in its drawing code | Fixed. **I had missed it in review-14.** It was never public |
| "Start again" on Home is hard to see in Nightdrive | Fixed |
| Grey words on light wallpapers | Fixed, 4.7 or better |
| Mirror image gone after the screens change places | Fixed |
| In Symbols, names of folders lie on a star or a disc | Fixed |

## From BUGS-48.md
| | Now |
| --- | --- |
| 1. The drawn map forgets your way | Fixed |
| 2. The tip comes too often | Fixed |
| 3. Unmute jumps to very loud | Fixed |
| 4. "Triforce" is cut | Fixed |
| 5. If Android answers late, one press counts twice | As it was. Only a handheld can show whether it happens |
| 6. Boxes too small on one screen | Fixed |
| 7. No box in Comic on a tall phone | Fixed |
