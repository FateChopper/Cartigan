"""Build Cartigan's linked screen demonstration as one offline HTML file."""
from base64 import b64encode
from hashlib import sha256
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parents[1]
assets = root / "app/src/main/assets"
out = Path(sys.argv[1])
launcher = (out / "Cartigan-R8-Preview.html").read_text()
logo = "data:image/webp;base64," + b64encode((assets / "brand.webp").read_bytes()).decode()


def render_page():
    """Keep stage assets local, including CSP hashes for the bundled scripts."""
    hashes = []

    def embed_script(match):
        code = (assets / match[1]).read_text().replace("brand.webp", logo)
        assert "</script" not in code.lower()
        hashes.append("'sha256-" + b64encode(sha256(code.encode()).digest()).decode() + "'")
        return "<script>" + code + "</script>"

    page = (assets / "stage.html").read_text()
    page = re.sub(r'<script src="(.*?\.js)"></script>', embed_script, page)
    page = page.replace("script-src 'self'", "script-src " + " ".join(hashes))
    page = re.sub(r'<link rel="stylesheet" href="(.*?\.css)"\s*/?>',
                  lambda m: "<style>" + (assets / m[1]).read_text() + "</style>", page)
    return page


layout = """<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Cartigan R356 · Thor preview</title>
<style>__SHELLCSS__</style>
<header><h1><img id="hub-mark" role="button" tabindex="0" aria-label="Console hub" title="Console hub (H)" alt="" src="__LOGO__"><span>Cartigan</span><small>R356</small></h1>
<div class="actions" role="group" aria-label="Preview controls">
<button id="scenes" data-key="scenes" title="Scene studio" aria-label="Scene studio"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="2.5" y="4" width="19" height="16" rx="4"/><circle cx="15.5" cy="9" r="1.5"/><path d="M3 17l5-6 6 7 3-4 4 4"/></svg><span>Scene studio</span></button><button id="map-open" title="Controls (?)" aria-label="Controls" aria-haspopup="dialog"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="1" y="5" width="22" height="14" rx="3"/><path d="M5 9h.1M9.6 9h.1m4.55 0h.1m4.55 0h.1M5 12h.1M9.6 12h.1m4.55 0h.1m4.55 0h.1M8 15h8"/></svg><span>Controls</span></button><button id="zoom" aria-label="Zoom preview"><svg viewBox="0 0 24 24"><path d="M4 10V4h6m4 0h6v6M4 14v6h6m4 0h6v-6"/></svg></button>
<button id="swap" title="Swap screens (W)" aria-label="Swap screens" disabled><svg viewBox="0 0 24 24"><path d="M7 20V4m-4 4 4-4 4 4m6-4v16m-4-4 4 4 4-4"/></svg><b>Swap<span> screens</span></b></button></div></header>
<main><div id="frame">
<div class="shell lid"></div><div class="shell base"></div><div class="hinge"></div><i class="led"></i>
<iframe name="cartigan-stage" id="stage" title="Spinning selection" tabindex="-1"></iframe>
<iframe name="cartigan-preview" id="grid" title="Cartigan launcher"></iframe>
<div id="ayn-layer" hidden>
 <section id="ayn-controls" aria-label="Quick controls" hidden>
  <div><strong>Quick controls</strong><button aria-label="Close quick controls">B · Close</button></div>
  <div role="group" aria-label="Shortcuts">
   <button><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 8q10-9 20 0M5 12q7-6 14 0M8 16q4-3 8 0M12 20h.01"/></svg>Wi-Fi</button>
   <button><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 6l13 12-6 4V2l6 4L5 18"/></svg>Bluetooth</button>
   <button><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 9h4l5-5v16l-5-5H3ZM16 9q3 3 0 6M19 5q7 7 0 14"/></svg>Sound</button>
  </div>
  <small>Move to choose · A to open</small>
 </section>
 <output aria-live="polite" hidden></output>
</div>
<div class="controls">
<button class="stick" title="Drag to move · Press for apps" data-key="l3" aria-label="Android apps"></button>
<button class="stick right" title="Drag sideways to page · Press for layout" data-key="r3" aria-label="Change view"></button>
<div class="pad">
<button data-key="up" aria-label="Up">▴</button><button data-key="left" aria-label="Left">◂</button>
<button data-key="right" aria-label="Right">▸</button><button data-key="down" aria-label="Down">▾</button></div>
<div class="pad keys">
<button data-key="x">X</button><button data-key="y">Y</button><button data-key="a">A</button><button data-key="b">B</button></div>
<button data-key="select" class="pill">Select</button><button data-key="start" class="pill start">Start</button>
<button class="pill system" id="device-home" aria-label="Home button" title="Home"><svg viewBox="0 0 24 24"><path d="M3 11 12 3 21 11V21H15V14H9V21H3Z"/></svg></button>
<button class="pill system return" data-key="b" aria-label="Return" title="Back"><svg viewBox="0 0 24 24"><path d="m10 5-7 6 7 6M3 11h11q6 0 6 7"/></svg></button>
</div></div></main>
<nav id="tv-remote" aria-label="TV remote">
 <div class="tv-pad">
  <button data-key="up" aria-label="Move up">↑</button>
  <button data-key="left" aria-label="Move left">←</button>
  <button data-key="a" aria-label="Select">A</button>
  <button data-key="right" aria-label="Move right">→</button>
  <button data-key="down" aria-label="Move down">↓</button>
 </div>
 <div class="tv-aux"><button data-key="b">B · Back</button><button data-key="start">Settings</button></div>
</nav>
<footer><div class="finishes" role="group" aria-label="Console finish">
<span>Finish</span>
<button data-finish="pearl" style="--swatch:#eff3fb" title="Pearl" aria-label="Pearl"></button>
<button data-finish="onyx" style="--swatch:#303544" title="Onyx" aria-label="Onyx"></button>
<button data-finish="iris" style="--swatch:#ab94ff" title="Iris" aria-label="Iris"></button>
<button data-finish="sea" style="--swatch:#81e5c9" title="Sea glass" aria-label="Sea glass"></button>
</div><div class="simulate" role="group" aria-label="Device controls">
<button id="sim-home" title="Simulate the Android Home button"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 11 12 2 22 11M5 9V21H10V14H14V21H19V9"/></svg>Home</button>
<button id="sim-ayn" aria-pressed="false" data-key="ayn" title="Upper screen quick controls (M)"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 7H7M13 7H21M3 17H12M18 17H21"/><circle cx="10" cy="7" r="3"/><circle cx="15" cy="17" r="3"/></svg>AYN</button>
<button id="sim-tv" aria-pressed="false" title="Simulate connecting a TV"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="2" y="4" width="20" height="14" rx="2"/><path d="M7 21H17"/></svg><span>Dock TV</span></button>
<button id="sim-tour" data-key="tour" title="Welcome tour" aria-label="Welcome tour"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="m9 8 7 4-7 4Z"/></svg><span>Tour</span></button>
<button id="sim-setup" aria-label="Setup" aria-haspopup="dialog" title="Preview console controls"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="3" width="18" height="10" rx="2"/><rect x="6" y="16" width="12" height="5" rx="1.5"/><path d="M9 8h6M12 5v6"/></svg><span>Setup</span></button>
<button id="sim-game" aria-pressed="false" disabled title="Preview the lower screen while playing"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6h12q2 0 3 4l1 7q0 4-3 2l-4-4H9l-4 4q-3 2-3-2l1-7q1-4 3-4Z"/><path d="M6 11h4m-2-2v4m7-2h.1m2-2h.1"/></svg><span>In game</span></button>
</div></footer>
<dialog id="console-demo" aria-labelledby="demo-name" aria-describedby="demo-warning">
  <div class="demo-head"><button id="demo-back" aria-label="Back">‹</button>
    <h2 id="demo-name">Console controls</h2><button id="demo-exit" aria-label="Close preview">×</button>
  </div>
  <p id="demo-warning">Recovery preview · No device changes</p>
  <div id="demo-body"></div>
</dialog>
<dialog id="keymap" aria-labelledby="map-heading"><h2 id="map-heading">Controls<button type="button" aria-label="Close controls" autofocus>×</button></h2><dl><dt>Move</dt><dd><kbd>←</kbd><kbd>↑</kbd><kbd>↓</kbd><kbd>→</kbd></dd><dt>Open · A</dt><dd><kbd>Enter</kbd></dd><dt>Back · B</dt><dd><kbd>Esc</kbd></dd><dt>Pin or favorite</dt><dd><kbd>X</kbd></dd><dt>Customize or details</dt><dd><kbd>Y</kbd></dd><dt>Previous / next page</dt><dd><kbd>Q</kbd><kbd>E</kbd></dd><dt>Home ribbon</dt><dd><kbd>1</kbd>–<kbd>4</kbd></dd><dt>Console hub</dt><dd><kbd>H</kbd></dd><dt>Quick controls · AYN</dt><dd><kbd>M</kbd></dd><dt>Swap screens</dt><dd><kbd>W</kbd></dd><dt>Settings · Start</dt><dd><kbd>S</kbd></dd><dt>Search · Select</dt><dd><kbd>/</kbd></dd><dt>Change view</dt><dd><kbd>V</kbd></dd></dl><p>Drag artwork to turn it. In game details, press X or tap the cartridge to inspect its back. Tap a folder for the hub or a game to launch. Drag the left stick to move or the right stick to turn pages. Choose Tour to start the walkthrough. Setup opens the separate Android controls preview.</p></dialog>
<script>
if(matchMedia('(max-width:620px), (max-height:590px) and (min-aspect-ratio:6/5)').matches)document.body.classList.add('large');
const grid=document.getElementById('grid'),stage=document.getElementById('stage');
const frame=document.getElementById('frame'),swap=document.getElementById('swap');
const focusGrid=()=>grid.focus({preventScroll:true});
window.stageHub=key=>{grid.contentWindow.receive?.('stageHub',key);focusGrid();};
window.stageTurn=token=>{grid.contentWindow.receive?.('stageTurn',token);focusGrid();};
window.stageActivate=id=>{grid.contentWindow.receive?.('stageTap',id);focusGrid();};
window.stageSlot=(token,width,at)=>{
  // CSS pixels on both halves map to the same device in the linked preview.
  grid.contentWindow.receive?.('stageSlot',JSON.stringify([token,width,at]));
};
window.stageSeated=token=>grid.contentWindow.receive?.('stageSeated',token);
window.stageSkip=()=>{grid.contentWindow.receive?.('stageSkip','');focusGrid();};
let last;
function paint(){
  if(last&&!frame.classList.contains('single'))stage.contentWindow.showHero?.(quickOpen?{...last,swapped:true}:last);
}
const tvButton=document.getElementById('sim-tv');
let plugged=false,quickOpen=false;
window.quickSurface=open=>{
  quickOpen=open;
  const top=quickOpen||swap.getAttribute('aria-pressed')==='true';
  frame.classList.toggle('swap',top&&!frame.classList.contains('single'));
  paint();
};
tvButton.onclick=()=>{
  plugged=!plugged;
  grid.contentWindow.receive?.('dock',String(plugged));
  focusGrid();
};
window.showPanel=(data,enabled,swapped,tv=false,layout='auto')=>{
  document.body.classList.toggle('docked',tv);
  if(!tv)document.body.classList.remove('theater');
  tvButton.disabled=layout!=='auto';
  tvButton.setAttribute('aria-pressed',String(tv));
  tvButton.querySelector('span').textContent=layout!=='auto'?(tv?'TV fixed':'Handheld'):(tv?'Undock':'Dock TV');
  tvButton.title=layout!=='auto'?'Choose Auto under Displays & controls to simulate docking':(tv?'Disconnect simulated TV':'Simulate connecting a TV');
  swap.disabled=tv;
  last=data;
  frame.classList.toggle('single',!enabled);
  refreshGameButton();
  frame.classList.toggle('swap',(quickOpen||!!swapped)&&enabled);
  swap.setAttribute('aria-pressed',String(!!swapped&&enabled));
  stage.contentWindow.pauseHero?.(!enabled);
  paint();
};
swap.onclick=()=>{grid.contentWindow.act('swap');focusGrid();};
__CONTROLS__
__SHELLJS__
grid.onload=()=>{swap.disabled=document.body.classList.contains('docked');focusGrid();};
stage.onload=paint;
const page=encoded=>new TextDecoder().decode(Uint8Array.from(atob(encoded),c=>c.charCodeAt(0)));
stage.srcdoc=page('__STAGE__');
grid.srcdoc=page('__LAUNCHER__');
</script></html>"""

(out / "Cartigan-R8-Dual.html").write_text(
    layout.replace("__LOGO__", logo)
          .replace("__SHELLCSS__", (assets/"type.css").read_text()+(root/"tools/simulator.css").read_text()
                   +(assets/"keyboard.css").read_text().replace("#sheet", "#demo-body")
                   +(root/"tools/dual_controls.css").read_text())
          .replace("__CONTROLS__", (root/"tools/dual_controls.js").read_text()
                   .replace("__KEYBOARD__", (assets/"keyboard.js").read_text()))
          .replace("__SHELLJS__", (root/"tools/simulator.js").read_text())
          .replace("__PLAYMAT__", b64encode((root/"tools/playmat.html").read_bytes()).decode())
          .replace("__STAGE__", b64encode(render_page().encode()).decode())
          .replace("__LAUNCHER__", b64encode(launcher.encode()).decode()))
