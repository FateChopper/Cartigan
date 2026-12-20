// Render the actual paired launcher scenes with Python Playwright and Chromium.
const {execFileSync}=require('node:child_process');
const path=require('node:path');
const root=path.resolve(__dirname,'..');
execFileSync(process.env.PYTHON||'python3',['tests/visual.py'],{cwd:root,stdio:'inherit'});
console.log('Paired screenshots saved in',path.join(root,'evidence','screens'));
