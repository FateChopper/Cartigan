// Compile standalone classic scripts in a throwaway Android staging directory.
// Keep the original scripts, CSP, relative URLs and script execution order intact.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const {transformSync} = require('esbuild');
const folder = fs.realpathSync(process.argv[2]);
if (folder === fs.realpathSync(path.join(__dirname, '../app/src/main/assets'))) {
  throw new Error('Stage a copy before preparing Android assets.');
}
const shim = fs.readFileSync(path.join(__dirname, 'webview-runtime.js'), 'utf8');
for (const name of fs.readdirSync(folder).filter(name => name.endsWith('.js'))) {
  const file = path.join(folder, name);
  // Both documents synchronously load mint.js first.
  const source = (name === 'mint.js' ? shim + '\n' : '') + fs.readFileSync(file, 'utf8');
  const result = transformSync(source, {sourcefile:name, target:'chrome74', charset:'utf8'});
  fs.writeFileSync(file, result.code);
}

// Local WebView requests cross the Java boundary. Load a stylesheet and a
// classic script per display, preserving the exact order of the source tags.
const consumed = new Set();
for (const name of ['index', 'stage']) {
  const page = path.join(folder, name + '.html');
  let html = fs.readFileSync(page, 'utf8');
  for (const [ext, pattern] of [
    ['css', /<link rel="stylesheet" href="([a-z]+\.css)">/g],
    ['js', /<script src="([a-z]+\.js)"><\/script>/g]
  ]) {
    const parts = [];
    const target = name + 'bundle.' + ext;
    html = html.replace(pattern, (tag, file) => {
      const input = path.join(folder, file);
      consumed.add(input);
      parts.push(fs.readFileSync(input, 'utf8'));
      return parts.length === 1 ? tag.replace(file, target) : '';
    });
    if (!parts.length) throw Error('No ' + ext + ' for ' + page);
    const content = parts.join(ext === 'js' ? '\n;\n' : '\n');
    fs.writeFileSync(path.join(folder, target), content);
  }
  fs.writeFileSync(page, html);
}
for (const file of consumed) fs.unlinkSync(file);
