# The Cartigan website

A plain page with no build step. The page is `index.html` at the top of the repository, and this folder holds everything it loads. Serve the repository with any web server. GitHub Pages serves it from `main`.

The screens under "Go on, open a folder." run the real app, compiled to WebAssembly, with twelve real games. Since 29 December 2026 that is a version after 0.31.0, with a new look for the chosen folder and without the screen saver. Its source isn’t on GitHub yet and there is no APK of it. `preview.patch` fits the source of 0.31.0 (branch `claude/project-thread-6ovkhf`, commit a847195) and holds the changes that the page needs: the games and their facts, their pictures, starting over, changing the theme, and the name of what is chosen.

To build the app of 0.31.0 again:

```sh
git apply site/preview.patch
rust/cartigan-web/build.sh
cp rust/target/web/pkg/* site/app/
```

Don't run `wasm-opt --all-features` on the result: browsers refuse the file it makes.

- `main.js` runs the page: the live app, the recordings and the movement. `TOUR` is what the app plays until someone takes over.
- `games/` holds the covers and stills of those games, and `games.js` loads them. They come from the libretro thumbnails and belong to the games' owners. `SAMPLES` and `FACTS` in the patch have the titles, dates, makers and descriptions in the same order.
- `folders.js` draws the 3D folders with three.js (MIT, see `three/LICENSE`).
- `worlds/` holds the tile landscapes. `node tools/backdrops.js` draws them again.
- `worlds.js` builds those landscapes, and `land.js` moves the one in view. The still picture stays when the browser has no graphics chip or is too slow. Add `?land` to the address to force it.
- `phone/` holds what phones and tablets load instead: still landscapes, small recordings and small pictures. The `lite` class on the page turns this on.
- `clips/` holds recordings of the app, 60 frames a second.
- `check.js` tries every control and screen size in Chromium. It needs Playwright.

The font is Nunito, under the SIL Open Font License in `../FONT-LICENSE.txt`.

The download buttons point at files in `downloads/`. Change them in `index.html` for every new build or trailer.

## Progress page

`progress/log.json` drives `progress/index.html`. For a new build, add it first under `revisions`, add its pictures as `progress/<version>top.webp` (1280 px wide) and `progress/<version>lower.webp` (930 px wide), add what changed under `changes`, and update the state of each checklist item (`Built`, `Part`, `Open`, or `R370` for checks that belong to the older app). The version also stands in `progress/index.html`: the headline, both pictures, the download with its checksum, the sidebar and the `?v=` of `progress.js`.

`progress/r370/` is the page as it was for R370, with its own log and script.
