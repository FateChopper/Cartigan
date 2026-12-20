"""Evaluate the actual Quick DOM barrier against a mocked, ticketed upper display."""
from pathlib import Path
import subprocess

assets=Path(__file__).resolve().parents[1]/'app/src/main/assets'
source=(assets/'app.js').read_text()
assert 'html[data-quick-transfer] body' in (assets/'hub.css').read_text()
probe=source[source.index('window.confirmQuickFrame='):source.index('function requestTop(')]
mock="""
const assert=require('node:assert/strict');
let window={}, visible=false, topRequest={ticket:'a',attached:false}, hidden=false;
const quickVisible=()=>visible, document={documentElement:{
  removeAttribute(name){assert.equal(name,'data-quick-transfer');hidden=false;},
  setAttribute(name){assert.equal(name,'data-quick-transfer');hidden=true;}
}};
let released;
function send(name,payload){assert.equal(name,'quickSurface');assert(!payload.open);released=payload.ticket;}
""" + probe + """
const confirm=window.confirmQuickFrame;
assert(!confirm('a')&&!confirm(''));
visible=true;topRequest.attached=true;
assert(!confirm('stale')&&confirm('a')&&!hidden);
visible=false;releaseTop();
assert(hidden&&released==='a'&&!confirm('a'));
visible=true;assert(!confirm('')&&hidden);
topRequest={ticket:'b',attached:true};
assert(confirm('b')&&!hidden&&!confirm(''));
visible=false;releaseTop();
assert(hidden&&released==='b'&&confirm('')&&!hidden);
topRequest={ticket:'c',attached:true};
releaseTop();
assert(!hidden&&released==='c');
console.log('PASS Quick DOM barrier, old tickets, rapid reopen and unmasked single-display closure');
"""
subprocess.run(['node','-e',mock],check=True)
