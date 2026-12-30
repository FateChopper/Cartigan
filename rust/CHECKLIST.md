# Checklist against the progress page

The [progress page](https://fatechopper.github.io/Cartigan/progress/) has 153 items. 90 were checked for older builds and don't count for this one. This table follows the 63 that were still open, and says where the Rust build stands.

**Built** means the feature exists and automated tests, browser checks or a run on an Android emulator cover it. It still needs a try on the Thor. **Part** means some of it is there. **Open** means not started. Nothing here has been confirmed on a Thor yet.

| Item | State | In the Rust build |
| --- | --- | --- |
| Full library | Built | Reads the picked folders into one library and keeps the old one if a scan fails or finds nothing |
| Native recovery | Built | Redraws after losing its graphics context, and the inserted game survives Cartigan being killed. Choices and notes can be saved to a file and brought back. After three failed starts a separate page offers another try, older or fresh choices, a new list of games, a report, and another Home app. Tried on simulated Android only |
| Issue reports | Built | Settings, System, Report an issue. A few choices and, if you like, a sentence. The upper screen shows all of the text, then GitHub opens with it filled in, and the player presses Submit there. It names the device, this version and where the code stopped, and never a game, a folder or a person (not tried on a handheld yet) |
| Welcome tour | Built | Two-step setup that looks for missing covers by itself, then a tour of six pages on both screens. It can be opened again from the settings |
| Every menu | Built | Every menu works with buttons and touch, checked with random input |
| One logo | Built | Costis picked the two screens as icon. Their halves click together while Cartigan starts, which any button skips and a setting turns off |
| One type system | Built | M PLUS Rounded 1c everywhere, other scripts from Android's fonts |
| Upper header | Built | The player's profile picture, the date, clock and battery, contrast checked in every theme |
| Status indicators | Built | Battery level, charging and time. When the charger goes in, light spreads from the plug (not seen on a Thor yet) |
| Live wallpapers | Built | Bubbles, Tiles, Hills, Ribbons, Stars, Candy, floating Symbols, a Dot grid and R370's waves, all moving, drawn at the screen's own size in three themes |
| Screen savers | Removed | Costis asked for it in December 2026. Left alone, both screens stay as they are, an older choice for it is ignored, and Android turns them off after its own time. The lower screen still dims during a game |
| Fully 3D cartridges | Built | Fourteen molds for the systems and one for apps, next to the measures of the real ones, with molded grain, seams, grips, name plates, screws, arrows and gold contacts, and discs with a mirror band and a read side of their own (120 Hz not measured on a Thor yet). The cover is printed to the edges of a label that lies in a recess. They go into a slot at the hinge |
| Cocoon-inspired bottom-screen redesign | Built | A HOME menu of 3D folders that stand on a plain floor, with their games looking out. Two other designs can be picked instead. Glossy bubbles, one large button that says what A does, and a menu page behind X. Every control works by touch and by buttons |
| Handheld grid | Built | The right stick steps from 1 by 1 to 5 by 5, for games, apps and folders. An open folder turns page by page to the side (not felt on a Thor yet). Folders can also open as a shelf, a list, by system or one game at a time |
| Smart folders | Built | All games, favorites, recent, media, Playing, Finished and Someday, your own shelves, one per system and all apps in categories. Name, color, front cover, music, sorting, layout and order can change |
| Folder motion | Built | Folders, pages and menus grow out of what was pressed and shrink back into it. Neighbors slide past while the title and buttons stand still. Two pages never show through each other |
| Dock and shortcuts | Built | Five glossy bubbles: a store button that opens any app the player picks, music, web, trophies and settings. The avatar is in Menu and in Settings, Home. The menu page has fifteen places and the actions for the page |
| Browser | Part | Like on a DS: the whole page above with a frame on it, and a sharp close-up of that part below, to drag, pinch and tap. Select changes to a touchpad, which also shows if the device can't do the close-up. Address, kept websites and Cartigan's keyboard are on the lower screen. The sticks move the pointer and the page. With one screen, or on a TV, the bar opens your own browser. The close-up, links, lists, text fields and videos still need a try on a real Thor |
| Theme changes | Built | Light, dark and black. Any of them in 12 other colors, wallpaper included and as easy to read, and light by day with a dark one at night. A theme store with ten themes in the usual design, seven that change letters, shapes, folders, wallpaper and layout too, and room for four of the player's own. The keyboard and the quick menu over a running game wear the theme too. Everything wears the theme under the light until A keeps it. Colors and wallpapers fade into each other. The player's own pictures as wallpaper, one for each screen, softened only as far as names need it. A whole look with its pictures goes into one file, and one from someone else can be opened and undone |
| Widgets | Built | A page on the lower screen for widgets of other apps, by touch. Android asks once before it lets Cartigan show them. An app that opens from one gets the lower screen |
| In-game companion | Built | The game floats in light of its own colors, with a rolling clock, cards about it, achievements as they unlock, sound, notes, the manual, dim and eject |
| Slow rotation | Built | Swings, turns all the way around, or stands still |
| Touch companion pages | Built | Notes and the manual open over Now Playing. The first touch only wakes a dark screen |
| OLED behavior | Built | Stays on, settles into the dark and drifts, or turns fully black |
| Devices with one screen | Built | One scene with everything on it, wide or upright, by touch and by buttons. Tried on a simulated phone only |
| Dual-screen games | Built | DS, 3DS and Wii U games get both screens |
| Other handhelds with two screens | Built | Finds the second screen by what Android says about it, not by the Thor's size, and tells which one is the lower one. Sizes for the Retroid Pocket Duo, AYANEO Pocket DS, Anbernic RG DS and RG DDS, and ONEXSUGAR Sugar 1. Drawn and tested on a computer only, no such handheld has run it |
| Choose the screen | Built | Upper, lower or both screens, for a system or a single game, at the end of its list of emulators. A game on the lower screen pauses after a tap on the upper one. Tried on simulated Android with a stand-in for the emulator, not on a Thor |
| PS Vita, Xbox and Xbox 360 | Built | Folders, covers and today's emulators for them. A Vita game is a `.psvita` file with its title ID, as in ES-DE. Tried on simulated Android with stand-ins, not with a real emulator |
| Docked landscape | Part | With a controller connected, a TV shows folders and games in one picture and the lower screen rests. A setting changes that. Never tried with a real TV |
| Thor controls | Built | Buttons, D-pad, sticks and touch. Needs the real buttons |
| AYN and Quick | Part | The AYN button opens a quick menu on top of any app or game, on whichever screen has the buttons, also after Android closed Cartigan. The player has to turn on an accessibility service for it. When another app plays music or a video, the menu shows it with its cover and can pause or skip it, once Cartigan may read notifications. That row was never tried on Android |
| Keyboard | Built | Keys on screen for search, notes and names. They sink, spring back and show their letter. A hardware keyboard types too. The same keyboard works in every app after the player turns it on, on the lower screen while an app on the upper one asks for text. Three suggestions finish or mend an English word, never in passwords or addresses, and nothing typed is kept |
| Volume rocker | Built | One volume for both screens. An animated bar on our own screens, a mixer for media, rings, notifications and alarms, and holding a key keeps going. The same bar stands on top of every other app and game once the player has turned on the service of the AYN button. Without it, Android's own slider stays there. Calls, alarms, cameras, a TV and apps that the player picks keep the buttons. Tried on simulated Android, not on a handheld |
| Boot and launch | Built | Starts from the saved library, checks every game before it launches, and brings a paused one back. Tried with a stand-in emulator only |
| Music, sound effects and haptics | Built | A vibration of its own for every sound, in three strengths (not felt on a Thor yet), soft chimes in the key of the music or R370's cartridge clicks, each in three versions, and six arranged tracks of two to three minutes that are made while they play (not heard on a Thor yet). The player also has songs of their own from a folder (MP3, FLAC, M4A, OGG, Opus, WAV) with their album covers, from the folder, the file or online, favorites, a playlist, shuffle, repeat and a sleep timer (own songs not tried on a Thor yet). Music plays while browsing, stops for games and can be turned off. Buttons on headphones and Bluetooth speakers play, pause and skip it (not tried on Android) |
| DSP | Part | An equalizer with ten bands, presets and up to 9 dB more for all sound, one for the speakers and one for headphones. Reads AutoEQ and Equalizer APO files for headphones. JamesDSP can take over as its own app, for reverb and more. It adds some lag, and its setup needs Shizuku or a computer once. Apps that go around Android's mixer are not changed |
| Sleep and lighting | Part | One brightness for both screens in every app, or a darker lower screen, the time until the screens turn off, sleep, time left, and what each game takes from the battery. The Thor's performance mode, its fan and the stick lights, on the Power page and in the quick menu over any app. High performance never runs with a quiet fan. Tried on simulated Android, not on a Thor |
| File discovery | Built | Matches R370 on 42,000 of 42,000 generated cases |
| SD data | Part | Up to four ROMs folders across a card and internal storage. A card that lists as empty never clears the collection. Games on a card that is out stay as ghosts, and are read again when it is back. Not tried with a real card |
| Default players | Built | Automatic choice or your own for each system and for a single game: any installed emulator, or RetroArch with exactly the core you pick from a list. The list follows ES-DE 3.5's of December 2026 |
| Peanuts Native | Built | Its prepared games are among the Switch games, and it can be chosen instead of Eden in Settings, Apps, or for one game. Written after its own instructions for launchers. Never tried with the real app |
| Settings → Games → Scrape | Built | Covers, genre, maker and year for games that lack them, from libretro, a PlayStation cover collection, GameTDB (large scans first), LaunchBox, ArcadeDB and Wikidata, all without an account. LaunchBox's 110 MB are only read on Wi-Fi. SteamGridDB joins in with your own key, but was never tried with a real one. ES-DE's artwork comes first and is never changed |
| Game → Story and pictures | Built | Description, facts, pictures and a video without sound, large on the upper screen, and on all of it with A. From ES-DE first, then LaunchBox, ArcadeDB, Wikipedia, IGDB, Steam, libretro and SteamGridDB. Pictures and the video also come out beside a game that rests. Not tried on a Thor |
| Accuracy and speed | Open | |
| Services and privacy | Built | Goes online for covers once after the very first scan, later only when you start a search, for album covers that your own music lacks (artist and album go to MusicBrainz, never on a metered network), and for a RetroAchievements account that you enter. Web.java lists every server. Your keys stay on the device and out of backups |
| Stamp book and levels | Built | Twelve stamps in bronze, silver and gold for playtime, different games, finished games and more, a level from them, and five frames for the profile picture (not tried on a Thor yet) |
| Media and player lounges | Part | A character like on the Wii with a maker (44 hairstyles, 20 outfits, 6 kinds of trousers, 10 pairs of shoes, 24 kinds of headwear), profile pictures with 32 poses, and an activity log with time per day and game. Its knit, denim, jersey, leather, hair and skin have surfaces of their own, and it throws soft shadows on itself. It breathes, blinks, answers a finger and the buttons, and notices games, achievements, the charger, messages, music and the time of day. No lounges |
| Other launchers | Part | Reads ES-DE, Pegasus files, and the pictures and videos that Batocera, RetroPie and Recalbox name in their lists. Never changes any of it |
| Ten core departments | Open | |
| Research and design review | Part | See INSPIRATIONS.md |
| Performance and quality | Part | Draws only when something changes. One light for everything, without ray tracing, as Costis asked. Speed on the Thor is unknown |
| Distribution | Part | Signed test build. No release |
| Final alpha and trailer | Open | |
| Handheld display rates | Part | Asks for each screen's fastest mode, at least 120 Hz, also when it is overclocked. Each screen is paced by itself, and Settings, Developer shows the frame rate and counts the frames of every loading animation, names the one that missed the most, and tells what a frame costs |
| Cartridge motion on the Thor | Open | Needs the device |
| Listening session | Open | Needs the device |
| Public release | Open | Needs your yes |
| Update verification | Part | Settings, System, Version looks for a newer build when you press it. The file has to be whole, newer and from the same maker, and Android asks before it installs. Every update keeps a copy of your choices from before it. Never tried on a Thor |
| Live update on the Thor | Open | |
| Game notes during play | Built | Written by touch while the game keeps the controller, and kept with the game |
| Black companion on the Thor | Open | |
| Peanuts on the Thor | Open | |
| Live artwork search | Built | Details, Change cover. Boxes, title screens and scenes to choose from |
| Manuals and achievements | Part | Reads PDF manuals from ES-DE, also during a game, and opens them where you left off. RetroAchievements points, latest games and unlocks, never tried with a real account |
| Game-specific hardware settings | Part | Each game can bring its own performance mode, chosen on its page. The Thor goes back to its own mode and fan on pause, eject, and after Android closed Cartigan during the game. A mode that the player picks during the game stays. Tried on simulated Android, not on a Thor |
| PC shortcuts and companion widgets | Part | Files for Steam, Epic, GOG and Amazon games start in GameNative, Steam ones also in GameHub Lite. Widgets have a page. Never tried with either app |
| Private social features | Part | Any app opens below a running game. Discord shows the running game through the Discord app, once turned on in Settings, Games. Tried with a stand-in for that app, not with the real one |
| Manual and touch on the Thor | Open | Needs the device |
| Input during play | Built | The lower screen never takes the controller. Needs the device |
| Notifications | Built | A list on the lower screen with counts on the menu. Needs Android's notification access. Contents stay in memory only |
| Uninstall apps | Built | From an app's options. Android asks before it removes anything |
