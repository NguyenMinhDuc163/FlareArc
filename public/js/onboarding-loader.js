// Stable, tiny WASM import. Driver and its stylesheet load only after an explicit Start.
let modulePromise, current = null, disabled = false;
const version = () => document.querySelector('meta[name="asset-ver"]')?.content || '';
const tell = (step, action) => window.dispatchEvent(new CustomEvent('flarearc-guidance', { detail: JSON.stringify({ run:step.run, epoch:step.epoch, generation:step.generation, action }) }));
export function captureGuidance() { return current && !current.disposed ? {run:current.step.run,epoch:current.step.epoch,generation:current.step.generation,guide:current.step.guide} : null; }
export function guidanceDialogBusy() { return !!document.querySelector('[role="alertdialog"], [role="dialog"], dialog[open]'); }
function stylesheet() {
  let link = document.querySelector('link[data-fa-guidance-style]');
  if (link) return Promise.resolve();
  return new Promise((resolve, reject) => {
    link = document.createElement('link'); link.rel = 'stylesheet'; link.dataset.faGuidanceStyle = '';
    link.href = `/js/onboarding.css?v=${encodeURIComponent(version())}`;
    link.onload = resolve; link.onerror = () => { link.remove(); reject(new Error('Guidance stylesheet unavailable')); };
    document.head.append(link);
  });
}
export function renderGuidance(json) {
  let step; try { step = JSON.parse(json); } catch { return; }
  stopGuidance();
  closeContextHelp();
  const token = { step, disposed: false, controller: null, focus: document.activeElement };
  current = token;
  if (disabled) { tell(step, 'missing'); return; }
  modulePromise ||= Promise.all([import(`/js/onboarding.js?v=${encodeURIComponent(version())}`), stylesheet()]).then(([module]) => module);
  modulePromise.then(module => {
    if (current === token && !token.disposed) token.controller = module.show(step, action => {
      if (current === token && !token.disposed) tell(step, action);
    });
  }).catch(() => { disabled = true; modulePromise = null; if (current === token && !token.disposed) tell(step, 'missing'); });
}
export function stopGuidance() {
  const token = current; current = null;
  if (token) { token.disposed = true; try { token.controller?.stop(); } catch { /* Renderer failure never blocks the application. */ } }
}
export function describeGuidanceField(host, id) {
  for (const control of host.querySelectorAll('input,select,textarea')) {
    const ids = new Set((control.getAttribute('aria-describedby') || '').split(/\s+/).filter(Boolean));
    ids.add(id); control.setAttribute('aria-describedby', [...ids].join(' '));
  }
}
export function retryGuidance() { disabled = false; modulePromise = null; }
let helpFocus = null, helpObserver = null, helpKeyboard = null;
export function guidanceHelpFocus(open) {
  helpObserver?.disconnect(); helpObserver = null;
  helpKeyboard?.abort(); helpKeyboard = null;
  if (open) {
    helpFocus = document.activeElement;
    helpKeyboard = new AbortController();
    document.addEventListener('keydown', event => {
      if (event.key !== 'Tab' || document.querySelector('[role="alertdialog"],dialog[open]')) return;
      const panel = document.querySelector('.fa-onboarding-help')?.closest('[role="dialog"]');
      if (!panel) return;
      const controls = [...panel.querySelectorAll('button:not([disabled]),a[href],input:not([disabled]),select:not([disabled]),textarea:not([disabled]),summary')].filter(node => node.getClientRects().length);
      const first = controls[0], last = controls.at(-1);
      if (!first) return;
      if (!panel.contains(document.activeElement) || event.shiftKey && document.activeElement === first) { event.preventDefault(); (event.shiftKey ? last : first).focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    }, {signal:helpKeyboard.signal});
    helpObserver = new MutationObserver(() => {
      if (document.querySelector('[role="alertdialog"],dialog[open]')) window.dispatchEvent(new CustomEvent('flarearc-guidance', {detail:JSON.stringify({action:'help_close'})}));
    });
    helpObserver.observe(document.body,{childList:true,subtree:true,attributes:true,attributeFilter:['open']});
  } else {
    const previous=helpFocus; helpFocus=null;
    if (previous?.isConnected && !guidanceDialogBusy()) previous.focus?.({preventScroll:true});
  }
}

// Separate from Driver: this small module enhances native reference disclosures.
let contextPromise = null, contextModule = null, contextEpoch = 0, contextJson = null;
function contextHelp() {
  contextPromise ||= import(`/js/contextual-help.js?v=${encodeURIComponent(version())}`).then(module => { contextModule = module; return module; }).catch(error => { contextPromise = null; throw error; });
  return contextPromise;
}
export function configureContextHelp(json) {
  contextJson = json; const epoch = contextEpoch;
  contextHelp().then(module => { if (epoch === contextEpoch && contextJson) module.configureHelp(contextJson); }).catch(() => {});
}
export function enhanceContextHelp(host) {
  const epoch = contextEpoch;
  contextHelp().then(module => { if(epoch === contextEpoch && host.isConnected && contextJson) { module.configureHelp(contextJson); module.enhanceHelp(host); } }).catch(() => {});
}
export function releaseContextHelp(host) { contextModule?.releaseHelp(host); }
export function closeContextHelp() { contextModule?.closeHelp(); }
export function disposeContextHelp() { contextEpoch++; contextJson = null; contextModule?.disposeHelp(); }
export function focusManualDetail() { requestAnimationFrame(() => (document.querySelector('.fa-onboarding-help [data-manual-detail]') || document.querySelector('.fa-onboarding-help input[type=search]'))?.focus({preventScroll:true})); }

export function showContextManualAt(host,id) { contextHelp().then(module=>{if(host.isConnected)module.showManualAt(host,id);}).catch(()=>{}); }

// These are navigation controls, never business actions. Native anchors keep existing guards.
document.addEventListener('click',event=>{
  const launch=event.target.closest?.('[data-guide-launch]');
  // Always close picker on guide launch click — same-route launch calls preventDefault but still needs close.
  if(launch) launch.closest('[data-guide-picker]')?.removeAttribute('open');
  for(const menu of document.querySelectorAll('[data-guide-picker][open]')) if(!menu.contains(event.target))menu.removeAttribute('open');
});
document.addEventListener('keydown',event=>{if(event.key==='Escape'){const menu=document.querySelector('[data-guide-picker][open]');if(menu){menu.removeAttribute('open');menu.querySelector('summary')?.focus();event.preventDefault();event.stopPropagation();}}});

window.addEventListener('flarearc-guide-receipt',event=>{if(event.detail && typeof event.detail==='object')event.detail.receipt=captureGuidance();});
export function guidanceZonesChanged(){window.dispatchEvent(new Event('flarearc-zones-changed'));}
