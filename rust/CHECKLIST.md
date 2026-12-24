# Checklist against the progress page

The [progress page](https://fatechopper.github.io/Cartigan/progress/) has 153 items. 90 were checked for older builds and don't count for this one. This table follows the 63 that were still open, and says where the Rust build stands.

**Built** means the feature exists and automated tests, browser checks or a run on an Android emulator cover it. It still needs a try on the Thor. **Part** means some of it is there. **Open** means not started. Nothing here has been confirmed on a Thor yet.

| Item | State | In the Rust build |
| --- | --- | --- |
| Full library | Built | Reads the picked folders into one library and keeps the old one if a scan fails or finds nothing |
| Native recovery | Part | Redraws after losing its graphics context, and the inserted game survives Cartigan being killed. No recovery screen yet |
| Welcome tour | Part | Two-step setup on the empty case. No tour |
| Every menu | Built | Every menu works with buttons and touch, checked with random input |
| One logo | Part | New icon. No startup mark |
| One type system | Built | Two Barlow faces everywhere, other scripts from Android's fonts |
| Upper header | Built | Clock and battery, contrast checked in every theme |
| Status indicators | Built | Battery level, charging and time |
| Live wallpapers | Open | The display case replaces them for now |
| Screen savers | Open | |
| Fully 3D cartridges | Part | 3D cartridges, cards, discs and cases in the right proportions. No exact mold per system |
| Cocoon-inspired bottom-screen redesign | Built | The cartridge and disc grid |
| Handheld grid | Built | 3 to 6 per row |
| Smart folders | Part | Recent and favorites, all games, favorites and one group per system |
| Folder motion | Open | |
| Dock and shortcuts | Part | Tabs for Collection, Apps, Search and Settings |
| Browser | Open | Opens your own browser from the app drawer |
| Theme changes | Part | Three themes. No imports |
| Widgets | Open | |
| In-game companion | Part | Now Playing with time, volume, dim and eject |
| Slow rotation | Part | A slow sway that stops to save power. Full turns by stick or finger |
| Touch companion pages | Part | One page, and the first touch only wakes it |
| OLED behavior | Part | Dims to a faint clock that moves. No fully black mode |
| Dual-screen games | Built | DS, 3DS and Wii U games get both screens |
| Docked landscape | Open | |
| Thor controls | Built | Buttons, D-pad, sticks and touch. Needs the real buttons |
| AYN and Quick | Open | |
| Keyboard | Part | A hardware keyboard works, and search has its own keys |
| Volume rocker | Open | Android handles it |
| Boot and launch | Built | Starts from the saved library, checks every game before it launches, and brings a paused one back. Tried with a stand-in emulator only |
| Music, sound effects and haptics | Part | Sounds and vibration. No music, as chosen |
| DSP | Open | |
| Sleep and lighting | Open | |
| File discovery | Built | Matches R370 on 42,000 of 42,000 generated cases |
| SD data | Part | Works across a card and internal storage. Removal not tried |
| Default players | Built | Automatic choice or your own per system |
| Peanuts Native | Part | Finds its files. Launching is not wired up |
| Settings → Games → Scrape | Open | Uses ES-DE's artwork |
| Accuracy and speed | Open | |
| Services and privacy | Built | No internet permission at all |
| Media and player lounges | Open | |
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
| Game notes during play | Open | |
| Black companion on the Thor | Open | |
| Peanuts on the Thor | Open | |
| Live artwork search | Open | |
| Manuals and achievements | Part | Reads PDF manuals from ES-DE. No achievements |
| Game-specific hardware settings | Open | |
| PC shortcuts and companion widgets | Open | |
| Private social features | Open | |
| Manual and touch on the Thor | Open | Needs the device |
| Input during play | Built | The lower screen never takes the controller. Needs the device |
