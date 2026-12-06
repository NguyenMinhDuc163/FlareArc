import { driver } from 'driver.js';
import 'driver.js/dist/driver.css';

// Presentation only. Every event carries the current run/step epoch; no field values leave this module.
const visible = node => node?.isConnected && node.getClientRects().length > 0 && getComputedStyle(node).visibility !== 'hidden';
const anchorName = value => typeof value === 'string' && /^[a-z][a-z0-9.-]{0,100}$/.test(value);
const sensitive = node => !!node?.closest('.monaco-editor,.xterm,[data-guide-private]');
export function show(step, notify) {
  let stopped = false, target = null, surface = null, halo = null, spotlight = null;
  let mutation = null, size = null, frame = 0, deadline = 0, timer = 0, transitioning = false;
  let composing = false, touched = false, triggered = false, usedFallback = false, announced = '', suspended = false;
  let pointer = null;
  const abort = new AbortController(), priorFocus = document.activeElement;
  const mode = step.advance?.kind || 'next';
  const report = action => { if (!stopped) notify(action); };
  const find = name => {
    if (!anchorName(name)) return null;
    const nodes = [...document.querySelectorAll(`[data-tour="${name}"]`)].filter(visible);
    // Repeated resource controls are not resolved by picking the first resource.
    const active = nodes.filter(node => !node.closest('[aria-hidden="true"],[inert]'));
    if (active.length === 1) return active[0];
    const dialogs = active.filter(node => node.closest('dialog[open],[role="dialog"],[role="alertdialog"]'));
    if (dialogs.length === 1) return dialogs[0];
    if (active.length > 1 && active.every(node => node.matches('[data-tour-choice]'))) { const group=active[0].closest('[data-tour-list]'); return group && active.every(node=>node.closest('[data-tour-list]')===group) ? group : null; }
    return null;
  };
  const emitOnce = action => { if (announced !== action) { announced = action; report(action); } };
  function stop() {
    if (stopped) return; stopped = true;
    clearTimeout(timer); cancelAnimationFrame(frame); abort.abort(); mutation?.disconnect(); size?.disconnect();
    removePointer();
    halo?.classList.remove('fa-guide-target'); surface?.remove();
    const old = spotlight; spotlight = null; old?.destroy();
    if (priorFocus?.isConnected && document.activeElement === document.body && !priorFocus.matches('input,textarea,select') && !sensitive(priorFocus)) priorFocus.focus?.({preventScroll:true});
  }
  function close() { report('close'); stop(); }
  function destroyVisual() {
    removePointer();
    halo?.classList.remove('fa-guide-target'); halo = null;
    surface?.remove(); surface = null; size?.disconnect();
    const old = spotlight; spotlight = null;
    transitioning = true; old?.destroy(); transitioning = false;
  }
  const modal = node => node?.closest('dialog[open],[role="dialog"],[role="alertdialog"]');
  function blocked(node) {
    const layers = [...document.querySelectorAll('dialog[open],[role="dialog"],[role="alertdialog"]')]
      .filter(el => visible(el) && !el.matches('[data-fa-guide],[data-fa-coachmark],.fa-context-surface') && !el.closest('[data-fa-guide]'));
    const native = layers.filter(el => el.matches('dialog[open]'));
    const top = native.at(-1) || layers.at(-1);
    const help = document.querySelector('.fa-context-surface:not([hidden])');
    return !!(help && visible(help) || top && !top.contains(node) || document.visibilityState === 'hidden' || suspended);
  }
  function make(tag, cls, text) { const node = document.createElement(tag); if (cls) node.className = cls; if (text) node.textContent = text; return node; }
  function button(text, action, cls='btn btn--ghost btn--sm') {
    const node = make('button',cls,text); node.type='button'; node.addEventListener('click',action,{signal:abort.signal}); return node;
  }
  function controlsValid(node) {
    const controls = node.matches('input,select,textarea') ? [node] : [...node.querySelectorAll('input:not([type=hidden]),select,textarea')];
    if (!controls.length) return false;
    // Never inspect passwords, file input, editor content, terminal buffers or credentials.
    if (controls.some(c => c.matches('[type=password],[type=file]') || sensitive(c) || c.closest('[data-guide-private]'))) return false;
    return controls.every(c => c.disabled || c.type === 'checkbox' || c.validity.valid && c.getAttribute('aria-invalid') !== 'true' && c.value.trim().length > 0);
  }
  function actionTarget(event) { return event.target instanceof Element && target && (target.contains(event.target) || target === event.target); }
  function selectReady() { return !!target && (target.matches('select') ? controlsValid(target) : target.querySelector('select') ? controlsValid(target) : !!target.querySelector('[aria-pressed="true"],[aria-selected="true"],[data-guide-selected="true"]')) && (!step.advance.target || visible(find(step.advance.target))); }

  // ── Live Next button state ──────────────────────────────────────────────────
  // Open / Select modes: Next is ALWAYS enabled — guide is a walkthrough, not a form gate.
  // User can click Next to browse ahead even without performing the suggested action.
  // Only Commit (form input required) and Outcome (waiting for API) remain gated.
  function nextShouldBeDisabled() {
    if (mode === 'outcome') return true; // always disabled — API response drives progress
    if (mode === 'commit') return !target || !controlsValid(target); // form must be valid
    return false; // next, external, open, select → always enabled
  }
  function updateNextState() {
    if (!surface) return;
    const btn = surface.querySelector('.fa-guide-next');
    // Only Commit mode has a live-updating disabled state.
    // Outcome is always disabled (set in build). Open/Select are always enabled.
    if (!btn || mode !== 'commit') return;
    const shouldDisable = nextShouldBeDisabled();
    if (btn.disabled !== shouldDisable) {
      btn.disabled = shouldDisable;
      btn.setAttribute('aria-disabled', String(shouldDisable));
    }
    // Hint text for Commit: "fill the field to continue"
    const statusEl = surface.querySelector('.fa-guide-coachmark__status');
    if (statusEl) {
      const show = shouldDisable && !!step.actHere;
      statusEl.style.display = show ? '' : 'none';
      if (show) statusEl.textContent = step.actHere;
    }
  }

  // ── Coachmark build ─────────────────────────────────────────────────────────
  function build(node, fallback) {
    destroyVisual(); target = node; usedFallback = fallback; touched = false;
    const host = modal(node) || document.body;
    surface = make('aside','fa-guide-coachmark'); surface.dataset.faGuide = ''; surface.setAttribute('role','region'); surface.setAttribute('aria-label',step.title);
    surface.setAttribute('popover','manual');

    // Top row: progress counter + close button
    const top = make('div','fa-guide-coachmark__top');
    top.append(make('span','fa-guide-coachmark__progress',`${step.index+1}/${step.count}`));
    const dismiss = button('×',close,'fa-guide-coachmark__close'); dismiss.setAttribute('aria-label',step.close); top.append(dismiss);

    // Title + body
    const title = make('h3','',step.setup?.title || (fallback ? step.openNeeded : step.title));
    const body = make('p','',step.setup?.body || (fallback ? step.openHint : step.body));
    body.setAttribute('aria-live','polite');
    surface.append(top, title, body);

    // ── Action footer ──────────────────────────────────────────────────────
    // Layout: [Back?] [SetupGuide?] [Skip (margin-right:auto)] [External?] [Next]
    // Skip is secondary/ghost. Next is primary. Skip's margin pushes Next to the right.
    const actions = make('div','fa-guide-coachmark__actions');

    // Back button (optional, from step 2 onward)
    if (step.index > 0) {
      actions.append(button(step.back, () => report('back'), 'btn btn--ghost btn--sm'));
    }

    // Setup-guide branch button (prepended left when a prerequisite is unmet)
    const branch = step.setup?.guide || node.dataset.guideBlocker;
    if (branch && /^setup\.[a-z-]+$/.test(branch)) {
      actions.prepend(button(step.guideSetup, () => report(`setup:${branch}`), 'btn btn--ghost btn--sm'));
    }

    if (!fallback && !step.setup) {
      // Skip button — ghost, pushes Next right via CSS margin-right:auto
      const skipBtn = button(step.skip, () => report('skip'), 'btn btn--ghost btn--sm fa-guide-skip');
      actions.append(skipBtn);

      // External link (for external mode; sits between Skip and Next)
      if (step.externalHref && mode === 'external') {
        const link = make('a', 'btn btn--secondary btn--sm', step.openExternal);
        link.href = step.externalHref; link.target = '_blank'; link.rel = 'noopener noreferrer';
        actions.append(link);
      }

      // Next / Done button — ALWAYS present, primary, may be initially disabled
      const isFinal = step.index + 1 === step.count;
      const nextLabel = isFinal ? (step.done || step.next) : step.next;
      const disabled = nextShouldBeDisabled();

      const nextClick = () => {
        if (composing) return;
        // Open and Select: Next always works — tour browsing doesn't require completing the action.
        // The auto-advance event (user clicking the highlighted control) still fires normally.
        if (['next', 'external', 'open', 'select'].includes(mode)) { report('next'); return; }
        // Commit: only advance when form is valid (this IS a real form gate)
        if (mode === 'commit' && controlsValid(target)) { report('ui'); return; }
        // Outcome: button is disabled; this won't be reached
      };

      const nextBtn = button(nextLabel, nextClick, 'btn btn--primary btn--sm fa-guide-next');
      nextBtn.dataset.guideNext = '';
      nextBtn.disabled = disabled;
      nextBtn.setAttribute('aria-disabled', String(disabled));
      actions.append(nextBtn);
    }

    surface.append(actions);

    // Status hint: outcome mode shows waiting/actHere; commit shows hint when field empty.
    // Open/Select modes no longer show hints since Next is always enabled.
    if (!fallback && !step.setup) {
      let hintText = '';
      if (mode === 'outcome') {
        hintText = step.pending ? step.waiting : step.actHere;
      } else if (mode === 'commit' && nextShouldBeDisabled()) {
        hintText = step.actHere; // "Fill the field to continue"
      }
      if (hintText) {
        const status = make('span','fa-guide-coachmark__status',hintText);
        status.setAttribute('role','status'); surface.append(status);
      }
    }

    host.append(surface);
    try { surface.showPopover?.(); } catch { /* positioned nonmodal fallback */ }
    if (!sensitive(node)) { halo = node; halo.classList.add('fa-guide-target'); }
    const inputFocus = document.activeElement?.matches('input,textarea,select') || sensitive(document.activeElement);
    if (step.presentation === 'spotlight' && host === document.body && !inputFocus && innerWidth > 768) {
      const instance = driver({animate:!matchMedia('(prefers-reduced-motion: reduce)').matches,duration:180,overlayOpacity:.26,stagePadding:7,stageRadius:8,
        allowClose:true,allowKeyboardControl:false,disableActiveInteraction:false,smoothScroll:false,scrollIntoView:false,focus:'none',
        onDestroyed:()=>{if(!stopped&&!transitioning&&spotlight===instance)close();}});
      spotlight=instance;spotlight.highlight({element:node});
    }
    size ||= new ResizeObserver(schedule); size.observe(node); size.observe(surface);
    const rect=node.getBoundingClientRect(), vp=window.visualViewport;
    if (!inputFocus && (rect.bottom < 0 || rect.top > (vp?.height || innerHeight))) node.scrollIntoView({block:'center',behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'instant':'smooth'});
    makePointer(node); emitOnce('shown'); place();
  }

  function place() {
    if (!surface || !visible(target)) { if (pointer) pointer.style.opacity = '0'; return; }
    const vp=window.visualViewport, left=(vp?.offsetLeft||0)+10, top=(vp?.offsetTop||0)+10, right=left+(vp?.width||innerWidth)-20, bottom=top+(vp?.height||innerHeight)-20;
    surface.hidden=false;
    const r=target.getBoundingClientRect(); surface.style.maxWidth=`${Math.min(332,right-left)}px`; surface.style.maxHeight=`${bottom-top}px`;
    const box=surface.getBoundingClientRect(); let x=r.right+12,y=r.top,side='right';
    if(x+box.width>right) {x=r.left-box.width-12;side='left';}
    if(x<left) {x=Math.max(left,Math.min(r.left,right-box.width));y=r.bottom+12;side='below';if(y+box.height>bottom) {y=r.top-box.height-12;side='above';}}
    if(y<top || box.height>bottom-top || innerWidth<480 && side==='left') {x=left;y=bottom-box.height;side='sheet';}
    if (x < r.right && x + box.width > r.left && y < r.bottom && y + box.height > r.top) {
      const above=r.top-top-12,below=bottom-r.bottom-12;
      if(Math.max(above,below)>=112){const room=Math.max(above,below);surface.style.maxHeight=`${room}px`;y=above>=below?top:r.bottom+12;side=above>=below?'above':'below';}
      else if(document.activeElement?.matches('input,textarea,select')){surface.hidden=true;return;}
    }
    surface.dataset.side=side;
    surface.style.left=`${Math.round(Math.max(left,Math.min(x,right-box.width)))}px`;
    surface.style.top=`${Math.round(Math.max(top,Math.min(y,bottom-Math.min(box.height,parseFloat(surface.style.maxHeight)||box.height))))}px`;
    spotlight?.refresh();
    // Live-update the Next button disabled state without rebuilding the coachmark
    updateNextState();
    placePointer();
  }


  // ── Guidance Pointer ─────────────────────────────────────────────────────
  // Adaptive animated cue that points toward the action target.
  // Uses pure CSS animation; no JS loops. pointer-events:none throughout.
  // dir = placement SIDE ('left'|'right'|'above'|'below'). Arrow points TOWARD target.
  const PTR_SZ = 36, PTR_GAP = 10, PTR_ROOM = 48;

  function ptrKind(node) {
    if (!node || mode === 'outcome' || usedFallback || sensitive(node)) return null;
    if (node.matches('input[type=file]') || node.querySelector('input[type=file]')) return 'file';
    if (node.matches('input[type=checkbox],input[type=radio]') || node.querySelector('input[type=checkbox],input[type=radio]')) return 'check';
    if (node.matches('.tag-input') || node.querySelector('.tag-input__field,.tag-input')) return 'tag';
    if (node.matches('textarea') || node.querySelector('textarea')) return 'textarea';
    if (node.matches('input:not([type=checkbox]):not([type=radio]):not([type=file])') || node.querySelector('input:not([type=checkbox]):not([type=radio]):not([type=file])')) return 'input';
    if (node.matches('select') || node.querySelector('select') || ['combobox','listbox'].includes(node.getAttribute('role')||'')) return 'select';
    if (node.matches('[role=tab]') || (node.matches('button') && !!node.closest('[role=tablist],.tabs'))) return 'tab';
    return 'button';
  }

  function ptrDir(r) {
    const c = surface ? surface.getBoundingClientRect() : null;
    const vp = window.visualViewport||{}, L=vp.offsetLeft||0, T=vp.offsetTop||0, W=vp.width||innerWidth, H=vp.height||innerHeight;
    const sp = { right:L+W-r.right, left:r.left-L, below:T+H-r.bottom, above:r.top-T };
    const dirs = ['left','right','above','below'].filter(d => sp[d] >= PTR_ROOM);
    if (!dirs.length) return 'left';
    if (!c) return dirs.sort((a,b) => sp[b]-sp[a])[0];
    function overlaps(d) {
      let px,py;
      if(d==='right')  { px=r.right+PTR_GAP;             py=r.top+(r.height-PTR_SZ)/2; }
      else if(d==='left')  { px=r.left-PTR_GAP-PTR_SZ;   py=r.top+(r.height-PTR_SZ)/2; }
      else if(d==='below') { px=r.left+(r.width-PTR_SZ)/2; py=r.bottom+PTR_GAP; }
      else                 { px=r.left+(r.width-PTR_SZ)/2; py=r.top-PTR_GAP-PTR_SZ; }
      return px<c.right+4 && px+PTR_SZ>c.left-4 && py<c.bottom+4 && py+PTR_SZ>c.top-4;
    }
    const clear = dirs.filter(d => !overlaps(d));
    return (clear.length ? clear : dirs).sort((a,b) => sp[b]-sp[a])[0];
  }

  function ptrSVG(kind, dir) {
    const A = 'viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"';
    const hand = '<path d="M6 9V5a2 2 0 0 1 4 0v4"/><path d="M10 9V7a2 2 0 0 1 4 0v2"/><path d="M14 9a2 2 0 0 1 4 0v4a7 7 0 0 1-14 0v-2a2 2 0 0 1 4 0"/>';
    const arrows = {
      right: '<path d="M19 12H5"/><path d="m12 19-7-7 7-7"/>',
      left:  '<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>',
      below: '<path d="M12 19V5"/><path d="m5 12 7-7 7 7"/>',
      above: '<path d="M12 5v14"/><path d="m19 12-7 7-7-7"/>',
    };
    const useArrow = kind==='input'||kind==='textarea'||kind==='tag'||kind==='select';
    return `<svg ${A}>${useArrow ? (arrows[dir]||arrows.left) : hand}</svg>`;
  }

  function makePointer(node) {
    removePointer();
    const kind = ptrKind(node);
    if (!kind) return;
    pointer = document.createElement('div');
    pointer.className = 'fa-guide-pointer';
    pointer.setAttribute('aria-hidden', 'true');
    pointer.dataset.kind = kind;
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) pointer.dataset.static = '';
    pointer.innerHTML = ptrSVG(kind, 'left');
    document.body.appendChild(pointer);
  }

  function removePointer() { pointer?.remove(); pointer = null; }

  function placePointer() {
    if (!pointer || !target || !visible(target)) { if (pointer) pointer.style.opacity = '0'; return; }
    if (surface?.hidden) { pointer.style.opacity = '0'; return; }
    const kind = pointer.dataset.kind;
    const focused = document.activeElement;
    if ((kind==='input'||kind==='textarea'||kind==='tag') && focused && target.contains(focused) && focused.matches('input,textarea')) {
      pointer.style.opacity = '0'; return;
    }
    const r = target.getBoundingClientRect();
    const dir = ptrDir(r);
    if (pointer.dataset.dir !== dir) { pointer.innerHTML = ptrSVG(kind, dir); pointer.dataset.dir = dir; }
    let x, y;
    if (dir==='right')       { x=r.right+PTR_GAP;              y=r.top+(r.height-PTR_SZ)/2; }
    else if (dir==='left')   { x=r.left-PTR_GAP-PTR_SZ;        y=r.top+(r.height-PTR_SZ)/2; }
    else if (dir==='below')  { x=r.left+(r.width-PTR_SZ)/2;    y=r.bottom+PTR_GAP; }
    else                     { x=r.left+(r.width-PTR_SZ)/2;    y=r.top-PTR_GAP-PTR_SZ; }
    const vp=window.visualViewport||{},L=vp.offsetLeft||0,T=vp.offsetTop||0,R=L+(vp.width||innerWidth),B=T+(vp.height||innerHeight);
    x=Math.max(L+4,Math.min(x,R-PTR_SZ-4));
    y=Math.max(T+4,Math.min(y,B-PTR_SZ-4));
    pointer.style.left=`${Math.round(x)}px`;
    pointer.style.top=`${Math.round(y)}px`;
    pointer.style.opacity='';
  }

  function schedule() { if (!stopped && !frame) frame=requestAnimationFrame(()=>{frame=0;resolve();}); }
  function resolve() {
    if(stopped) return;
    const ready=find(step.skipIf); if(ready?.dataset.guideReady==='true'){report('satisfied');return;}
    let node=find(step.anchor);
    const context=find(step.contextAnchor);
    const required=step.setup?.anchor&&find(step.setup.anchor);
    if(!node&&required)node=required;
    if(context && modal(context) && (!node || blocked(node)) && mode==='external')node=context;
    const expected=mode==='open'&&find(step.advance.target);
    if(expected && (triggered || !node || node.getAttribute('aria-selected')==='true'||node.getAttribute('aria-pressed')==='true'||node.dataset.active==='true'||modal(expected)&&modal(expected)!==modal(node))) {report('ui');return;}
    const fallback=!node && !step.pending && (find(step.setup?.anchor)||find(step.fallback)||find(step.contextAnchor));
    if ((node||fallback) && blocked(node||fallback)) {destroyVisual();emitOnce('suspended');deadline=0;clearTimeout(timer);return;}
    if (triggered && mode==='open' && visible(find(step.advance.target))) {report('ui');return;}
    if (node||fallback) {
      if(target && node && target!==node && !usedFallback && surface) {destroyVisual();report('target_changed');return;}
      clearTimeout(timer);deadline=0;
      if(target!==(node||fallback) || !surface || usedFallback===!!node) build(node||fallback,!node);
      else place();
      return;
    }
    destroyVisual(); target=null;
    if(suspended || document.visibilityState==='hidden') {deadline=0;clearTimeout(timer);emitOnce('suspended');return;}
    if(!deadline) {deadline=performance.now()+8000;clearTimeout(timer);timer=setTimeout(resolve,8000);emitOnce('resolving');}
    if(performance.now()>=deadline) {clearTimeout(timer);mutation?.disconnect();emitOnce('missing');}
  }
  document.addEventListener('click',event=>{
    if(!actionTarget(event)||event.defaultPrevented||usedFallback||step.setup) {if(actionTarget(event)&&usedFallback)schedule();return;}
    if(mode==='open') {triggered=true;requestAnimationFrame(()=>requestAnimationFrame(resolve));}
    if(mode==='select'&&!event.target.closest('select')) {requestAnimationFrame(()=>{if(target?.querySelector('[aria-pressed="true"],[aria-selected="true"],[data-guide-selected="true"]')&&(!step.advance.target||find(step.advance.target)))report('ui');});}
  },{signal:abort.signal});
  // Capture intent before Rust handlers capture their asynchronous Receipt.
  document.addEventListener('click',event=>{if(mode==='outcome'&&actionTarget(event)&&!usedFallback&&!step.setup&&!event.target.closest('[disabled]'))report('pending');},{capture:true,signal:abort.signal});
  document.addEventListener('click',event=>{if(mode==='outcome'&&event.target.closest?.('[data-guide-cancel]'))report('cancelled');},{capture:true,signal:abort.signal});
  document.addEventListener('submit',event=>{if(mode==='outcome'&&target&&event.target.contains(target)&&!usedFallback&&!step.setup)report('pending');},{capture:true,signal:abort.signal});
  document.addEventListener('input',event=>{if(actionTarget(event))touched=true;},{signal:abort.signal});
  document.addEventListener('compositionstart',event=>{if(actionTarget(event))composing=true;},{signal:abort.signal});
  document.addEventListener('compositionend',event=>{if(actionTarget(event))composing=false;},{signal:abort.signal});
  document.addEventListener('focusout',event=>{schedule();if(mode==='commit'&&touched&&!composing&&actionTarget(event)&&!usedFallback&&!step.setup&&controlsValid(target))queueMicrotask(()=>report('ui'));},{signal:abort.signal});
  document.addEventListener('change',event=>{if(mode==='select'&&actionTarget(event)&&!usedFallback&&!step.setup)requestAnimationFrame(()=>{if(!composing&&(mode==='select'?selectReady():controlsValid(target)))report('ui');});},{signal:abort.signal});
  document.addEventListener('keydown',event=>{if(event.key==='Escape'&&surface){event.preventDefault();event.stopImmediatePropagation();close();}},{capture:true,signal:abort.signal});
  window.addEventListener('blur',()=>{suspended=true;destroyVisual();clearTimeout(timer);deadline=0;emitOnce('suspended');},{signal:abort.signal});
  window.addEventListener('focus',()=>{suspended=false;schedule();},{signal:abort.signal});
  document.addEventListener('visibilitychange',schedule,{signal:abort.signal});
  window.addEventListener('resize',schedule,{signal:abort.signal,passive:true}); window.addEventListener('scroll',schedule,{signal:abort.signal,passive:true,capture:true});
  window.visualViewport?.addEventListener('resize',schedule,{signal:abort.signal,passive:true});window.visualViewport?.addEventListener('scroll',schedule,{signal:abort.signal,passive:true});
  mutation=new MutationObserver(records=>{if(records.some(r=>!r.target.closest?.('.monaco-editor,.xterm,[data-fa-guide]')))schedule();});
  mutation.observe(document.body,{childList:true,subtree:true,attributes:true,attributeFilter:['open','hidden','data-tour','aria-selected','aria-pressed','data-guide-selected','data-guide-blocker']});
  document.addEventListener('focusin',  () => { if (pointer) placePointer(); }, {signal:abort.signal,passive:true});
  document.addEventListener('focusout', () => { if (pointer) placePointer(); }, {signal:abort.signal,passive:true});
  resolve(); return {stop};
}
