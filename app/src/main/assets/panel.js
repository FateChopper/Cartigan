// Lower-display preview. Cover fits its original aspect ratio, including portrait box art.
window.Panel=(()=>{
  const panels=new WeakMap();
  function make(host){
    const face=document.createElement('button');
    face.type='button';
    face.className='thor-panel';
    const add=(tag,name)=>{
      const el=document.createElement(tag);
      el.className='tp-'+name;
      face.append(el);
      return el;
    };
    add('span','rings');
    const monogram=add('span','initial');
    const image=add('img','art');
    image.alt='';
    image.onload=()=>image.style.setProperty('--ratio',String(image.naturalWidth/image.naturalHeight||1));
    image.onerror=()=>{ image.hidden=true;monogram.hidden=false; };
    const heading=add('strong','heading');
    const caption=add('span','caption');
    host.replaceChildren(face);
    const toggle=hide=>{
      face.classList.toggle('tp-zoom',hide);
      face.setAttribute('aria-pressed',String(hide));
    };
    face.onclick=()=>toggle(!face.classList.contains('tp-zoom'));
    return {face,monogram,image,heading,caption,toggle};
  }
  function render(host,{title='',system='',art='',accent,labels=true}){
    if(!host)return;
    let v=panels.get(host);
    if(!v||v.face.parentNode!==host){v=make(host);panels.set(host,v);}
    v.face.style.setProperty('--tp',/^#[0-9a-f]{6}$/i.test(accent)?accent:'var(--accent,#45dcc4)');
    if(v.labels!==labels){v.toggle(!labels);v.labels=labels;}
    v.heading.textContent=title;
    v.caption.textContent=system;
    v.face.setAttribute('aria-label',title+' · '+system+' · Toggle artwork zoom');
    v.monogram.textContent=Array.from(title)[0]||'✦';
    if(v.art!==art){
      v.image.hidden=!art;
      v.monogram.hidden=!!art;
      if(art)v.image.src=art;
      else v.image.removeAttribute('src');
      v.art=art;
    }
  }
  return {render};
})();
