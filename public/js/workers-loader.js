// Tiny hydration bridge. Heavy Monaco code is loaded only when Code is opened.
const mounts = new WeakMap();
export function mountStudio(host, context, generation) {
  unmountStudio(host);
  const token = { disposed: false, studio: null };
  mounts.set(host, token);
  const version = document.querySelector('meta[name="asset-ver"]')?.content || '';
  import(`/js/workers-studio.js?v=${encodeURIComponent(version)}`).then(({ Studio }) => {
    if (!token.disposed && host.isConnected) token.studio = new Studio(host, JSON.parse(context), event => {
      if (!token.disposed && mounts.get(host) === token && host.isConnected) host.dispatchEvent(new CustomEvent('flarearc-worker-evidence', {bubbles:true,detail:JSON.stringify({generation,event})}));
    });
  }).catch(() => {
    if (token.disposed) return;
    const showFailure = () => { host.textContent = document.documentElement.lang.startsWith('vi')
      ? 'Không tải được Workers Studio. Hãy tải lại trang và thử lại.'
      : 'Could not load Workers Studio. Reload the page and try again.'; };
    showFailure();
    token.localeObserver = new MutationObserver(showFailure);
    token.localeObserver.observe(document.documentElement, { attributes: true, attributeFilter: ['lang'] });
  });
}
export function unmountStudio(host) {
  const token = mounts.get(host);
  if (token) { token.disposed = true; token.localeObserver?.disconnect(); token.studio?.dispose(); mounts.delete(host); }
}
