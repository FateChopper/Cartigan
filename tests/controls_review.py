"""Short controller loop for Cartigan's fresh, paired Home preview."""
def review(page, grid, rev):
    data = grid.evaluate("""() => {
      const $ = s => document.querySelector(s), all = s => [...document.querySelectorAll(s)];
      const press = k => window.receive('input', k);
      const chosen = () => $('#home .ld-folder.chosen');
      const id = () => chosen()?.dataset.id;
      const name = b => b?.getAttribute('aria-label') || b?.querySelector('span')?.textContent.trim();
      const hit = b => {
          if (!b) return false;
          const r = b.getBoundingClientRect();
          return b.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
      };
      const home = $('#home'), sheet = $('#sheet');
      const tools = all('#home .ld-tool');
      const original = id(), result = {
          frame:[innerWidth,innerHeight], namedTools:tools.filter(b=>name(b)&&hit(b)).length,
          minTool:Math.min(...tools.map(b=>Math.min(b.clientHeight,b.clientWidth))),
          start:original, blocked:[], smallestRow:Infinity, ribbon:[]
      };
      press('right'); result.neighbor = id();
      press('left'); result.reversed = id()===original;
      press('up');
      for(let i=0; i<all('#home button[data-act=ribbon]').length; ++i){
          const b = $('#home button[data-dock-key]');
          result.ribbon.push(name(b));
          if (!hit(b)||b!==document.activeElement) result.blocked.push('Ribbon '+i);
          press('right');
      }
      press('down');
      press('start');
      result.menu = $('#sheet h2')?.textContent;
      result.dialogName = sheet.getAttribute('aria-label') ||
          document.getElementById(sheet.getAttribute('aria-labelledby'))?.textContent || '';
      const tab = () => $('#sheet nav button[aria-current=location]')?.textContent;
      const initialTab = tab();
      press('r'); const nextTab = tab(); press('l');
      result.shoulders = !!initialTab && !!nextTab && initialTab!==nextTab && initialTab===tab();
      result.trapped = home.inert && sheet.getAttribute('aria-modal')==='true';
      const rows = all('#sheet .preferences > button');
      const first = $('#sheet button.current');
      result.rows = rows.length;
      result.visited = 0;
      const seen = new Set();
      for (let i=0; i<rows.length; ++i){
          const row = $('#sheet button.current');
          if(!row) break;
          seen.add(row);
          result.smallestRow = Math.min(result.smallestRow,row.offsetHeight);
          if(!name(row)||row!==document.activeElement||!hit(row)) result.blocked.push('Row '+i+' '+name(row));
          press('down');
      }
      result.visited=seen.size;
      result.wrapped = first && first === $('#sheet button.current');
      press('b');
      result.restored = !home.inert && sheet.hidden && id() === original && hit(chosen()) && !$('#home [data-dock-key]');
      return result;
    }""")
    assert data['namedTools'] == 4 and data['minTool'] >= 44, (rev, data)
    assert data['start'] and data['neighbor'] and data['neighbor'] != data['start'] and data['reversed'], (rev, data)
    assert len(set(data['ribbon'])) == 4 and all(data['ribbon']), (rev, data)
    assert data['shoulders'] and data['trapped'] and data['menu'] == 'Settings' and data['rows']==data['visited']>2, (rev, data)
    assert not data['blocked'] and data['wrapped'] and data['restored'], (rev, data)
    return data
