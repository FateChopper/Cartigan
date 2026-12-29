// Loads the page's code, which is Rust (see rust/), and hands it the live app. Change the number for new files.
import init, { start } from './page/page.js?v=41';
import * as app from './app/cartigan_web.js?v=41';

await init({ module_or_path: new URL('./page/page_bg.wasm?v=41', import.meta.url) });
start(app, new URL('.', import.meta.url).href, '39');
