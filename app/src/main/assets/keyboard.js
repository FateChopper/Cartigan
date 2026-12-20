// A single transient editor. Its contents never enter preferences until submit succeeds.
window.ThorKeys=(()=>{
  const layouts=[
    ['1234567890','qwertyuiop','asdfghjkl','zxcvbnm.'],
    ['1234567890',';ςερτυθιοπ','ασδφγηξκλ','ζχψωβνμ.'],
    ['1234567890','#@_-/+!?=.','()[]{}:;~',',%&*<>$|'],
    ['άέήίόύώϊϋΐ','ΆΈΉΊΌΎΏΪΫΰ','^\\\u0060"\'€£§°','·«»…©®×÷']
  ];
  // The shapes stay sharp on both screens and inherit each theme's text contrast.
  const glyphs={
    search:'M17 10a7 7 0 1 0-14 0 7 7 0 0 0 14 0ZM15 15l6 6',
    keyboard:'M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2ZM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8',
    shift:'M2 13 12 3l10 10h-6v7H8v-7Z',
    delete:'M2 12l6-8h12q2 0 2 2v12q0 2-2 2H8ZM11 9l6 6m0-6-6 6',
    clear:'m3 15 11-11q1-1 2 0l5 5q1 1 0 2l-9 9H8ZM8 10l7 7M9 20h12'
  };
  function icon(name){
    const ns='http://www.w3.org/2000/svg';
    const svg=document.createElementNS(ns,'svg'),path=document.createElementNS(ns,'path');
    svg.setAttribute('viewBox','0 0 24 24');
    svg.setAttribute('aria-hidden','true');
    path.setAttribute('d',glyphs[name]);
    svg.append(path);
    return svg;
  }
  let active=null;
  const cycle=(i,n)=>(i+n)%n;
  function open(sheet,title,value,submit,cancel,desc='',mode=''){
    function el(tag,host,label=''){
      const child=document.createElement(tag);
      child.textContent=label;
      host.append(child);
      return child;
    }
    // Prepare the full panel before attaching it. A moving Android WebView
    // can take a snapshot as soon as a new sheet child reaches the DOM.
    const section=document.createElement('section');
    section.setAttribute('aria-label',title);
    const hex=mode==='hex';
    section.className=hex?'tk-board tk-hex':'tk-board';
    const search=title.startsWith('Search');
    const actionLabel=hex?'Next':search?'Search':'Apply';
    const head=el('div',section);
    head.className='tk-title';
    head.append(icon(search?'search':'keyboard'));
    el('h2',head,title);
    const count=el('output',head);
    count.setAttribute('aria-live','off');
    if(desc){
      section.classList.add('tk-help');
      el('p',section,desc).id='tk-description';
    }
    const line=el('div',section);
    line.className='tk-entry';
    const field=el('input',line);
    field.setAttribute('aria-label',title);
    // These are launcher fields. Credential entry remains with Android.
    field.inputMode='none';
    field.setAttribute('virtualkeyboardpolicy','manual');
    field.autocomplete='off';
    field.spellcheck=false;
    field.maxLength=hex?16:240;
    field.placeholder=hex?'0–9 and A–F':search?'Type a search term':'Type here';
    if(desc)field.setAttribute('aria-describedby','tk-description');
    field.value=value||'';
    const grid=el('div',section);
    grid.className='tk-grid';
    grid.setAttribute('role','group');
    grid.setAttribute('aria-label',hex?'Title ID keyboard':'On-screen keyboard');
    const hint=el('div',section);
    hint.className='tk-hint';
    hint.setAttribute('role','status');
    const shortcuts=el('div',hint);
    for(const [key,label] of [['X','Delete'],['Y',hex?'Paste':'Space'],['L R','Cursor'],['B','Back'],['Start',actionLabel]]){
      const pair=el('span',shortcuts);
      key.split(' ').forEach(k=>el('kbd',pair,k));
      pair.append(label);
    }
    const message=el('span',hint);
    let rejected=false,edited=false;
    const refresh=(changed=true)=>{
      if(changed)edited=true;
      rejected=false;
      if(section.onEdit)section.onEdit();
      else count.textContent=field.value.length+' / '+field.maxLength;
      count.classList.toggle('at-limit',field.value.length>=field.maxLength);
      message.textContent='';
      shortcuts.hidden=false;
    };
    // Reject the entire insertion before maxlength can turn a longer ID
    // into a different valid one. Clear the warning on the next edit.
    function accepts(text){
      if(!hex)return true;
      const length=field.value.length+text.length-(field.selectionEnd-field.selectionStart);
      if(length<=field.maxLength&&/^[0-9a-f]*$/i.test(text))return true;
      shortcuts.hidden=true;
      message.textContent='Use 16 characters, 0–9 and A–F only.';
      rejected=true;
      return false;
    }
    if(hex){
      field.onbeforeinput=e=>{
        if(e.data&&!accepts(e.data))e.preventDefault();
      };
      field.onpaste=e=>{
        if(!e.clipboardData)return;
        e.preventDefault();
        edit(e.clipboardData.getData('text/plain').trim());
      };
    }
    field.oninput=()=>refresh();
    refresh(false);
    let language=0,symbols=false,shift=false,keys=[],row=hex?0:1,col=0;
    function focus(){
      // A non-focusable lower Presentation can refuse Android input focus.
      // The touch keys and logical controller cursor must still work.
      if(document.activeElement!==field)field.focus({preventScroll:true});
    }
    const pageTarget=el=>el===document.body||el===document.documentElement;
    function restore(){
      if(document.hidden)return interrupt();
      if(active===session&&section.isConnected&&!sheet.hidden&&
         pageTarget(document.activeElement))focus();
    }
    function edit(text){
      if(!accepts(text))return;
      const room=field.maxLength-field.value.length+field.selectionEnd-field.selectionStart;
      const part=text.replace(/[\r\n]+/g,' ').slice(0,room).replace(/[\ud800-\udbff]$/,'');
      if(text&&!part)return;
      focus();
      field.setRangeText(part,field.selectionStart,field.selectionEnd,'end');
      if(field.selectionEnd===field.value.length)field.scrollLeft=field.scrollWidth;
      refresh();
    }
    function cursor(dir,erase=false){
      focus();
      const start=field.selectionStart,end=field.selectionEnd;
      if(start===end){
        const units=dir<0?Array.from(field.value.slice(0,start)):Array.from(field.value.slice(end));
        const unit=dir<0?units.pop():units.shift();
        const next=start+dir*(unit?.length||0);
        field.setSelectionRange(next,erase?end:next);
      }else if(!erase){
        const target=dir<0?start:end;
        field.setSelectionRange(target,target);
      }
      if(erase)edit('');
    }
    async function paste(){
      try{
        const text=await navigator.clipboard.readText();
        if(active===session)edit(hex?text.trim():text);
      }catch{
        if(active!==session)return;
        shortcuts.hidden=true;
        message.textContent='Use Ctrl + V or long-press the text field to paste.';
      }
    }
    let selected,pulse;
    const caps=new Map();
    function flash(id){
      const key=caps.get(id);
      if(!key?.animate)return;
      pulse?.cancel();
      const still=matchMedia('(prefers-reduced-motion: reduce)').matches||
        document.documentElement.matches('[data-motion=off],[data-read-still]');
      const strike=still?{filter:'brightness(.77)'}:{transform:'translateY(2px) scale(.94)',filter:'brightness(.82)'};
      const released=still?{filter:'brightness(1)'}:{transform:'none',filter:'brightness(1)'};
      pulse=key.animate([strike,released],{duration:145,easing:'ease-out'});
    }
    function press(id){
      flash(id);
      Sound.unlock();
      Sound.play(id==='cancel'?'back':id==='apply'?'open':'move');
      switch(id){
        case 'cancel':return cancel();
        case 'apply':return submit(rejected?'':field.value.trim());
        case 'prev':return cursor(-1);
        case 'next':return cursor(1);
        case 'clear':field.setSelectionRange(0,field.value.length);return edit('');
        case 'paste':return paste();
        case 'delete':return cursor(-1,true);
        case 'space':return edit(' ');
        case 'language':language=1-language;symbols=shift=false;break;
        case 'symbols':symbols=!symbols;shift=false;break;
        case 'shift':shift=!shift;break;
        default:
          edit(id);
          if(!shift||symbols||id.toLowerCase()===id.toUpperCase())return;
          shift=false;
      }
      render();
    }
    function mark(){
      const next=keys[row][col];
      if(next===selected)return;
      selected?.classList.remove('current');
      selected=next;
      selected.classList.add('current');
      if(selected.isConnected)selected.scrollIntoView({block:'nearest'});
    }
    // The space bar doubles as a trackpad. Holding Delete accelerates a
    // character at a time. Suppress only the click generated by that gesture.
    let gesture=null, timer=0, skip=null;
    function stop(){
      clearTimeout(timer);
      if(gesture)gesture.button.classList.remove('dragging');
      gesture=null;
    }
    // A screen transfer can interrupt a hold before its pointerup. Cancel
    // repeats and discard any delayed click from the old window.
    function interrupt(){
      if(!gesture)return;
      skip=gesture.button;
      stop();
    }
    function track(button,id){
      button.onpointerdown=e=>{
        if(!e.isPrimary||e.button!==0||gesture)return;
        skip=null;
        const g=gesture={button,pointer:e.pointerId,x:e.clientX};
        button.setPointerCapture(e.pointerId);
        if(id!=='delete')return;
        timer=setTimeout(function erase(){
          if(active!==session||gesture!==g||!button.isConnected||document.hidden)return stop();
          skip=button;
          button.classList.add('dragging');
          cursor(-1,true);
          if(field.selectionStart)timer=setTimeout(erase,85);
        },390);
      };
      button.onpointermove=e=>{
        if(id!=='space'||gesture?.pointer!==e.pointerId)return;
        const step=Math.max(9,button.clientWidth*.095);
        const ticks=Math.trunc((e.clientX-gesture.x)/step);
        if(!ticks)return;
        gesture.x+=ticks*step;
        skip=button;
        button.classList.add('dragging');
        for(let i=0;i<Math.min(Math.abs(ticks),32);i++)cursor(Math.sign(ticks));
      };
      button.onlostpointercapture=button.onpointerup=button.onpointercancel=e=>{
        if(gesture?.pointer===e.pointerId)stop();
      };
    }
    function render(){
      stop();
      const chars=layouts[symbols?2+Number(shift):language].map(s=>Array.from(s,c=>shift&&!symbols?c.toUpperCase():c));
      const lines=hex?[
        [...'123ABC'],[...'456DEF'],[...'7890',['delete','⌫','Delete'],['clear','Clear']],
        [['prev','‹','Cursor left'],['next','›','Cursor right'],['paste','Paste'],['cancel','Back'],['apply',actionLabel]]
      ]:[
        chars[0],chars[1],[...chars[2],['delete','⌫','Delete']],
        [['shift',symbols?(shift?'1/2':'2/2'):'⇧','Shift'],...chars[3],['clear','Clear']],
        [['symbols',symbols?'ABC':'#+='],['language',language?'EN':'ΕΛ','Switch language'],
          ['paste','Paste'],['space','Space'],['cancel','Back'],['apply',actionLabel]]
      ];
      grid.textContent='';
      caps.clear();
      keys=lines.map((items,r)=>{
        const line=el('div',grid);
        return items.map((item,c)=>{
          const [id,label,spoken]=Array.isArray(item)?item:[item,item];
          const button=el('button',line,label);
          caps.set(id,button);
          button.dataset.key=id;
          if((id==='shift'&&!symbols)||id==='delete'||(id==='clear'&&!hex))button.replaceChildren(icon(id));
          if(spoken||id==='clear')button.setAttribute('aria-label',spoken||label);
          button.onfocus=()=>{row=r;col=c;mark();};
          if(id==='shift')button.setAttribute('aria-pressed',String(shift));
          button.onmousedown=e=>e.preventDefault();
          if(id==='space'||id==='delete')track(button,id);
          if(id==='space')button.title='Drag to move the cursor';
          if(id==='delete')button.title='Hold to delete';
          button.onclick=e=>{
            if(active!==session||!button.isConnected)return;
            const ignore=e.detail!==0&&skip===button;
            skip=null;
            if(ignore)return;
            row=r;col=c;mark();focus();press(id);
          };
          return button;
        });
      });
      mark();
    }
    const session={
      stop(){
        stop();
        window.removeEventListener?.('blur',interrupt);
        window.removeEventListener?.('focus',restore);
        document.removeEventListener?.('visibilitychange',restore);
      },
      handle(key){
        if(key==='a')return keys[row][col].click();
        if(key==='l'||key==='r')return cursor(key==='l'?-1:1);
        const action=hex
          ?{b:'cancel',start:'apply',x:'delete',y:'paste'}[key]
          :{b:'cancel',start:'apply',x:'delete',y:'space',select:'symbols',l2:'shift',r2:'shift'}[key];
        if(action)return press(action);
        if(key==='left'||key==='right')col=cycle(col+(key==='left'?-1:1),keys[row].length);
        else if(key==='up'||key==='down'){
          const position=(col+.5)/keys[row].length;
          row=cycle(row+(key==='up'?-1:1),keys.length);
          col=Math.floor(position*keys[row].length);
        }else return;
        Sound.play('move');
        mark();
      },
      physical(e){
        // Some Android providers report Enter with PROCESSKEY (229) while
        // composing. Let the IME handle it without submitting the dialog.
        if(e.defaultPrevented||e.isComposing||e.keyCode===229)return;
        const page=pageTarget(e.target);
        const cap=grid.contains(e.target);
        if(!page&&!cap&&e.target!==field)return;
        // A display swap can deliver the next hardware key to the page
        // rather than the text field. Keep this limited to the active editor.
        if((page||(cap&&(e.key==='Backspace'||(e.key.length===1&&e.key!==' '))))&&
           !e.ctrlKey&&!e.metaKey&&!e.altKey){
          // A confirm left over from opening or moving a window belongs to
          // that window. Keep deliberate Enter in a focused field immediate.
          if(page&&e.key==='Enter'&&!edited){
            e.preventDefault();
            restore();
            return;
          }
          const action={Backspace:'delete',Enter:'apply',Escape:'cancel',
            ArrowLeft:'prev',ArrowRight:'next'}[e.key];
          if(action||e.key.length===1){
            e.preventDefault();
            if(!action)edit(e.key);
            else if(!e.repeat||!['apply','cancel'].includes(action))press(action);
            return;
          }
        }
        if(e.target===field&&!e.ctrlKey&&!e.metaKey&&!e.altKey){
          if(e.key==='Backspace')flash('delete');
          else if(e.key===' ')flash('space');
          else if(e.key.length===1)flash(hex?e.key.toUpperCase():e.key.toLowerCase());
        }
        if(e.key==='Escape'||(e.key==='Enter'&&e.target===field)){
          e.preventDefault();
          if(!e.repeat)press(e.key==='Escape'?'cancel':'apply');
        }
      }
    };
    render();
    active=session;
    sheet.append(section);
    window.addEventListener?.('blur',interrupt);
    window.addEventListener?.('focus',restore);
    document.addEventListener?.('visibilitychange',restore);
    focus();
    field.setSelectionRange(0,field.value.length);
  }
  return {
    get active(){return active!==null;},
    open,reset(){active?.stop();active=null;},
    handle(key){if(!active)return false;active.handle(key);return true;},
    physical(event){if(!active)return false;active.physical(event);return true;}
  };
})();
