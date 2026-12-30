// Loads the page's code, which is Rust (see rust/), and hands it the live app. Change the number for new files.
import init, { start } from './page/page.js?v=42';
import * as app from './app/cartigan_web.js?v=42';

await init({ module_or_path: new URL('./page/page_bg.wasm?v=42', import.meta.url) });
start(app, new URL('.', import.meta.url).href, '39');
