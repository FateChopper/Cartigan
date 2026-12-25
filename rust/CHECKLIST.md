# Checklist against the progress page

The [progress page](https://fatechopper.github.io/Cartigan/progress/) has 153 items. 90 were checked for older builds and don't count for this one. This table follows the 63 that were still open, and says where the Rust build stands.

**Built** means the feature exists and automated tests, browser checks or a run on an Android emulator cover it. It still needs a try on the Thor. **Part** means some of it is there. **Open** means not started. Nothing here has been confirmed on a Thor yet.

| Item | State | In the Rust build |
| --- | --- | --- |
| Full library | Built | Reads the picked folders into one library and keeps the old one if a scan fails or finds nothing |
| Native recovery | Part | Redraws after losing its graphics context, and the inserted game survives Cartigan being killed. Choices and notes can be saved to a file and brought back. No recovery screen yet |
| Welcome tour | Part | Two-step setup on the first page. No tour |
| Every menu | Built | Every menu works with buttons and touch, checked with random input |
| One logo | Part | New icon. No startup mark |
| One type system | Built | Nunito everywhere, like R370, other scripts from Android's fonts |
| Upper header | Built | Clock and battery, contrast checked in every theme |
| Status indicators | Built | Battery level, charging and time |
| Live wallpapers | Part | R370's waves and bubbles, moving, in three themes. No other wallpapers yet |
| Screen savers | Built | After 1, 3 or 10 minutes the upper screen shows one game after another and the lower one goes black. Or off |
| Fully 3D cartridges | Built | R370's own cartridges: a standard one, GBA, DS and Switch, and a disc. They go into a slot at the hinge |
| Cocoon-inspired bottom-screen redesign | Built | R370's folders and game tiles |
| Handheld grid | Built | 3 to 6 per row. Folders can also open as a shelf, a list, by system or one game at a time |
| Smart folders | Built | All games, favorites, recent, media, your own shelves, one per system and all apps. Name, color, front cover, music, sorting, layout and order can change |
| Folder motion | Built | Folders open into their games and close again, on both screens at once |
| Dock and shortcuts | Built | R370's bar, with the character maker, the music room and achievements |
| Browser | Open | Opens your own browser from the bar |
| Theme changes | Part | Light, dark and black. No imports |
| Widgets | Open | |
| In-game companion | Built | Now Playing with time, volume, notes, the manual, dim and eject |
| Slow rotation | Built | Swings, turns all the way around, or stands still |
| Touch companion pages | Built | Notes and the manual open over Now Playing. The first touch only wakes a dark screen |
| OLED behavior | Built | Stays on, dims to a faint clock that moves, or turns fully black |
| Dual-screen games | Built | DS, 3DS and Wii U games get both screens |
| Docked landscape | Open | |
| Thor controls | Built | Buttons, D-pad, sticks and touch. Needs the real buttons |
| AYN and Quick | Open | |
| Keyboard | Part | Keys on screen for search, notes and names, with signs. A hardware keyboard types too |
| Volume rocker | Open | Android handles it |
| Boot and launch | Built | Starts from the saved library, checks every game before it launches, and brings a paused one back. Tried with a stand-in emulator only |
| Music, sound effects and haptics | Built | Sounds and vibration. A music room with R370's covers and new music that is made while it plays. It starts only when asked, and stops for games |
| DSP | Open | |
| Sleep and lighting | Open | |
| File discovery | Built | Matches R370 on 42,000 of 42,000 generated cases |
| SD data | Part | Up to four ROMs folders across a card and internal storage. A card that lists as empty never clears the collection. Removal not tried |
| Default players | Built | Automatic choice or your own per system |
| Peanuts Native | Part | Finds its files. Launching is not wired up |
| Settings → Games → Scrape | Open | Uses ES-DE's artwork |
| Accuracy and speed | Open | |
| Services and privacy | Built | Goes online only for a RetroAchievements account that you enter, and only to retroachievements.org. The key stays on the device and out of backups |
| Media and player lounges | Part | A character like on the Wii with a maker, on the player passport with play time. No lounges |
| Other launchers | Part | Reads ES-DE |
| Ten core departments | Open | |
| Research and design review | Part | See INSPIRATIONS.md |
| Performance and quality | Part | Draws only when something changes. Speed on the Thor is unknown |
| Distribution | Part | Signed test build. No release |
| Final alpha and trailer | Open | |
| Handheld display rates | Part | Asks for 120 Hz, each screen paced by itself |
| Cartridge motion on the Thor | Open | Needs the device |
| Listening session | Open | Needs the device |
| Public release | Open | Needs your yes |
| Update verification | Open | |
| Live update on the Thor | Open | |
| Game notes during play | Built | Written by touch while the game keeps the controller, and kept with the game |
| Black companion on the Thor | Open | |
| Peanuts on the Thor | Open | |
| Live artwork search | Open | |
| Manuals and achievements | Part | Reads PDF manuals from ES-DE, also during a game, and opens them where you left off. RetroAchievements points, latest games and unlocks, never tried with a real account |
| Game-specific hardware settings | Open | |
| PC shortcuts and companion widgets | Open | |
| Private social features | Open | |
| Manual and touch on the Thor | Open | Needs the device |
| Input during play | Built | The lower screen never takes the controller. Needs the device |
