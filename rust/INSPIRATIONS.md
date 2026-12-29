# Inspirations

Every frontend and console named for Cartigan, what to learn from it, and where it stands here. The four consoles and launchers under First guide the core interaction. Koji and Kame guide the website and the feel of the player experience. Details and sources are in the [feature scout](https://claude.ai/artifact/U2GMoNANZcgyZkXSrjPAEN).

Take ideas, never code or artwork. Cartigan is MIT. Tandem, slot. and Boxshelf are GPL, and Thor Wayfinder forbids reuse.

**In** means it is in the Rust build and covered by tests. **Next** and **Later** are planned.

## How Cartigan should feel

- [Koji](https://koji.fyi/) and its [trailer](https://www.youtube.com/watch?v=Y7KuZrWpxt0) set the target for atmosphere, warm sound and expressive characters. On the website, show both displays together and let visitors try the feature they select. For the app, give different gestures their own short responses and keep sound, haptics and motion independently adjustable.
- [Kame](https://atzski.github.io/Kame/) and its [trailer](https://www.youtube.com/watch?v=Z5kGkYO2fxo) are the other lead website reference. A shelf that responds to the visitor is more useful than a long list of features. Make it clear whose collection this is and let the visitor leave a mark on it.
- [PocketPass](https://github.com/Hinoaaaaaf212/pocketpass-release) and Koji's Leaflet raise a question for Cartigan. What would make meeting someone change the next game you play? Our first experiment is Guestbook. A friend using the same handheld signs a game pick with an original character and a pose. Finding that game should take one action and leave the current cartridge in place. Nearby discovery and sharing are separate decisions.
- [Mivuu](https://www.youtube.com/watch?v=AAVl8FAbMpU) is a secondary reference. It carries less weight for visual design, sound and the website.

### The first visit

Keep the working handheld visible. Offer three starting points on that same console. Guestbook lets a visitor leave a pick, Library opens the collection, and Player lets them greet and customize the character. Offer touch and keyboard controls. Start the website quietly with an explicit sound switch. Keep the main download page and the experimental demo separate until the demo has passed review.

Test the full journey on a phone and a desktop. Choose a different game and a note, watch the guest respond above, save, then find the right game. Try the same flow muted and with reduced motion. The two screens should tell the story without narration. On a Thor, check frame pacing during a guest change and check sound timing through its own speakers before claiming parity with the reference.

## First

| Source | Idea | Cartigan's version | State |
| --- | --- | --- | --- |
| Nintendo 3DS | Touch below, look above | Folders and games below, the box or the game itself above, as in R370 | In |
| Nintendo 3DS | The top screen shows a 3D logo | The 3D box and cartridge above the waves | In |
| Nintendo 3DS | One to six rows, resized in one step | 3 to 6 per row in Settings, selection kept | In |
| Nintendo 3DS | Resize without opening a menu | A button shortcut and a pinch | Next |
| Nintendo 3DS | Home pauses the game | The cartridge stays in the console | In |
| Nintendo 3DS | Game Notes, Activity Log, folders, badges | Notes per game, a play ledger, storage cases, stickers | Next |
| Cocoon | A resumes, X closes | A resumes, holding A ejects | In |
| Cocoon | Play time to the second, paused outside the game | The same, and it survives Android closing Cartigan | In |
| Cocoon | Artwork grows across both screens | The cartridge travels from the upper screen down into the slot at the hinge | Next |
| Cocoon | About 400 MB in use, 250 MB during a game | Numbers to beat, measured on a Thor | Next |
| Cocoon | Drag-and-resize grid | The same, with undo and a lock | Later |
| ES-DE, Cocoon | A game opens on the screen you choose, per system or per game | The same, and the game pauses when you go back to Cartigan | In |
| iiSU | A curated home, not a dump of games | Favorites and recent games are folders of their own, right after all games | In |
| iiSU | Sound and nostalgia | Cartridge, case and disc sounds, no music | In |
| iiSU | Grid, XMB and carousel | Folders and a grid now. R370's other layouts come back next | Next |
| iiSU | Scheduled backups | The first start after every update keeps a copy of the choices, and one press in Settings brings it back or undoes that | In |
| Tandem | One job per screen, X swaps | One job per screen, swap in Settings | In |
| Tandem | Quick panel, volume for both screens | Quick controls in the bar, volume there and on the Now Playing panel | In |
| Tandem | Frame rate and judder monitor | Missed frames per screen, less 3D detail when needed | Next |
| Tandem | Press swaps, hold darkens | The Dim button, and it dims by itself | In |
| Tandem | Systems in an editable file | Launch rules and systems as data, mistakes explained | Next |
| Tandem | Random unplayed game | "Pull one for me": three cartridges you never started come up, X pulls three others | In |

## Handheld frontends

| Source | Idea | State |
| --- | --- | --- |
| slot. | Insert, hold to eject, make your own label | In. Labels print themselves, and a label editor comes next |
| Socket | A different insert for each console | Cartridge and disc now, a console for each system next |
| Boxshelf | Open the case, read the manual | In |
| Boxshelf, Jump | Museum, shelf, tower and foam case views | Later, if they fit the look |
| Jump | Several folders per console, duplicates merged | Later |
| ZNeko | Color, transparency and glitter per cartridge | Seven colors now, clear and glitter next |
| ZNeko | Multi-disc sets | Playlists group their discs, showing every disc comes next |
| Nori | Reads ES-DE, Skraper and Pegasus art as it is | In |
| Nori | Asks which screen a game needs | DS, 3DS and Wii U take both screens by themselves. In |
| RESET Collection | Second screen per game, guided setup | Later |
| ES-DE and Companion | The folder layout everyone uses | Read only, never changed. In |
| Daijishō | Fast on weak hardware, plain app drawer | App drawer is in |
| Beacon | Clean grid, quick setup | Two folders and done. In |
| Pegasus | Text metadata, video previews | Later |
| Konsoru | Guides that reopen where you left off | Next, with manuals |
| OnionOS | Flip through recent games | The last eight cartridges in a tray. Two presses swap the one in the console. In |
| Analogue 3D | Shell colors that match your own cartridges | Next |
| NeoStation | Survives a removed card | A failed scan keeps the old library. In |
| GammaOS Nano, WatermelonDS, EmuLnk, Emufii, Blip, Emu, Thor Wayfinder | See the scout | Later |

## Consoles and big screens

| Source | Idea | State |
| --- | --- | --- |
| DSi | One friendly row | Later |
| Wii, Wii U | Recent games first on wake | A folder for recent games. In |
| Switch, Switch 2 | Almost no menu, crisp clicks | In |
| PS5 | Artwork sets the mood | Later |
| PS3, PSP | Everything two moves away | L1 and R1 change folder. In. L2 and R2 by letter next |
| Xbox | Quick Resume | One game at a time now, several next |
| SteamOS | Settings saved per game | Later |
| Playnite Fullscreen | Playing, finished and someday | Later |

## For the next builds, read on December 25, 2026

Ideas only. Tandem, slot., Boxshelf and SleepManager are GPL, and Thor Wayfinder forbids reuse.

| Source | Idea | State |
| --- | --- | --- |
| 3DS | Activity Log | In, with a week chart and time per game |
| Wii, Switch | A profile picture on the home screen | In, with twelve poses |
| Thor Wayfinder | Quick panel with performance, fan, refresh rate and stick lights | Next, after a device report from the Thor |
| Thor Wayfinder | Volume and brightness per screen, keyboard and trackpad below | Part: brightness, and a darker lower screen |
| Thor Wayfinder | Speaker and headphone equalizer with AutoEQ files | In |
| Thor Wayfinder | Charging stops at 80 percent, lid guard | Next |
| SleepManager | Wi-Fi, Bluetooth and battery saver change in sleep and come back only if they were changed | Next |
| JamesDSP | Bass, room and convolution for all sound. Needs root or Shizuku, so Android's own effects come first | Next |
