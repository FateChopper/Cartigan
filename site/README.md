# The Cartigan website

The page is `index.html` at the top of the repository, and this folder holds everything it loads. Its code is Rust, compiled to WebAssembly. Serve the repository with any web server. GitHub Pages serves it from `main`.

The screens under "Go on, open a folder." run the real app, compiled to WebAssembly, with twelve real games. It is version 0.40.0 (branch `claude/project-thread-0drwl5`, commit f5114cb). `preview.patch` fits that source and holds the changes that the page needs: the games and their facts, their pictures, starting over, changing the theme, and the name of what is chosen.

To build the app again:

```sh
git apply site/preview.patch
rust/cartigan-web/build.sh
cp rust/target/web/pkg/* site/app/
```

Don't run `wasm-opt --all-features` on the result: browsers refuse the file it makes.

- `rust/` holds the code of the page and of the progress page. `rust/build.sh` writes it to `page/` and `../progress/page/`. It needs Rust with the target `wasm32-unknown-unknown` and `wasm-bindgen`. `cargo test` checks the parts that need no browser.
  - `page.rs` runs the page, `live.rs` the live app, `clips.rs` the recordings. `TOUR` is what the app plays until someone takes over.
  - `folders.rs` draws the 3D folders at the top and under "And in the other folders".
  - `swing.rs` holds how those folders answer the pointer and a click, and how they part on the way down the page. Its tests check that nothing jumps from one frame to the next.
  - `land.rs` moves the landscapes in view. The still picture stays when the browser has no graphics chip or is too slow. Add `?land` to the address to force it.
  - `pace.rs` keeps up with the screen. Nothing on the page has a frame rate of its own. It draws whenever the browser offers a frame, which is as often as the screen refreshes. When that takes too long, it draws fewer pixels. Add `?fps` to the address to see the rate.
  - `solid.vert` and `solid.frag` use the formulas of three.js (MIT, see `rust/THREE-LICENSE`).
- `main.js` only loads that code, because a browser can't start WebAssembly without a little JavaScript.
- `games/` holds the covers and stills of those games, and `games.rs` loads them. They come from the libretro thumbnails and belong to the games' owners. `SAMPLES` and `FACTS` in the patch have the titles, dates, makers and descriptions in the same order.
- `worlds/` holds stills of the landscapes, folders and blocks. `node tools/stills.js` draws them again with the same Rust code. The ones that end in `-dark` and `-black` are the landscapes at night, for the themes Dark and AMOLED. The page only loads them in those themes. `NIGHTS` and `Air` in `land.rs` hold their light.
- `phone/` holds what phones and tablets load instead: still landscapes, small recordings and small pictures. The `lite` class on the page turns this on.
- `clips/` holds recordings of the app, 60 frames a second.
- `check.js` tries every control and screen size in Chromium. It needs Playwright.

The font is Nunito, under the SIL Open Font License in `../FONT-LICENSE.txt`.

The download buttons point at files in `downloads/`. Change them in `index.html` for every new build or trailer.

The number after `?v=` makes browsers fetch new files. For every update, raise it in `index.html`, `main.js` and `progress/index.html`.

## Progress page

`progress/log.json` drives `progress/index.html`. For a new build, add it first under `revisions`, add its pictures as `progress/<version>top.webp` (1280 px wide) and `progress/<version>lower.webp` (930 px wide), add what changed under `changes`, and update the state of each checklist item (`Built`, `Part`, `Open`, or `R370` for checks that belong to the older app). The version also stands in `progress/index.html`: the headline, both pictures, the download with its checksum, and the sidebar.

`progress/r370/` is the page as it was for R370, with its own log and script.
