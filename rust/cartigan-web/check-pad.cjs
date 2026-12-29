// Drive the real offline build with simulated controller buttons. Freeze the
// preview clock, leaving the browser's own scene-switch callbacks running.
'use strict';
const assert = require('node:assert/strict');
const {chromium} = require('playwright');
const path = require('node:path');
const {pathToFileURL} = require('node:url');

(async () => {
  const browser = await chromium.launch({args:['--use-angle=swiftshader','--enable-unsafe-swiftshader']});
  try {
    const baseURL = pathToFileURL(path.resolve(__dirname, '../target/web') + path.sep).href;
    const page = await browser.newPage({baseURL, offline:true, hasTouch:true, reducedMotion:'reduce',
      viewport:{width:390, height:844}});
    page.setDefaultTimeout(180000);
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('request', r => { if (/^https?:/.test(r.url())) errors.push('Network request'); });
    await page.addInitScript(() => {
      localStorage.setItem('cartigan.offline.preview.1',JSON.stringify([
        {id:'demo-9', name:'<i>Jo</i>', style:1, note:1}
      ]));
      const pad = {connected:true, buttons:[{pressed:false}]};
      window.connect = value => { pad.connected = value; };
      Object.defineProperty(navigator,'getGamepads',{value:()=>[null,pad]});
      let time = 3000;
      Object.defineProperty(performance,'now',{value:()=>time});
      const raf = requestAnimationFrame.bind(window);
      window.requestAnimationFrame = fn => {
        if (fn.name !== 'frame') return raf(fn);
        window.sample = (pressed, ms = 20) => {
          pad.buttons[0].pressed = pressed;
          time += ms;
          fn();
        };
        return 0;
      };
    });
    await page.goto('./Cartigan-Preview.html');
    await page.waitForFunction(()=>!!window.sample);
    const change = async name => {
      await page.locator('[data-mode="' + name + '"]').tap();
      await page.waitForFunction(wanted=>cartigan.scene===wanted &&
        !document.getElementById('device').hasAttribute('aria-busy'),name);
    };
    const state = () => page.evaluate(()=>cartigan.app.state().split('|')[0]);
    const down = () => page.evaluate(()=>window.sample(true));
    const up = () => page.evaluate(()=>window.sample(false));
    const settle = () => page.evaluate(()=>window.sample(false,1000));
    assert.equal(await page.locator('#hint bdi').textContent(),'<i>Jo</i>');
    assert.equal(await page.locator('#hint i').count(),0);
    assert.deepEqual(await page.locator('#hint b').allTextContents(),['Find game','Leave a pick']);
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390);
    console.log('The signed name stayed literal and the 390px layout fit.');
    const pressed = () => page.locator('[data-key="A"]').evaluate(b=>b.classList.contains('down'));
    await down();
    assert.equal(await pressed(),true);
    await change('library');
    assert.equal(await state(),'Home');
    assert.deepEqual(await page.locator('#hint b').allTextContents(),['A','Y','A']);
    await down();
    assert.equal(await pressed(),false,'Held A was replayed after switching scenes');
    await up();
    await settle();
    assert.equal(await state(),'Home','A carried over to Library');
    await down();
    await up();
    await settle();
    assert.equal(await state(),'Collection','A fresh controller press must still open the folder');
    console.log('Changing scenes ignored held A until release, then accepted one fresh press.');
    await change('library');
    await page.locator('#help').tap();
    await down();
    await page.locator('#close').tap();
    await down();
    assert.equal(await pressed(),false,'Closing help pressed A');
    await up();
    await settle();
    assert.equal(await state(),'Home');
    // A held during a loss of focus cannot act on return. Its release also
    // must not cut off an independent keyboard press.
    await page.evaluate(()=>window.dispatchEvent(new Event('blur')));
    await down();
    assert.equal(await pressed(),false,'Unfocused demo accepted controller input');
    await page.evaluate(()=>window.dispatchEvent(new Event('focus')));
    await down();
    assert.equal(await pressed(),false,'Focus replayed a controller button');
    await page.keyboard.down('a');
    await up();
    assert.equal(await pressed(),true,'Old controller release cut off the keyboard');
    await page.keyboard.up('a');
    assert.equal(await pressed(),false);
    await settle();
    assert.equal(await state(),'Collection','Keyboard stopped working after controller input');
    assert.equal(await page.locator('#sound').getAttribute('aria-pressed'),'false');
    console.log('Closing help ignored held A and left keyboard input and mute intact.');
    await change('library');
    await down();
    assert.equal(await pressed(),true);
    await page.evaluate(()=>window.connect(false));
    await up();
    assert.equal(await pressed(),false,'Disconnect left a held button');
    await settle();
    assert.equal(await state(),'Collection');
    await page.evaluate(()=>window.connect(true));
    await up();
    assert.equal(await pressed(),false);
    assert.deepEqual(errors,[]);
    console.log('Disconnect released the active key. Reconnection kept the same folder.');
  } finally { await browser.close(); }
})().catch(e=>{console.error(e);process.exitCode=1;});
