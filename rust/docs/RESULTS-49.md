# Test results for 0.42.0, the update after 0.41.0: Sam, 30 Dec 2026

Twelve new wallpapers over both screens that answer to a finger, and fixes for the faults of numbers 48 and 49.

**It passes. Nothing holds it.** Terminal has its falling letters again, "Start again" has its box, and the Android part builds.

**A correction:** I wrote that review-13 and review-14 could be built. For Android they couldn't, because two native functions had the same name, `look`. I had never built the Rust part for Android. I do that now. I had also passed review-14 with Terminal's background gone, because I drew the big themes only in part. Every look goes through the real drawing code from now on (`tools/every-wallpaper.rs`).

Tested: `review-17/on-0.41.0.patch` (checksum e9ec96e7...) on commit **ca72cf70c0c0d6ba4ccd3627d6ba907846eaa81b**, the source of 0.41.0. It gives tree **bf39096c233fc506d55542f2c4506f2a977f5606**, as Emma's note says. I changed nothing in it. It also fits on 84d9d019, the newest commit of claude/project-thread-6ovkhf at 09:05 UTC. **The build number has to be above 48.**

What was tested on which version: wallpapers with fingers, settings, backups and the drawing work on review-14. Grey words, changing the screens, Symbols and the release build for Android on review-15. Every look, the Android build, all code tests, all scenes and the two mended faults on **review-17**, which differs from review-15 in four files.

The public text is `RELEASE-NOTES-49.md`.

## The build for Android
| Check | Result |
| --- | --- |
| Library for 64-bit ARM, debug | **Builds and links** (review-17). Review-14, built the same way, stops with "symbol `Java_dev_thor_cartigan_Native_look` is already defined" |
| Library for 64-bit ARM, release, as it is published | **Builds and links** (review-15), 28.9 MB. All 92 names are in it |
| Native names, by my own script (`tools/native-names.py`) | 92 in Java, 92 in Rust, none twice, none missing. Arguments and results match, and all 92 are in the finished library |
| What the library asks Android for | 97 functions, all from Android or its usual build tools |
| The new test `no_shader_has_a_name_twice` | Passes. With the old name back, my own tool refuses Terminal on every screen |
| The new test `natives.rs` | Passes here and fails on review-14. It also fails when I rename one in Rust or take one out of Java |

This computer has no Android tools, so I linked against empty stand-ins for Android's own libraries. **Packing, signing and starting the app stay with the project that publishes it.**

## Code
| Check | Result |
| --- | --- |
| Code tests | 786 pass, 0 fail, 3 left out, as Emma says |
| Scenes | 166, 0 wrong |
| fmt | Clean. **clippy, cargo deny, gitleaks and semgrep not run by me** |
| Java | Compiles against Android 16's classes. The four checks that come with it pass |
| My own tests | 23, all pass (`tools/sam49-tests.rs`) |

## Changed since review-14
| | Now |
| --- | --- |
| Grey words on light wallpapers (1) | **Fixed.** In the menu 4.7 on Waves, 5.1 or better on the other eleven. In all 12 colors for the light look on Waves: 4.7 or better |
| Mirror image after the screens change places (3) | **Fixed.** Waves is exactly like a fresh start, from the second picture on. I also changed the screens at 20 moments while a folder opens or closes, the next one comes or a game goes in: at the end both screens are always right |
| Symbols on one screen (4) | **Fixed.** Watched for 84 seconds at 1080x2400, 640x480 and 1920x1080, light and dark: nothing comes behind the small folders and their names. Beside the large folder things still take turns |
| Every look, with the real drawing code | **All right.** The 12 wallpapers in light, dark and black, and the 7 big themes, on two screens and on one in two shapes, on Home, in the menu and in a folder, with a finger on them, one look after another: about 5,000 pictures, none refused, and no background is plain. Review-15 failed here with Terminal |
| Comic on a tall phone (7 of number 48) | **Fixed.** The second name has its box. Papercraft has none and is easy to read. As a shelf and as one large game |
| "Start again" and "Resume" below the large folder | **Fixed** with the layout Carousel too. Looked at in all seven big themes at 1080x2400. In Nightdrive the contrast is 5.8 now. Papercraft has no box and is easy to read |

## The five faults of number 48
| Fault | Now |
| --- | --- |
| 1. A drawn map forgets your way | **Fixed.** It stays through two sleeps and two visits to Home, also with a map in two parts. After eject and a new start it begins empty, with another game in between or not |
| 2. The tip comes too often | **Fixed.** First card at three starts, counted over seven starts and saved. After that it doesn't come first any more. Emma's own test shows once for each start, and not again after sleep. One remark in BUGS-49.md, 1 |
| 3. Unmute jumps to very loud | **Fixed.** After going down by hand it comes back at 3 of 15, in Cartigan, over other apps and when another app turned it down. Muted at 14 and back is still 14, also when Android answers up to 0.8 seconds late |
| 4. "Triforce" is cut | **Fixed**, whole at 1240x1080 |
| 6. Boxes too small on one screen | **Fixed** in Nightdrive and Comic at 720x720 and 640x480 |
| 7. No box in Comic on a tall phone | **Fixed** with review-15 |

## Wallpapers
| | Result |
| --- | --- |
| Look | All 12 drawn in light, dark and black on two screens, and each on one screen at 1920x1080, 1080x2400, 720x720 and 640x480. The lower screen goes on where the upper one ends. Nothing cut off or empty |
| Fingers | Filmed on the lower screen for all 12, and on the upper one for four. Each answers in its own way, and the wave is gone after 2.4 seconds |
| Fast through the folders | Four folders in a fifth of a second, all 12 filmed: everything glides along and comes to rest without a jump. 4,000 steps in a row do no harm |
| Everything at once | 9,600 random steps: fingers on both screens, folders, 15 wallpapers, three themes, sizes, one screen and two, swapped screens. No fault, every value is sound, and it always comes to rest |
| Moving wallpaper off | No waves |
| Screens change places | Drawn with the real drawing code for all 12, light and dark: from the second picture on it is exactly what a fresh start shows (`tools/swap-screens.rs`). Waves too, since review-15 |
| Names of folders | Easy to read on all 12. On one screen nothing lies behind them in Symbols any more |

## Settings and backups
| From | Result |
| --- | --- |
| Review-13 (0.41.0) | 300 different ones: all entries kept, one new (`followTips`) |
| 0.40.0 and older | As before: 300 of 0.40.0, all 96 entries of 0.38.0, four older builds, 0.37.0 with a Steam account, and backups. All kept |

## Compared with review-13
| | Result |
| --- | --- |
| Work to draw a whole picture of Home, on this computer | Together about the same: upper screen 2% more, lower 3% more. Waves takes a tenth to a sixth less. **Planets takes a fifth more on the upper screen,** Balloons about a tenth more on both |
| Memory of the web version | 47 MB at the start (48 before) |
| Size of the web part | 26.2 MB (26.6 before) |
| Memory for pictures on the graphics chip | About 6 MB more for the lower screen in Hills, Blossom, Candy, Planets, Stars and Balloons, because it shows a sharp picture now. Worked out from their sizes, not measured |

## Not known
- **Any handheld, any browser, the app itself** (not packed or started), any real game.
- Whether Balloons and Planets stay smooth at 120 pictures a second on a small handheld.
- RockerTest, which runs Android's own code, can't run here. `Rocker.java` passes 3,059 checks with my stand-ins (`tools/volume-stand-in-49`).
