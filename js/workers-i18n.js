import { vi } from './workers-locales.js';

// Explicit phrases keep user code, resource names and provider responses untouched.
const bindings = new Map();
const lang = () => document.documentElement.lang.toLowerCase().startsWith('vi') ? 'vi' : 'en';
class Phrase {
  constructor(key, params) { this.key = key; this.params = params; }
  toString() {
    const text = lang() === 'vi' && Object.hasOwn(vi, this.key) ? vi[this.key] : this.key;
    return text.replace(/\{(p\d+)\}/g, (match, key) => Object.hasOwn(this.params, key) ? String(this.params[key]) : match);
  }
}
export const tr = (key, params = {}) => new Phrase(key, params);
export const isPhrase = value => value instanceof Phrase;
function bind(node, key, phrase) {
  const entries = bindings.get(node) || new Map();
  entries.set(key, phrase); bindings.set(node, entries);
}
export const bindText = (node, phrase) => bind(node, '', phrase);
export const bindAttribute = (node, key, phrase) => bind(node, key, phrase);
export function setText(node, value) {
  bindings.delete(node);
  node.replaceChildren();
  const text = document.createTextNode(String(value));
  if (isPhrase(value)) bindText(text, value);
  node.append(text);
}
export function watchLocale() {
  const update = () => {
    for (const [node, entries] of bindings) {
      if (!node.isConnected) { bindings.delete(node); continue; }
      for (const [key, phrase] of entries) {
        if (key) node.setAttribute(key, String(phrase));
        else node.textContent = String(phrase);
      }
    }
  };
  // Prune detached panels as well as reacting to the existing EN/VI switch.
  let queued = false;
  const observer = new MutationObserver(records => {
    if (records.some(record => record.type === 'attributes')) update();
    else if (!queued) { queued = true; queueMicrotask(() => { queued = false; for (const node of bindings.keys()) if (!node.isConnected) bindings.delete(node); }); }
  });
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ['lang'] });
  observer.observe(document.body, { childList: true, subtree: true });
  return () => { observer.disconnect(); bindings.clear(); };
}
