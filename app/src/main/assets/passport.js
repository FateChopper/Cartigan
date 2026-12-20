// No player names, game data or externally supplied artwork cross this boundary.
(() => {
  'use strict';
  window.paintPassport=(host,info)=>{
    const style=Social.style(info?.style);
    const key=style.join('');
    if(host.firstElementChild?.dataset.passport===key)return;
    function part(tag,cls){
      const node=document.createElement(tag);
      node.className=cls;
      return node;
    }
    const medal=part('div','pp-medal');
    medal.dataset.passport=key;
    medal.setAttribute('aria-hidden','true');
    const bezel=part('div','pp-bezel');
    const lens=part('div','pp-lens');
    lens.append(Social.portrait(style));
    const pin=part('div','pp-pin');
    const logo=part('img','pp-logo');
    logo.src='brand.webp';
    logo.alt='';
    logo.draggable=false;
    pin.append(logo);
    bezel.append(lens,pin);
    medal.append(bezel,part('i','pp-star pp-sun'),part('i','pp-star pp-ice'),
      part('i','pp-star pp-snow'),part('i','pp-star pp-lemon'));
    host.replaceChildren(medal);
  };
})();
