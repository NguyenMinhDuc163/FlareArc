// Local reference help only. No provider requests, values, storage or Driver import.
let catalogue = { topics: {}, manuals: {}, labels: {} }, active = null, sequence = 0;
let listeners = null, hoverTimer = 0, leaveTimer = 0, frame = 0;
const hosts = new Map(), pending = new Set();
let lastConfiguration = null;
const el = (tag, text, className) => { const node = document.createElement(tag); if (text != null) node.textContent = text; if (className) node.className = className; return node; };
const allowed = url => { try { const u = new URL(url); return u.protocol === 'https:' && ['developers.cloudflare.com', 'dash.cloudflare.com'].includes(u.hostname) && !u.search && !u.username && !u.password; } catch { return false; } };
function link(text, url) { if (!allowed(url)) return null; const a = el('a', text, 'link'); a.href = url; a.target = '_blank'; a.rel = 'noopener noreferrer'; return a; }
function button(text, action, className = 'btn btn--ghost btn--sm') { const b = el('button', text, className); b.type = 'button'; b.addEventListener('click', action); return b; }
const tell = detail => window.dispatchEvent(new CustomEvent('flarearc-contextual', { detail: JSON.stringify(detail) }));
const triggerFor = target => target instanceof Element ? target.closest('[data-help-trigger]') : null;
function token(node, id, add) { const values = new Set((node.getAttribute('aria-describedby') || '').split(/\s+/).filter(Boolean)); add ? values.add(id) : values.delete(id); if (values.size) node.setAttribute('aria-describedby', [...values].join(' ')); else node.removeAttribute('aria-describedby'); }
function labelTrigger(trigger, topic) { trigger.setAttribute('aria-label', catalogue.labels.help.replace('{topic}', topic.title)); }
export function enhanceHelp(host) {
  if (!host?.isConnected || hosts.has(host)) return;
  const topic = catalogue.topics[host.dataset.help]; if (!topic) return;
  const fallback = host.querySelector('details');
  const trigger = el('button', null, 'fa-info-trigger'); trigger.type='button';
  trigger.dataset.helpTrigger = host.dataset.help; trigger.setAttribute('aria-expanded', 'false'); trigger.setAttribute('aria-haspopup', 'dialog');
  const glyph = el('span', 'i', 'fa-info-glyph'); glyph.setAttribute('aria-hidden', 'true'); trigger.append(glyph); labelTrigger(trigger, topic);
  for (const stale of hosts.keys()) if (!stale.isConnected) { hosts.delete(stale); }
  const nativeDescription = host.querySelector('[data-help-description]');
  if (nativeDescription) nativeDescription.hidden = true;
  const description = el('span', topic.tip, 'sr-only'); host.append(description);
  description.id ||= `fa-context-description-${++sequence}`;
  description.dataset.helpDescription = ''; description.textContent = topic.tip;
  trigger.setAttribute('aria-describedby', description.id);
  if (fallback) { fallback.open = false; fallback.hidden = true; }
  host.append(trigger); hosts.set(host, {trigger, description, fallback, nativeDescription});
  describeField(host.closest('.field,.ws-field'), description.id);
}
function describeField(field, id) {
  if (!field) return;
  for (const control of field.querySelectorAll('input,textarea,select')) token(control, id, true);
}
export function releaseHelp(host) {
  if (!host) return;
  for (const node of pending) if (node === host || host.contains(node) || !node.isConnected) pending.delete(node);
  if (active && (host.contains(active.trigger) || host === active.trigger)) closeHelp();
  for (const [node, entry] of hosts) if (node === host || host.contains(node) || !node.isConnected) {
    describeRemove(node, entry.description.id); entry.trigger.remove(); entry.description.remove(); if (entry.nativeDescription) entry.nativeDescription.hidden = false; if (entry.fallback) entry.fallback.hidden = false; hosts.delete(node);
  }
}
function describeRemove(host, id) { const field=host.closest('.field,.ws-field'); if (field) for (const node of field.querySelectorAll('input,textarea,select')) token(node,id,false); }
export function createHelp(id) {
  const topic = catalogue.topics[id];
  const host = el('div', null, 'fa-context-source'); host.dataset.help = id;
  if (!topic) { pending.add(host); return host; }
  const fallback=el('details',null,'fa-context-fallback'), summary=el('summary',null,'fa-info-trigger');
  summary.setAttribute('aria-label',catalogue.labels.help.replace('{topic}',topic.title)); summary.append(el('span','i','fa-info-glyph'));
  const content=el('div',null,'fa-context-basic'); content.append(el('strong',topic.title),el('p',topic.tip),el('p',topic.body));
  const docs=link(catalogue.labels.docs,topic.docs); if(docs)content.append(docs);
  fallback.append(summary,content);host.append(fallback);
  // The authored workspace attaches this node synchronously, before the microtask.
  queueMicrotask(()=>enhanceHelp(host));return host;
}
export function configureHelp(json) {
  let next; try { next=JSON.parse(json); } catch { return; }
  if (!next?.topics || !next.manuals || !next.labels) return;
  if (json === lastConfiguration) return;
  lastConfiguration=json; catalogue=next;
  for (const host of pending) {
    if (!host.isConnected) { pending.delete(host); continue; }
    const id=host.dataset.help; if(!catalogue.topics[id])continue;
    const ready=createHelp(id); host.replaceChildren(...ready.childNodes); pending.delete(host); enhanceHelp(host);
  }
  for(const [host,entry]of hosts) {
    if(!host.isConnected){hosts.delete(host);continue;}
    const topic=catalogue.topics[host.dataset.help];if(!topic)continue;
    labelTrigger(entry.trigger,topic);entry.description.textContent=topic.tip;
  }
  if(active) { const controls=[...active.surface.querySelectorAll('button,a[href]')], index=controls.indexOf(document.activeElement); render(active.mode, false); if(index>=0)active?.surface.querySelectorAll('button,a[href]')[index]?.focus({preventScroll:true}); }
  if(!listeners)install();
}
export function closeHelp(restore = false) {
  clearTimeout(hoverTimer); clearTimeout(leaveTimer); hoverTimer=leaveTimer=0;
  cancelAnimationFrame(frame);frame=0;
  const previous=active; active=null; if(!previous)return;
  const focused=previous.surface.contains(document.activeElement);
  previous.events.abort();previous.resize?.disconnect();
  token(previous.trigger,previous.surface.id,false);
  previous.trigger.setAttribute('aria-expanded','false');previous.trigger.removeAttribute('aria-controls');
  try{if(previous.surface.matches(':popover-open'))previous.surface.hidePopover();}catch{/* Older browsers use a positioned portal. */}
  previous.surface.remove();
  if(restore&&focused&&previous.trigger.isConnected)previous.trigger.focus({preventScroll:true});
}
function show(trigger, mode) {
  const topic=catalogue.topics[trigger.dataset.helpTrigger]; if(!topic || !trigger.isConnected)return;
  if(active?.trigger===trigger&&active.mode==='popover'&&mode==='tooltip')return;
  closeHelp();
  if(mode==='tooltip'&&document.querySelector('.driver-active'))return;
  if(mode==='popover')tell({action:'pause'});
  const surface=el('div',null,'fa-context-surface');surface.id=`fa-context-surface-${++sequence}`;
  const events=new AbortController();active={trigger,topic:trigger.dataset.helpTrigger,surface,mode,events};
  // Keep DOM order and modal ancestry; the native top layer escapes clipping.
  const native=typeof surface.showPopover==='function';if(native)surface.setAttribute('popover','manual');
  const owner=native?trigger.parentElement:trigger.closest('dialog,[role="dialog"],[role="alertdialog"]')||document.body;
  owner.append(surface);active.native=native;
  render(mode,false);
  if(native)try{surface.showPopover();}catch{surface.removeAttribute('popover');active.native=false;}
  surface.addEventListener('pointerenter',()=>clearTimeout(leaveTimer),{signal:events.signal});
  surface.addEventListener('pointerleave',()=>scheduleLeave(),{signal:events.signal});
  window.addEventListener('resize',schedulePosition,{signal:events.signal});
  document.addEventListener('scroll',schedulePosition,{capture:true,passive:true,signal:events.signal});
  for(const name of ['resize','scroll'])window.visualViewport?.addEventListener(name,schedulePosition,{passive:true,signal:events.signal});
  if(typeof ResizeObserver==='function'){active.resize=new ResizeObserver(schedulePosition);active.resize.observe(trigger);active.resize.observe(surface);}
  position();
}
function render(mode, focus) {
  if(!active)return;const manual=active.manual&&catalogue.manuals[active.manual]; const topic=manual?{title:manual.title,manual:active.manual,docs:manual.sources[0]}:catalogue.topics[active.topic];if(!topic){closeHelp();return;}
  const {surface,trigger}=active;active.mode=mode;surface.dataset.mode=mode;surface.replaceChildren();
  surface.setAttribute('role',mode==='tooltip'?'tooltip':'dialog');surface.removeAttribute('aria-modal');
  if(mode==='tooltip'){
    surface.removeAttribute('aria-label');surface.append(el('p',topic.tip));token(trigger,surface.id,true);
  }else{
    token(trigger,surface.id,false);surface.setAttribute('aria-label',topic.title);trigger.setAttribute('aria-expanded','true');trigger.setAttribute('aria-controls',surface.id);
    const head=el('div',null,'fa-context-head');head.append(el('strong',topic.title),button('×',()=>closeHelp(true),'fa-context-close'));
    head.lastChild.setAttribute('aria-label',catalogue.labels.close);surface.append(head);
    if(mode==='manual'){
      const guide=catalogue.manuals[topic.manual];if(!guide)return;
      if(!active.manual)surface.append(button(catalogue.labels.back,()=>render('popover',true)));surface.append(el('p',guide.prerequisites));
      const steps=el('ol',null,'fa-manual-steps');for(const step of guide.steps)steps.append(el('li',step));surface.append(steps);if(guide.example)surface.append(el('pre',guide.example,'fa-context-example'));surface.append(el('h4',catalogue.labels.verify),el('p',guide.verify),el('p',guide.limit,'fa-context-caution'));
    }else{
      surface.append(el('p',topic.body));if(topic.example)surface.append(el('span',catalogue.labels.example,'fa-context-meta'),el('code',topic.example,'fa-context-example'));
      if(topic.caution)surface.append(el('p',topic.caution,'fa-context-caution'));
    }
    const footer=el('div',null,'fa-context-foot');
    if(mode!=='manual'&&topic.manual)footer.append(button(catalogue.labels.manual,()=>{
      if(trigger.closest('dialog,[role="dialog"],[role="alertdialog"]')){render('manual',true);position();}
      else{const id=topic.manual;closeHelp();tell({action:'manual',id});}
    }));
    const docs=link(catalogue.labels.docs,topic.docs);if(docs)footer.append(docs);surface.append(footer);
    if(focus)surface.querySelector('button')?.focus({preventScroll:true});
  }
  schedulePosition();
}
function schedulePosition(){if(!active||frame)return;frame=requestAnimationFrame(()=>{frame=0;position();});}
function position(){
  if(!active)return;const{trigger,surface}=active;const rect=trigger.getBoundingClientRect();
  if(!trigger.isConnected||!rect.width||!rect.height){closeHelp();return;}
  const vv=window.visualViewport, left=vv?.offsetLeft||0,top=vv?.offsetTop||0,width=vv?.width||innerWidth,height=vv?.height||innerHeight,gap=10,gutter=12;
  surface.style.maxWidth=`${Math.max(0,width-2*gutter)}px`;
  surface.style.maxHeight=`${Math.max(0,height-2*gutter)}px`;
  const size=surface.getBoundingClientRect();
  const field=trigger.closest('.field,.ws-field--help,.ws-field');
  const avoid=field?.getBoundingClientRect()||rect;
  const below=top+height-avoid.bottom-gap-gutter,above=avoid.top-top-gap-gutter;
  const rightRoom=left+width-avoid.right-gap-gutter,leftRoom=avoid.left-left-gap-gutter;
  const side=field&&width>=700&&(rightRoom>=size.width||leftRoom>=size.width);
  const up=!side&&below<size.height&&above>below;
  const available=side?height-2*gutter:Math.max(0,up?above:below);
  surface.style.maxHeight=`${Math.max(48,Math.min(height-2*gutter,available))}px`;
  const h=surface.getBoundingClientRect().height;
  const preferredX=side?(rightRoom>=size.width?avoid.right+gap:avoid.left-gap-size.width):rect.left;
  let x=Math.max(left+gutter,Math.min(preferredX,left+width-size.width-gutter));
  let y=Math.max(top+gutter,Math.min(side?rect.top:up?avoid.top-gap-h:avoid.bottom+gap,top+height-h-gutter));
  // Fixed positioning in old browsers can be relative to a transformed drawer.
  if(!active.native)for(let parent=surface.parentElement;parent&&parent!==document.body;parent=parent.parentElement){
    const style=getComputedStyle(parent);if(style.transform!=='none'||style.filter!=='none'||style.perspective!=='none'){
      const bounds=parent.getBoundingClientRect();x-=bounds.left;y-=bounds.top;break;
    }
  }
  surface.style.left=`${x}px`;surface.style.top=`${y}px`;surface.dataset.side=side?'side':up?'above':'below';
}
function scheduleLeave(){clearTimeout(hoverTimer);if(active?.mode==='tooltip'){clearTimeout(leaveTimer);leaveTimer=setTimeout(()=>closeHelp(),180);}}
function install(){
  listeners=new AbortController();const signal=listeners.signal;
  document.addEventListener('pointerover',event=>{
    if(event.pointerType==='touch'||!matchMedia('(hover: hover) and (pointer: fine)').matches)return;
    const trigger=triggerFor(event.target);if(!trigger||trigger.contains(event.relatedTarget))return;
    clearTimeout(leaveTimer);clearTimeout(hoverTimer);
    if(active?.mode==='popover'||active?.mode==='manual')return;
    hoverTimer=setTimeout(()=>show(trigger,'tooltip'),350);
  },{signal});
  document.addEventListener('pointerout',event=>{const trigger=triggerFor(event.target);if(trigger&&!trigger.contains(event.relatedTarget)&&!active?.surface.contains(event.relatedTarget))scheduleLeave();},{signal});
  document.addEventListener('focusin',event=>{const trigger=triggerFor(event.target);if(trigger&&(!active||active.mode==='tooltip'))show(trigger,'tooltip');else if(active?.mode==='tooltip'&&!active.surface.contains(event.target))closeHelp();},{signal});
  document.addEventListener('click',event=>{
    const trigger=triggerFor(event.target);
    if(trigger){event.preventDefault();event.stopPropagation();if(active?.trigger===trigger&&active.mode!=='tooltip')closeHelp(true);else show(trigger,'popover');return;}
    if(active&&!active.surface.contains(event.target))closeHelp();
  },{capture:true,signal});
  document.addEventListener('keydown',event=>{
    if(!active)return;
    const within=active.surface.contains(event.target)||event.target===active.trigger;
    if(event.key==='Escape'){
      closeHelp(within);if(within){event.preventDefault();event.stopImmediatePropagation();}return;
    }
    if(event.key==='Tab'&&active.mode!=='tooltip'&&event.target===active.trigger&&!event.shiftKey){const first=active.surface.querySelector('button,a[href]');if(first){event.preventDefault();first.focus();}}
  },{capture:true,signal});
  document.addEventListener('toggle',event=>{if(event.target instanceof HTMLDialogElement&&event.target.open&&active&&!event.target.contains(active.trigger))closeHelp();},{capture:true,signal});
  window.addEventListener('flarearc-context-dismiss',()=>closeHelp(),{signal});
  document.addEventListener('submit',event=>{if(event.target.matches?.('form[action="/auth/logout"]'))closeHelp();},{capture:true,signal});
}
export function disposeHelp(){closeHelp();lastConfiguration=null;pending.clear();listeners?.abort();listeners=null;for(const host of [...hosts.keys()])releaseHelp(host);catalogue={topics:{},manuals:{},labels:{}};}

export function showManualAt(trigger, id) {
  const guide=catalogue.manuals[id];if(!guide||!trigger?.isConnected)return;
  const topic=Object.keys(catalogue.topics).find(key=>catalogue.topics[key].manual===id);
  if(!topic)return;
  const previous=trigger.dataset.helpTrigger;trigger.dataset.helpTrigger=topic;
  show(trigger,'popover');if(previous)trigger.dataset.helpTrigger=previous;else delete trigger.dataset.helpTrigger;
  if(active){active.manual=id;render('manual',true);position();}
}
