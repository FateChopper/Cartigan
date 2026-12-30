# The console themes: state and what is left

Costis asked on 2026-12-30: "better tehemes based on consoles", "themes can also play around with ui
positioning", "Some examples are psvita,ps3, xbox, nintendo switch, wii and wiiu and much more".
After the first pictures: "better but still needs refinement", "the themes need better assetts",
"throughout".

No logos, fonts, sounds or artwork of console makers. Names and drawings are Cartigan's own. The seven
older big themes stay until Costis drops one. Nobody may lose the theme they have by updating.

## Where things are

| What | File |
| --- | --- |
| Colors, shapes, places and pages of all six | `cartigan-ui/src/console.rs` (`Plan`, `theme`, `night`, `plate`, `folder`, `home`, `page`, `steps_aside`, `crowd`) |
| Backgrounds | `cartigan-gl/places/{stripes,silk,core,swirl,slate,ground}.glsl`, listed in `cartigan-gl/src/places.rs` |
| Signs of the systems, the same in every theme | `cartigan-ui/src/skin_data.rs`, chosen in `emblem()` in `home.rs` |
| Large folder and cartridges | `cartigan-ui/src/stage.rs`; their covering per theme in `outfit.rs` (`folder_back`, `folder_front`) and `console::folder` |
| Letters | `cartigan-ui/fonts/themes/`, `text.rs`; credits in `OFL.txt` there |
| Sounds | `Kit::of` in `cartigan-ui/src/audio/foley.rs` |
| Keyboard and quick menu | `cartigan-android/java/dev/thor/cartigan/Look.java` (`plate`), `cartigan-ui/src/over.rs` |
| Store | `cartigan-ui/src/looks.rs`; its small pictures in `console::sample` |

## Each theme, and its weakest artwork

| Theme, `Outfit`, background | Idea | Weakest today |
| --- | --- | --- |
| Channels, `Channel`, Stripes (Wii) | Wall of 4 by 3 channels, a bar with two round keys and a clock | Channels are pale gradients with small covers, not scenes of their own. The clock's segments are thin. The upper screen is one empty frame that the folder hangs out of. |
| Crossbar, `Crossbar`, Silk (PS3) | Row of signs, crossed by a list; the folder moves aside above | Signs are flat gray shapes without depth or light. The gray folder doesn't match the silk. Rows are bare. |
| Blades, `Blades`, Core (Xbox 360) | Upright blades, a green core | Blades are flat gradients whose bent edges look like brackets, without metal or shine. The upper screen is only rings and lines. |
| Drops, `Drops`, Swirl (PS Vita) | Staggered bubbles on colored waves | Bubbles all have the same white sign and glass. No page or scene of its own per system. The folder is a plain rounded box. |
| Side Rails, `Rails`, Slate (Switch) | One row of large squares, two rails above | The ground is an empty gray. Squares are one color with covers. The rails are flat and closest to a real product, so give them a shape of Cartigan's own. |
| Town Square, `Square`, Ground (Wii U) | 5 by 3 tiles, others stand around above | Tiles are white with a flat sign. The small crowd is hardly alive. Floor and sky are plain. |

In all six the signs of the systems, the round buttons and the cartridges are the same drawings, only in
other colors. That is most of what "better assets throughout" asks for: a set of signs, a folder and a
tile per theme.

## Also open

- On a single screen (640x480, 1920x1080, 1080x2400) the frame of Channels and the rails of Side Rails
  lie behind the words and the row of folders, because these backgrounds were drawn for the Thor.
- Nobody has listened to the sounds. The tests only check that they are short, clean and as loud as others.
- Not built as an Android app and not tried on a Thor. Keyboard and quick menu were only drawn on a computer.
- The last game's own folder, folders of apps, 900 games and long names weren't looked at in the new pages.
- `docs/BUGS-44.md`, item 5.
