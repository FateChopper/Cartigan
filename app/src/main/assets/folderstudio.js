// A draft belongs to one folder. Previewing never writes a profile.
window.FolderStudio = function ({folder, index, find, menu, field, back, commit, preview, highlight, say}) {
  const colors = [
    ['Auto', ''], ['Lagoon', '#13b8a1'], ['Ocean', '#339afa'], ['Iris', '#907bff'],
    ['Rose', '#ed5482'], ['Mango', '#ffb547'], ['Lime', '#8cbd44'], ['Copper', '#e48053']
  ];
  let color = folder.color, cover = folder.cover, coverEdited = false;
  const canPick = folder.key !== 'media' && folder.titles.length > 0;
  function save() {
    const live = find();
    if (!live) return back();
    if (coverEdited && cover && !live.titles.some(t => t.id === cover)) {
      cover = '';
      coverEdited = false;
      editor();
      return say('That game moved. Choose another cover.');
    }
    commit(coverEdited ? {color,cover} : {color});
  }
  function custom() {
    field('Hex color',color,value=>{
      if (!/^#[0-9a-f]{6}$/i.test(value)) return say('Enter a color such as #359ACC');
      color=value;
      editor(8);
    },()=>editor(8));
  }
  function editor(start = Math.max(0,colors.findIndex(c=>c[1]===color))) {
    const rows=colors.map(([name,tint],n)=>[name,()=>{color=tint;paint();highlight(n);}]);
    rows.push(['Custom',custom]);
    if (canPick) rows.push(['Front cover',()=>covers(0)]);
    rows.push(['Save',save,'Start']);
    const section=menu('Folder studio',rows,back,start);
    section.classList.add('fs-editor');
    const keys=[...section.querySelectorAll('button')];
    const exit=keys.length-1, apply=exit-1;
    const paper=document.createElement('div');
    paper.className='fs-paper';
    paper.setAttribute('aria-hidden','true');
    paper.inert=true;
    const colorPad=document.createElement('div');
    colorPad.className='fs-pad';
    keys.slice(0,8).forEach((b,n)=>{
      b.style.setProperty('--swatch',colors[n][1]||folderTint('',index));
      b.title=colors[n][0];
      b.setAttribute('aria-label',colors[n][0]);
      colorPad.append(b);
    });
    keys[apply].classList.add('fs-save');
    section.replaceChildren(section.querySelector('h2'),keys[exit],paper,colorPad,...keys.slice(8,exit));
    function paint(){
      const draft={...folder,...(canPick?Catalog.folderSamples(folder.titles,cover):{}),color};
      const template=document.createElement('template');
      template.innerHTML=folderPreviewTile(draft,index);
      const tile=template.content.firstElementChild;
      paper.style.setProperty('--tint',folderTint(color,index));
      paper.replaceChildren(...tile.children);
      keys.slice(0,8).forEach((key,n)=>key.setAttribute('aria-pressed',String(colors[n][1]===color)));
      keys[8].setAttribute('aria-pressed',String(!colors.some(c=>c[1]===color)));
      keys[8].title=color||'Automatic';
      preview({folder:true,hubKey:'',id:'',title:folder.label,color:folderTint(color,index),
        system:folder.key==='media'?'Media':folder.count+' titles',
        arts:folder.key==='media'?mediaInserts:draft.samples.map(t=>t.art||''),art:''});
    }
    section.pad=(key,i)=>{
      if(key==='start'){save();return true;}
      if(!['left','right','up','down'].includes(key))return false;
      const up=key==='up',down=key==='down';
      if(i<8){
        if(up||down){
          const next=i+(up?-4:4);
          highlight(next<0?exit:Math.min(next,8));
        }
        else highlight((i+(key==='left'?7:1))%8);
      }else highlight(i+(up||key==='left'?-1:1));
      Sound.play('move');
      return true;
    };
    paint();
    highlight(start);
  }
  function covers(pageIndex){
    folder=find();
    if(!folder)return back();
    const size=6, count=Math.max(1,Math.ceil(folder.titles.length/size));
    pageIndex=Math.min(pageIndex,count-1);
    const slice=folder.titles.slice(pageIndex*size,(pageIndex+1)*size);
    const select=id=>{cover=id;coverEdited=true;editor(9);};
    const turn=by=>covers((pageIndex+count+by)%count);
    const rows=slice.map(t=>[t.title,()=>select(t.id)]);
    const n=rows.length;
    rows.push(['Automatic',()=>select('')]);
    if(count>1) rows.push(['Previous',()=>turn(-1),'L'],['Next',()=>turn(1),'R']);
    const section=menu('Front cover',rows,()=>editor(9),0);
    section.classList.add('fs-covers');
    const keys=[...section.querySelectorAll('button')];
    const cards=document.createElement('div');
    cards.className='fs-cards';
    slice.forEach((t,i)=>{
      const button=keys[i];
      button.setAttribute('aria-pressed',String(cover===t.id));
      button.title=t.title;
      const img=document.createElement('img');
      img.alt='';
      if(t.art){
        img.onerror=()=>img.remove();
        img.src=t.art;
        button.prepend(img);
      }
      cards.append(button);
    });
    const actions=document.createElement('div');
    actions.className='fs-actions';
    actions.append(...keys.slice(n,-1));
    section.replaceChildren(section.querySelector('h2'),keys.at(-1),cards,actions);
    section.pad=(key,i)=>{
      if(key==='l'||key==='r'){turn(key==='l'?-1:1);return true;}
      if(i<n&&(key==='up'||key==='down')){
        highlight(key==='up'?(i<3?keys.length-1:i-3):Math.min(n,i+3));
        return true;
      }
      return false;
    };
    highlight(Math.max(0,slice.findIndex(t=>t.id===cover)));
  }
  editor();
};
