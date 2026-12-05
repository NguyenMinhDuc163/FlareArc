import { driver } from 'driver.js';
import 'driver.js/dist/driver.css';

// Renderer only. Rust owns progress and business evidence; Next never saves or mutates.
const escaped = value => { const node = document.createElement('span'); node.textContent = String(value); return node.innerHTML; };
const dialogOpen = () => !!document.querySelector('[role="dialog"], [role="alertdialog"], dialog[open]');
const visible = node => node?.isConnected && node.getClientRects().length > 0 && getComputedStyle(node).visibility !== 'hidden';
export function show(step, notify) {
  let cancelled = false, timer = null, observer = null, resize = null, tour = null, target = null, refreshing = false;
  const previousFocus = document.activeElement;
  const abort = new AbortController();
  const stop = () => {
    cancelled = true; clearTimeout(timer); observer?.disconnect(); resize?.disconnect(); abort.abort();
    const old = tour; tour = null; old?.destroy();
    if (previousFocus?.isConnected && document.activeElement === document.body) previousFocus.focus?.({ preventScroll: true });
  };
  const missing = () => { stop(); notify('missing'); };
  const refresh = () => {
    if (refreshing || cancelled) return;
    refreshing = true; requestAnimationFrame(() => { refreshing = false; if (!cancelled) tour?.refresh(); });
  };
  let attempts = 0;
  const resolve = () => {
    if (cancelled) return;
    if (dialogOpen() || document.activeElement?.closest('input,textarea,[contenteditable="true"],.monaco-editor,.xterm')) { missing(); return; }
    // Every selector is a registry-owned anchor; never a resource name or provider value.
    if (!/^[a-z][a-z0-9.-]{0,70}$/.test(step.anchor)) { missing(); return; }
    target = [...document.querySelectorAll(`[data-tour="${step.anchor}"]`)].find(visible);
    if (!target) { if (++attempts < 30) timer = setTimeout(resolve, 100); else missing(); return; }
    tour = driver({ animate: !matchMedia('(prefers-reduced-motion: reduce)').matches, duration: 180,
      overlayOpacity: 0.48, stagePadding: 8, stageRadius: 8, allowClose: true,
      allowKeyboardControl: false, smoothScroll: false, scrollIntoView: false, focus: 'none',
      popoverClass: 'fa-onboarding-popover', disableActiveInteraction: false,
      onNextClick: () => notify('next'), onPrevClick: () => notify('back'),
      onDestroyed: () => { if (!cancelled) { stop(); notify('close'); } },
    });
    tour.highlight({ element: target, popover: { title: escaped(step.title), description: escaped(step.body),
      showButtons: ['previous','next','close'], nextBtnText: escaped(step.next), prevBtnText: escaped(step.back), closeBtnLabel: step.close,
      disableButtons: step.index === 0 ? ['previous'] : [] } });
    observer = new MutationObserver(() => { if (!visible(target) || dialogOpen()) missing(); });
    observer.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['open','hidden','data-theme','class'] });
    resize = new ResizeObserver(refresh); resize.observe(target);
    window.addEventListener('resize', refresh, { signal: abort.signal, passive: true });
    window.addEventListener('scroll', refresh, { signal: abort.signal, passive: true });
    document.addEventListener('keydown', event => { if (event.key === 'Escape' && !dialogOpen()) { stop(); notify('close'); } }, { signal: abort.signal });
  };
  resolve();
  return { stop };
}
