# Test results for the update after 0.40.0: Sam, 30 Dec 2026

New avatars, live lower screen for more than 200 games, softer folders, and one volume slider in every app, all together for the first time.

**It passes, and it can be built.** Nothing I found holds it. Worth mending soon: some drawn maps forget your way when the handheld sleeps, and the advice about the live page comes too often (BUGS-48.md, 1 and 2).

Tested: `review-13/on-f5114cb.patch` on commit **f5114cbb1f15cca64b7d5f110a9ba9db44da111e** of claude/project-thread-0drwl5, the code of the public 0.40.0. It gives tree **59d2af973c0eea4747c9188e3a33e9cbe8c3b91a**, as Emma's note says, and the checksum matches (aa9c25eb...). I changed nothing in it. Compared with f5114cb as it is, built here as well. At 07:00 UTC on 30 Dec f5114cb was still the newest commit there. **The build number has to be above 47.**

The public text is `RELEASE-NOTES-48.md`.

## Code
| Check | Result |
| --- | --- |
| Code tests | 780 pass, 0 fail, two that are normally left out included. One more needs lists from another project and can't run here |
| Scenes | 166, 0 wrong. 0.40.0 has 164, 0 wrong |
| `checkUploads` | Passes in Node with a stand-in for the browser |
| fmt | Clean. **clippy, cargo deny, gitleaks and semgrep not run by me**, Emma ran them on this version |
| Java | Compiles against Android 16's classes. The four checks that come with it pass |
| My own tests | 16, all pass (`tools/sam48-tests.rs`) |

## Live games, with a made-up RetroArch
| | Result |
| --- | --- |
| All 217 entries one after another, in one session | Each is recognized, started, answered 14 times with numbers of eight kinds (empty, random, small, cut off), then ejected. In between: games without a page, sleep, touches, other themes and sizes. Nothing broke, and listening ended after each one |
| Numbers that make no sense | Hardly ever show a page: 67 of 2,534 answers. The usual card stays |
| Number of games | 217 entries, Pokémon Red and Blue in five languages among them, so 209 games. "More than 200" is right |
| Pages | Nine kinds in 640x480, 1240x1080 and 1920x1080, in light, dark and black, and four kinds in all seven big themes. Only "Triforce" is cut (BUGS-48.md, 4) |
| Places in memory | For six well-known games they are the ones I know. **I didn't check the others** |
| Drawn maps after sleep or Home | **Forgotten** (1) |
| "See your game live here" | **Comes too often** (2, with what I would change) |

## Volume
| | Result |
| --- | --- |
| In Cartigan, one screen and two, four looks | Held from one end to the other in 0.9 to 1.2 seconds, stays at both ends, mute comes back as loud as before |
| Over other apps | `Rocker.java` itself, with stand-ins for Android's parts (`tools/volume-stand-in`): 3,054 checks. One step for each press, both ends, held, muted, both buttons at once, 3,000 random rounds. A hold ends when the screens go off or the helper is turned off, as Emma mended it |
| Who gets the buttons | Calls, alarms, the camera, a TV, an app with "Left to the app" and "Only in Cartigan": Android or the app, as it should be |
| Refused by Android | Android's own slider asks, once for each press |
| Mute after going down to nothing by hand | **Jumps back to the old, loud volume** (3) |

## Folders
| | Result |
| --- | --- |
| Look | Drawn as HOME menu, Carousel and All in one, small and large, in light, dark and black, on two screens and four shapes of one screen. No dish, ring or stage. The big themes keep their own folders |
| Backgrounds | All 12, each in light, dark and black: the large folder stands out on every one, and its color stays clean |
| Opening, closing, turning back halfway and three times quickly | Filmed with 30 pictures a second beside 0.40.0: no jump, and the same movement as before |

## Avatars
| | Result |
| --- | --- |
| Faults 1 to 3 of number 45 | All fixed |
| 400 avatars of number 44 and 300 of 0.40.0 | Every choice is kept, three new ones are filled in |
| Undo, quick presses | As in number 45: always back to the first look, and quick presses choose the same as slow ones |

## Settings and backups
| From | Result |
| --- | --- |
| 0.38.0 | All 96 entries are kept, as settings and as a backup |
| 0.40.0 | 300 different ones, with every big theme, Deep rest, the speaker fix and quick resume on and off: all entries are kept. New are only the live page, the volume slider and the apps that keep the buttons |
| Four older builds, and 0.37.0 with a Steam account | As before |

## Compared with 0.40.0
| | Result |
| --- | --- |
| Seven pages without a folder, in the usual look | The same, but for the small avatar in the status bar |
| Memory of the web version | 48 MB at the start (44 before), 60 with 139 games (52 before). No growth while idle |
| Size of the web version | 6.2 MB more, mostly from the avatars |

## Not known
- **Any handheld, any browser, the app itself** (not built), any real game, how anything sounds.
- **The volume slider on a device:** whether Android's slider really stays away, and whether every brand sends the buttons.
- RockerTest, which runs Android's own code, needs parts from Google's server that this computer can't reach.
- Whether folders open smoothly the first time on a handheld. Their drawing is longer now.
