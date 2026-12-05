// Tiny hydration bridge. Heavy Monaco code is loaded only when Code is opened.
const mounts = new WeakMap();
export function mountStudio(host, context) {
  unmountStudio(host);
  const token = { disposed: false, studio: null };
  mounts.set(host, token);
  const version = document.querySelector('meta[name="asset-ver"]')?.content || '';
  import(`/js/workers-studio.js?v=${encodeURIComponent(version)}`).then(({ Studio }) => {
    if (!token.disposed && host.isConnected) token.studio = new Studio(host, JSON.parse(context));
  }).catch(error => { if (!token.disposed) host.textContent = `Workers Studio assets could not load: ${error.message}. Run the documented asset build when building FlareArc.`; });
}
export function unmountStudio(host) {
  const token = mounts.get(host);
  if (token) { token.disposed = true; token.studio?.dispose(); mounts.delete(host); }
}
