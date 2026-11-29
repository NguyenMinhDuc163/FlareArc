// Mounts the dealt hero ground (Taste Skill effect: grain-gradient) after Leptos has hydrated,
// so the canvas never lands in the DOM while hydration is walking it.
import fx from '/vendor/fx/fx.js';

const mount = () => {
  if (!document.querySelector('[data-fx]')) return;
  fx.mountAll(document).catch(() => { /* the CSS fallback ground stays */ });
};

if (document.documentElement.dataset.hydrated) {
  mount();
} else {
  const t = setTimeout(mount, 2500);
  new MutationObserver((_, o) => {
    if (document.documentElement.dataset.hydrated) { clearTimeout(t); o.disconnect(); mount(); }
  }).observe(document.documentElement, { attributes: true });
}
