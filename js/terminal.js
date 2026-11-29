// xterm.js bridge for the Web SSH page. Bundled by esbuild into public/js/terminal.js and loaded
// only when the user opens a terminal. The browser never sees a host: it sends a target id.
import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';

const THEME = {
  background: '#0d0e0f', foreground: '#e6e7e8', cursor: '#ff4a1f', cursorAccent: '#0d0e0f',
  selectionBackground: '#ff4a1f55',
  black: '#1b1c1e', red: '#ff6a6a', green: '#4ec98a', yellow: '#f0b429', blue: '#7aa7ff', magenta: '#d68cff', cyan: '#56d4dd', white: '#e6e7e8',
  brightBlack: '#6b6d72', brightRed: '#ff8f8f', brightGreen: '#7ee0ab', brightYellow: '#ffd166', brightBlue: '#a3c2ff', brightMagenta: '#e5b3ff', brightCyan: '#8be6ec', brightWhite: '#ffffff',
};

export function open(el, notify) {
  const term = new Terminal({ cursorBlink: true, fontFamily: '"JetBrains Mono", ui-monospace, monospace', fontSize: 14, lineHeight: 1.25, scrollback: 5000, theme: THEME, allowProposedApi: false });
  const fit = new FitAddon();
  term.loadAddon(fit);
  term.open(el);
  const refit = () => { try { fit.fit(); } catch { /* element hidden */ } };
  refit();
  let ws = null;
  let ready = false;
  let last = null;
  const enc = new TextEncoder();
  const emit = (o) => notify(JSON.stringify(o));
  const sendResize = () => { if (ws && ws.readyState === 1 && ready) ws.send(JSON.stringify({ t: 'resize', cols: term.cols, rows: term.rows })); };
  const ro = new ResizeObserver(() => { refit(); sendResize(); });
  ro.observe(el);
  term.onData((d) => { if (ws && ws.readyState === 1 && ready) ws.send(enc.encode(d)); });

  const api = {
    // `json` is a connect request without size; credentials are used once and dropped.
    connect(json) {
      api.disconnect(true);
      let req;
      try { req = JSON.parse(json); } catch { emit({ state: 'error', message: 'Bad request.' }); return; }
      refit();
      term.reset();
      term.write('\x1b[2mConnecting…\x1b[0m\r\n');
      const proto = location.protocol === 'https:' ? 'wss' : 'ws';
      ws = new WebSocket(`${proto}://${location.host}/ws/ssh`);
      ws.binaryType = 'arraybuffer';
      ready = false;
      last = null;
      emit({ state: 'connecting' });
      ws.onopen = () => {
        ws.send(JSON.stringify({ t: 'connect', ...req, cols: term.cols, rows: term.rows }));
        req = null;
      };
      ws.onmessage = (ev) => {
        if (typeof ev.data !== 'string') { term.write(new Uint8Array(ev.data)); return; }
        let m; try { m = JSON.parse(ev.data); } catch { return; }
        switch (m.t) {
          case 'ready': ready = true; term.reset(); term.focus(); emit({ state: 'ready' }); sendResize(); break;
          case 'hostkey': last = 'hostkey'; emit({ state: 'hostkey', fingerprint: m.fingerprint, host: m.host, port: m.port }); break;
          case 'error': last = 'error'; term.write(`\r\n\x1b[31m${m.message}\x1b[0m\r\n`); emit({ state: 'error', message: m.message, code: m.code }); break;
          case 'closed': last = 'closed'; term.write(`\r\n\x1b[2m[${m.reason}]\x1b[0m\r\n`); emit({ state: 'closed', message: m.reason }); break;
          default: break;
        }
      };
      ws.onclose = () => { ready = false; if (!last) emit({ state: 'closed', message: 'Connection closed' }); ws = null; };
      ws.onerror = () => { if (!last) { last = 'error'; emit({ state: 'error', message: 'Could not reach the server.' }); } };
    },
    disconnect(quiet) {
      if (ws) {
        try { if (ws.readyState === 1) ws.send(JSON.stringify({ t: 'disconnect' })); ws.close(); } catch { /* already closed */ }
        ws = null;
      }
      ready = false;
      if (!quiet) emit({ state: 'closed', message: 'Disconnected' });
    },
    copy() { const s = term.getSelection(); if (s) navigator.clipboard.writeText(s).catch(() => {}); return !!s; },
    async paste() { try { const t = await navigator.clipboard.readText(); if (t) term.paste(t); } catch { /* denied */ } },
    refit,
    dispose() { api.disconnect(true); ro.disconnect(); term.dispose(); },
  };
  return api;
}
