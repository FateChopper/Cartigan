"""Run the production keyboard menu with a synthetic Android bridge and sample-only input."""
from pathlib import Path
import subprocess

main = Path(__file__).resolve().parents[1]/'app/src/main'
java = main/'java/dev/thor/home'
code = (main/'assets/app.js').read_text()
native = (java/'KeyboardSetup.java').read_text()
activity = (java/'MainActivity.java').read_text()
for token in ('ACTION_INPUT_METHOD_SETTINGS','getCurrentInputMethodInfo()', 'getEnabledInputMethodList()',
              'showInputMethodPicker()', 'FLAG_SECURE', 'field.setText("")', 'setSaveEnabled(false)',
              'putInt("accent"', 'putBoolean("dark"', 'putBoolean("lower"'):
    assert token in native, token
for forbidden in ('putString(', 'setInputMethod(', 'getText()', 'ClipboardManager', 'Log.', 'System.out'):
    assert forbidden not in native, forbidden
assert 'hasWindowFocus()) keyboardSetup.action(value);' in activity
assert "['Keyboard',()=>keyboardOptions(),p.keycapTheme]" in code
assert "v.trim().toLowerCase()==='/keyboard'" in code
menu = code[code.index('const keyboardLabels='):code.index("function settings(target=")]
receive = code[code.index("case 'keyboardState':"):code.index("case 'keyTest':")]
script = """
const assert=require('node:assert/strict');
let native=true, calls=[], focus=0, rows, parent, entry, result, p={keycapTheme:'Auto'};
const sheet={hidden:false,children:[]};
function send(command,payload) {
  assert.equal(command,'keyboard');
  calls.push(payload.value);
}
function menu(title,items,exit,index) {
  assert.equal(title,'Keyboard');
  rows=items;parent=exit;focus=index;
  return sheet.children[0]={};
}
function field(title,initial,submit) {assert.equal(initial,'');entry=submit;}
function settings(label) {result=label;}
""" + menu + """
function state(data) {switch('keyboardState'){""" + receive + """}}
keyboardOptions();
assert.deepEqual(calls,['status']);
state('missing:1');assert.equal(rows[2][2],'Not listed');
rows[6][1]();assert.equal(calls.at(-1),'hardware');
state('off:1');assert.equal(rows[2][2],'Off');
rows[2][1]();assert.equal(calls.at(-1),'settings');
state('enabled:1');assert.equal(rows[2][2],'Enabled');
rows[3][1]();assert.equal(calls.at(-1),'picker');
state('selected:1');assert.equal(rows[2][2],'Selected');
rows[4][1]();assert.equal(calls.at(-1),'test');
focus=5;rows[5][1]();assert.equal(calls.at(-1),'lower');
state('selected:0');assert.equal(rows[5][2],'Off');assert.equal(focus,5);
rows[1][1]();entry('sample-only');assert.equal(focus,1);assert(!calls.includes('sample-only'));
const before=calls.length;
state('selected:0');state('__proto__:1');native=false;state('enabled:1');
assert.equal(calls.length,before);
parent();assert.equal(result,'Keyboard');
console.log('PASS optional keyboard settings, state updates, picker, focus return and transient field');
"""
subprocess.run(['node','-e',script],check=True)
