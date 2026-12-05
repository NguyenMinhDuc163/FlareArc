import { tr, isPhrase, bindText, bindAttribute, setText, watchLocale } from './workers-i18n.js';
import JSON5 from 'json5';
import { parse } from 'acorn';
import { templates, schema } from './workers-templates.js';

let workspaceHelp = () => document.createTextNode('');
// Every provider/code/log/response string enters the DOM as text, never HTML.
function el(tag, attrs = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attrs)) {
    if (key.startsWith('on')) node.addEventListener(key.slice(2).toLowerCase(), value);
    else if (key === 'class') node.className = value;
    else if (key === 'value') node.value = value;
    else if (key === 'checked') node.checked = value;
    else if (key === 'disabled') node.disabled = value;
    else if (value != null) { node.setAttribute(key, String(value)); if (isPhrase(value)) bindAttribute(node, key, value); }
  }
  for (const child of children.flat(Infinity)) if (child != null && child !== false) { const item = child instanceof Node ? child : document.createTextNode(String(child)); if (isPhrase(child)) bindText(item, child); node.append(item); }
  return node;
}
const button = (text, action, primary = false) => el('button', { type: 'button', class: `btn ${primary ? 'btn--primary' : 'btn--secondary'}`, onclick: action }, text);
const note = (text, tone = '') => el('div', { class: `ws-note ${tone}`, role: tone === 'bad' ? 'alert' : 'status' }, text);
const list = value => Array.isArray(value) ? value : value?.items || value?.deployments || [];
const pre = value => el('pre', { class: 'ws-output', tabindex: '0' }, typeof value === 'string' || isPhrase(value) ? value : JSON.stringify(value, null, 2));
const input = (placeholder, value = '', type = 'text') => el('input', { class: 'input', type, placeholder, 'aria-label': placeholder, value, autocomplete: 'off', spellcheck: 'false' });
const label = (text, control, hint = '', topic = '') => {
  const field = el('label', { class: 'ws-field' }, el('span', {}, text), control, hint && el('small', {}, hint));
  return topic ? el('div', { class: 'ws-field ws-field--help' }, field, workspaceHelp(topic)) : field;
};
const select = (options, value) => el('select', { class: 'select', value }, options.map(([key, text]) => el('option', { value: key, selected: key === value ? '' : null }, text)));
function link(text, url) { return el('a', { class: 'btn btn--secondary', href: url, target: '_blank', rel: 'noopener noreferrer' }, text); }
function download(filename, data, mime = 'text/plain;charset=utf-8') {
  const url = URL.createObjectURL(new Blob([data], { type: mime }));
  const a = el('a', { href: url, download: filename, rel: 'noopener' }); a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
function base64(data) {
  const bytes = new Uint8Array(data); let binary = '';
  for (let i = 0; i < bytes.length; i += 32768) binary += String.fromCharCode(...bytes.subarray(i, i + 32768));
  return btoa(binary);
}
function downloadZip(result) { const raw = atob(result.base64); download(result.filename, Uint8Array.from(raw, c => c.charCodeAt(0)), 'application/zip'); }
function mime(path) { return /\.m?js$/.test(path) ? 'application/javascript+module' : path.endsWith('.wasm') ? 'application/wasm' : path.endsWith('.bin') ? 'application/octet-stream' : 'text/plain'; }
function checkSyntax(files) { for (const file of files) if (/\.m?js$/.test(file.path) && file.text != null) { try { parse(file.text, { ecmaVersion: 'latest', sourceType: 'module' }); } catch (error) { throw new Error(`${file.path}: ${error.message}`); } } }
function confirmed(title, text, required = '', topic = '', tour = '') {
  return new Promise(resolve => {
    const dialog = el('dialog', { class: 'ws-dialog', 'aria-label': title, 'data-ws-owned': '' });
    const field = required ? input(tr("Type {p0}", { p0: required })) : null;
    const close = value => { dialog.close(); dialog.remove(); resolve(value); };
    dialog.append(el('div', {class:'fa-section-label'}, el('h2', {}, title), topic && workspaceHelp(topic)), el('p', {}, text), field && label(tr("Confirmation"), field), el('div', { class: 'ws-actions' }, button(tr("Cancel"), () => close(false)), button(tr("Confirm change"), () => {
      if (field && field.value !== required) { field.setCustomValidity(tr("Type exactly {p0}", { p0: required })); field.reportValidity(); return; } close(true);
    }, true)));
    dialog.querySelector('button').dataset.guideCancel='';
    if (tour) dialog.querySelector('.btn--primary').dataset.tour=tour;
    dialog.addEventListener('close', () => { dialog.remove(); resolve(false); }, { once: true });
    dialog.addEventListener('cancel', event => { event.preventDefault(); close(false); });
    document.body.append(dialog); dialog.showModal(); (field || dialog.querySelector('button')).focus();
  });
}
async function ask(title, placeholder, defaultValue = '', tour = '') {
  return new Promise(resolve => {
    const dialog = el('dialog', { class: 'ws-dialog', 'aria-label': title, 'data-ws-owned': '' }); const field = input(placeholder, defaultValue);
    if (tour) {field.dataset.tour=tour;field.required=true;if(tour==='workers.address.name'){field.pattern='[a-z0-9][a-z0-9-]{0,61}[a-z0-9]|[a-z0-9]';field.maxLength=63;}}
    const done = value => { dialog.close(); dialog.remove(); resolve(value); };
    dialog.append(el('h2', {}, title), label(title, field), el('div', { class: 'ws-actions' }, button(tr("Cancel"), () => done(null)), button(tr("Continue"), () => done(field.value), true)));
    dialog.querySelector('button').dataset.guideCancel='';
    if (tour) dialog.querySelector('.btn--primary').dataset.tour=`${tour}.continue`;
    dialog.addEventListener('close', () => { dialog.remove(); resolve(null); }, { once: true });
    dialog.addEventListener('cancel', event => { event.preventDefault(); done(null); }); document.body.append(dialog); dialog.showModal(); field.focus();
  });
}

export class Studio {
  constructor(host, ctx, reportEvidence = () => {}, helpFactory = () => document.createTextNode(''), reportReadiness = () => {}, captureGuide = () => null, startGuide = () => {}) {
    workspaceHelp = helpFactory;
    this.stopLocaleUpdates = watchLocale();
    this.reportEvidence = reportEvidence;
    this.reportReadiness = reportReadiness;
    this.captureGuide = captureGuide; this.startGuide = startGuide;
    this.host = host; this.ctx = ctx; this.summaries = new Map(); this.controllers = new Set(); this.disposed = false; this.generation = 0;
    this.writing = 0; this.dirty = false; this.draft = null; this.detail = null; this.editor = null; this.socket = null; this.current = ''; this.tab = '';
    this.notice = el('div', { class: 'ws-notices', 'aria-live': 'polite' });
    this.content = el('div', { class: 'ws-content' }); host.replaceChildren(this.notice, this.content);
    this.beforeUnload = event => { if (this.dirty) { event.preventDefault(); event.returnValue = ''; } };
    window.addEventListener('beforeunload', this.beforeUnload);
    this.navigation = event => { const anchor = event.target.closest?.('a[href]'); if (anchor && anchor.origin === location.origin && anchor.pathname !== location.pathname && this.dirty) {
      event.preventDefault(); this.guard().then(ok => { if (ok && !this.disposed) { this.dirty = false; if (anchor.hasAttribute('data-guide-launch') && anchor.isConnected) anchor.click(); else location.assign(anchor.href); } });
    } };
    document.addEventListener('click', this.navigation, true);
    this.accountGuard = event => {
      const target = event.target.closest?.('#acct-select');
      if (!target || this.allowAccountSwitch || !this.dirty && !this.writing) return;
      event.stopImmediatePropagation(); const value = target.value; target.value = this.ctx.account;
      this.guard().then(ok => { if (!ok || this.disposed) return; this.dirty = false; this.allowAccountSwitch = true; target.value = value; target.dispatchEvent(new Event('change', { bubbles: true })); this.allowAccountSwitch = false; });
    };
    this.logoutGuard = event => {
      if (!event.target.matches?.('form[action="/auth/logout"]') || !this.dirty && !this.writing) return;
      event.preventDefault(); this.guard().then(ok => { if (ok && !this.disposed) { this.dirty = false; event.target.requestSubmit(); } });
    };
    document.addEventListener('change', this.accountGuard, true);
    document.addEventListener('submit', this.logoutGuard, true);
    // Account changes intentionally dispose all sensitive state through the Leptos bridge.
    this.overview();
  }
  dispose() {
    this.stopLocaleUpdates();
    this.disposed = true; this.generation++; this.controllers.forEach(c => c.abort()); this.controllers.clear();
    this.editor?.dispose(); this.editor = null; this.socket?.close(); this.socket = null;
    this.playController?.abort(); document.querySelectorAll('dialog[data-ws-owned]').forEach(dialog => dialog.close()); this.draft = null; this.detail = null; this.logs = [];
    window.removeEventListener('beforeunload', this.beforeUnload); document.removeEventListener('click', this.navigation, true); document.removeEventListener('change', this.accountGuard, true); document.removeEventListener('submit', this.logoutGuard, true);
    this.host.replaceChildren();
  }
  message(text, tone = '') { if (!this.disposed) this.notice.replaceChildren(note(text, tone)); }
  async api(action, input = {}, name = this.current) {
    if (this.disposed) throw new DOMException('Workspace closed', 'AbortError');
    const receipt = this.captureGuide(); const workspaceEpoch = this.generation; const resource = this.current;
    const controller = new AbortController(); this.controllers.add(controller);
    const mutation = ['upload', 'promote', 'delete', 'endpoint', 'secret_put', 'secret_delete', 'cron', 'domain_add', 'domain_delete', 'route_add', 'route_delete', 'resource_create', 'schema_init', 'account_subdomain'].includes(action);
    if (mutation) this.writing++;
    try {
      const response = await fetch('/api/workers/studio', { method: 'POST', credentials: 'same-origin', cache: 'no-store', redirect: 'error', signal: controller.signal,
        headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ ctx: this.ctx, action, name, input }) });
      const result = await response.json();
      if (this.disposed) throw new DOMException('Workspace closed', 'AbortError');
      if (!response.ok || !result.ok) { const error = new Error(result.error?.error || `HTTP ${response.status}`); error.state = result.error?.state; error.status = response.status; throw error; }
      if (!this.disposed && workspaceEpoch === this.generation && resource === this.current) {
        if (action === 'upload' && result.data?.version_id) this.reportEvidence('workers.saved', receipt);
        if (action === 'account_subdomain' && typeof result.data?.subdomain === 'string' && result.data.subdomain) this.reportEvidence('workers.address', receipt);
        if (action === 'detail' && list(result.data?.snapshot?.deployments).some(d => list(d.versions).some(v => Number(v.percentage) > 0))) this.reportEvidence('workers.deployed', receipt);
      }
      const address = action === 'list' ? result.data?.subdomain : action === 'detail' ? result.data?.account_subdomain : action === 'account_subdomain' ? {state:'available',data:result.data} : null;
      if (address) this.reportAddress(address);
      return result.data;
    } finally { this.controllers.delete(controller); if (mutation) this.writing--; }
  }
  async task(action, control) {
    if (control?.disabled) return;
    if (control) control.disabled = true;
    try { return await action(); } catch (error) {
      if (error.name !== 'AbortError') {
        this.message(error.message, 'bad');
        this.notice.append(workspaceHelp(error.status === 401 || error.status === 403 ? 'account.permissions' : 'workers.source'));
        if (error.status >= 500) this.notice.append(button(tr("Read operation journal"), () => this.task(async () => { const data = await this.api('recover'); this.notice.append(note(tr(data.note || '')), pre(data.operations)); })));
        if (error.status === 401 || error.status === 403) this.notice.append(link(tr("Grant permissions"), '/auth/login?access=workers'));
      }
    } finally { if (control?.isConnected) control.disabled = false; }
  }
  async guard() { if (this.writing) { this.message(tr("A Cloudflare change is in progress. Wait for the result before leaving this Worker."), 'warn'); return false; } return !this.dirty || await confirmed(tr("Leave this draft?"), tr("Unsaved source and pending secret input exist only in this tab. Export the draft first if you need to keep it.")); }
  clearEditor() { this.editor?.dispose(); this.editor = null; this.editorGeneration = (this.editorGeneration || 0) + 1; }
  resetView() { this.clearEditor(); this.socket?.close(); this.socket = null; this.playController?.abort(); this.content.replaceChildren(); }
  async overview() {
    if (!await this.guard()) return;
    this.dirty = false; this.draft = null; this.detail = null; this.current = ''; this.generation++; const generation = this.generation;
    this.resetView(); this.content.append(note(tr("Reading Workers from this account…")));
    await this.task(async () => {
      const data = await this.api('list'); if (generation !== this.generation) return;
      this.listData = data; this.content.replaceChildren();
      const search = input(tr("Search Workers")); const filter = select([['all', tr("All sources")], ['Direct', tr("Direct")], ['Git', tr("Git-managed")], ["Unknown", tr("Unknown")]], 'all');
      const stateFilter = select([['all', tr("All deployment states")], ['active', tr("Verified active")], ['none', tr("Verified no deployment")], ['unknown', tr("Not yet verified")]], 'all');
      const results = el('div', { class: 'ws-worker-list', 'data-tour-list':'workers' });
      const render = () => {
        const rows = data.workers.filter(w => w.name.includes(search.value.toLowerCase()) && (filter.value === 'all' || filter.value === w.source) && (stateFilter.value === 'all' || (this.summaries.get(w.name)?.state || 'unknown') === stateFilter.value));
        results.replaceChildren(...rows.map(w => {
          const open = button(w.name, () => this.open(w.name)); open.className = 'ws-worker-main'; open.dataset.tour = 'workers.select'; open.dataset.tourChoice = '';
          open.replaceChildren(el('span', { class: 'ws-worker-glyph', 'aria-hidden': 'true' }, '↗'), el('span', {}, el('strong', {}, w.name), el('small', {}, `${w.source}${w.source === 'Git' ? tr(" · Repository is source of truth") : tr(" · Open to verify deployment and endpoint")}`)), el('span', { class: 'ws-worker-date' }, w.modified_on ? new Date(w.modified_on).toLocaleString() : tr("Time unavailable")));
          const summary = this.summaries.get(w.name);
          return el('article', { class: 'ws-worker-row' }, open, el('div', { class: 'ws-row-actions' }, el('small', {}, summary?.state === 'active' ? tr("Verified active deployment") : summary?.state === 'none' ? tr("Verified no deployment") : tr("Deployment and URL not verified · open details")), summary?.url && button(tr("Copy URL"), () => this.copy(summary.url)), summary?.url && link(tr("Open endpoint"), summary.url), button(tr("Delete Worker"), () => this.task(async () => { if (!await confirmed(tr("Delete Worker?"), tr("Delete {p0}; endpoints/cron stop. D1/KV/R2 data remains. Git/service dependencies may exist. No force deletion.", { p0: w.name }), w.name)) return; await this.api('delete', { confirmation: w.name }, w.name); this.summaries.delete(w.name); this.message(tr("Worker deletion confirmed.")); this.overview(); }))));
        }));
        if (!rows.length) results.append(el('section', { class: 'ws-empty' }, el('div', { class: 'ws-empty-mark', 'aria-hidden': 'true' }, '{ }'), el('h2', {}, search.value ? tr("No matching Workers") : tr("Your next endpoint starts here")), el('p', {}, search.value ? tr("Try another name or source filter.") : tr("Deploy JavaScript on your Cloudflare account. A custom domain is optional.")), button(tr("Create Worker"), () => this.create(), true)));
      };
      search.addEventListener('input', render); filter.addEventListener('change', render); stateFilter.addEventListener('change', render);
      this.content.append(el('div', { class: 'ws-overview-top' }, el('div', {}, el('span', { class: 'ws-eyebrow' }, 'Cloudflare Workers'), el('h2', {}, tr("From an idea to an endpoint.")), el('p', {}, tr("{p0} Workers in this account. Code runs on Cloudflare, independently of FlareArc.", { p0: data.workers.length }))), Object.assign(button(tr("Create Worker"), () => this.create(), true), {id:'fa-workers-create'})), el('div', { class: 'ws-toolbar' }, search, filter, stateFilter, button(tr("Refresh Workers"), () => this.overview()), button(tr("Recover recent operations"), () => this.task(async () => { const data = await this.api('recover'); this.notice.replaceChildren(note(tr(data.note || '')), pre(data.operations)); data.operations.filter(o => o.worker).forEach(o => this.notice.append(button(tr("Open {p0}", { p0: o.worker }), () => this.open(o.worker)))); }))), results);

      this.content.querySelector('#fa-workers-create')?.setAttribute('data-tour','workers.create');
      render();
    });
  }
  reportAddress(address) {
    const known = address.state === 'available' && (typeof address.data?.subdomain === 'string' || address.data?.subdomain === null);
    this.reportReadiness(known ? (address.data.subdomain ? 'confirmed' : 'missing') : address.state === 'permission_required' ? 'permission' : 'unknown');
  }
  addressPanel(host, wantsPublic) {
    const render = () => {
      if (!host.isConnected || this.disposed) return;
      host.replaceChildren(); if (!wantsPublic()) return;
      const address = this.detail?.account_subdomain || this.listData?.subdomain;
      const known = address?.state === 'available' && (typeof address.data?.subdomain === 'string' || address.data?.subdomain === null);
      if (known && address.data.subdomain) return;
      host.append(note(tr(known ? "Set up a workers.dev address for this public endpoint. Your draft stays here." : "The account address could not be verified. This does not mean it is missing.")), workspaceHelp('workers.endpoint'));
      if (known) { const setup=button(tr("Set up workers.dev"), () => { if (this.captureGuide()?.guide === 'workers.first-api') this.startGuide('setup.workers-address'); this.setupSubdomain(render); }); setup.dataset.tour='workers.address.setup'; host.append(setup); }
      const refresh = button(tr("Check account address"), () => this.task(async () => {
        const generation = this.generation; const data = await this.api('list');
        if (this.disposed || generation !== this.generation || !host.isConnected) return;
        this.listData = data; if (this.detail) this.detail.account_subdomain = data.subdomain; render();
      }, refresh)); host.append(refresh);
    };
    // The panel is attached by the caller before its first render.
    queueMicrotask(render); return render;
  }
  async setupSubdomain(onReadback = () => {}) {
    const address = this.detail?.account_subdomain || this.listData?.subdomain;
    if (address?.state !== 'available' || !(address.data?.subdomain === '' || address.data?.subdomain === null)) return;
    const value = await ask(tr("Set up account subdomain"), 'my-workspace', '', 'workers.address.name'); if (value == null) return;
    if (!await confirmed(tr("Create workers.dev subdomain?"), tr("{p0}.workers.dev becomes the public account subdomain used by Workers. An existing subdomain will never be renamed here.", { p0: value }) + '\n' + tr("Proposed: https://my-api.{p0}.workers.dev — not live", {p0:value}), '', '', 'workers.address.confirm')) return;
    await this.task(async () => {
      const generation = this.generation;
      const data = await this.api('account_subdomain', { subdomain: value, confirmed: true });
      if (this.disposed || generation !== this.generation) return;
      const address = {state:'available',data};
      if (this.listData) this.listData.subdomain = address;
      if (this.detail) this.detail.account_subdomain = address;
      this.message(tr(data?.subdomain ? "Account address read back. Deploy and verify endpoint exposure separately." : "Address submitted; verification is still pending. Check again."));
      if (!this.current) this.updateDraftEndpoint?.();
      onReadback();
    });
  }
  async create() {
    if (!await this.guard()) return;
    this.sourceBlocker = null; this.dirty = false; this.current = ''; this.detail = null; this.generation++; this.resetView();
    const suggested = `worker-${crypto.randomUUID().slice(0, 8)}`;
    const workerName = input(tr("Worker name"), suggested); workerName.maxLength = 63; workerName.dataset.tour = 'workers.name';
    const endpoint = el('small', { class: 'ws-endpoint', 'data-tour':'workers.proposed-url' });
    const updateEndpoint = () => { setText(endpoint, tr("Proposed: https://{p0}.{p1}.workers.dev — not live", { p0: workerName.value, p1: this.listData?.subdomain?.data?.subdomain || '<account-subdomain>' })); if (this.draft) this.draft.name = workerName.value; };
    this.updateDraftEndpoint = updateEndpoint;
    workerName.addEventListener('input', () => { updateEndpoint(); this.dirty = true; }); workerName.addEventListener('blur', () => { workerName.value = workerName.value.trim().toLowerCase().replace(/[^a-z0-9-]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 63); updateEndpoint(); }); updateEndpoint();
    const cards = el('div', { class: 'ws-templates', 'data-tour':'workers.template' }); const configure = el('div', { class: 'ws-configure' });
    this.content.append(el('div', { class: 'ws-toolbar' }, button(tr("Back to Workers"), () => this.overview()), link(tr("Import GitHub project"), '/pages')), el('h2', {}, tr("Create a Worker")), label(tr("Worker name"), workerName, '', "workers.name"), endpoint, cards, configure);
    let selectionRevision = 0;
    const choose = template => {
      selectionRevision++; this.template = template; this.dirty = true;
      this.draft = { name: workerName.value, entrypoint: 'index.js', compatibility_date: this.listData?.compatibility_date || new Date().toISOString().slice(0, 10), compatibility_flags: [], files: [{ path: 'index.js', content_type: 'application/javascript+module', text: template.code }], bindings: [], secrets: [], public: template.public, template: template.id, cron: template.cron || null, base: null };
      cards.querySelectorAll('button').forEach(card => card.setAttribute('aria-pressed', String(card.dataset.template === template.id)));
      this.configureNew(configure, template);
    };
    templates.forEach(template => {
      const card = el('button', { class: 'ws-template', type: 'button', 'data-template': template.id, 'aria-pressed': 'false', onclick: async () => { if (await this.guard()) choose(template); } }, el('span', { class: 'ws-template__kind' }, template.resource ? tr("{p0} binding", { p0: template.resource.toUpperCase() }) : tr("JavaScript module")), el('h3', {}, tr(template.title)), el('p', {}, tr(template.description)), el('small', {}, tr("{p0} · {p1} · Provider plan limits apply", { p0: template.secrets?.length ? tr('Secret required') : tr('No secret required'), p1: template.public ? tr('Public endpoint after review') : tr('No public endpoint') }))); cards.append(card);
    });
    const importInput = el('input', { type: 'file', multiple: '', accept: '.js,.mjs,.wasm,.txt,.json,.jsonc,.toml,.css,.html,.bin,.zip', 'aria-label': tr("Import runtime-ready modules or ZIP") });
    const onImport = files => this.task(async () => {
      if (!files.length || !await this.guard()) return; const revision = selectionRevision;
      const result = await this.importFiles(files); if (this.disposed || revision !== selectionRevision) return;
      choose(templates.find(t => t.id === 'blank'));
      this.draft.files = result.files; this.draft.entrypoint = result.entrypoint; this.draft.template = '';
      this.applyConfig(result.config || {}); workerName.value = this.draft.name; updateEndpoint(); this.configureNew(configure, { ...templates.find(t => t.id === 'blank'), id: '', title: tr("Imported source") });
      this.message(tr("Runtime-ready source imported. Configuration was mapped; resource ownership is revalidated before upload.{p0}", { p0: result.ignored?.length ? tr(" Skipped non-runtime documentation/example files: ") + result.ignored.join(', ') : '' }));
    });
    importInput.addEventListener('change', () => onImport([...importInput.files]));
    const folderInput = el('input', { type: 'file', multiple: '', webkitdirectory: '', 'aria-label': tr("Import runtime module folder") }); folderInput.addEventListener('change', () => onImport([...folderInput.files]));
    this.content.insertBefore(el('details', {}, el('summary', {}, tr("Import source or a bundled artifact")), el('p', {}, tr("JavaScript ES modules, local imports, optional text/WASM modules or bounded ZIP. Framework/npm projects belong in Git Deploy.")), importInput, label(tr("Or choose a runtime-ready folder"), folderInput)), cards);
    choose(templates[0]); this.dirty = false;
  }
  configureNew(host, template) {
    host.replaceChildren(el('div', { class: 'fa-section-label' }, el('h3', {}, tr("Configure {p0}", { p0: tr(template.title) })), workspaceHelp('workers.template')));
    if (template.resource) host.append(this.resourcePicker(template.resource, template.binding));
    (template.secrets || []).forEach(name => host.append(this.secretInput(name)));
    if (template.id === 'email') {
      const from = input('verified-sender@your-domain'); const to = input('verified-destination');
      from.addEventListener('input', () => this.upsertBinding({ type: 'plain_text', name: 'EMAIL_FROM', text: from.value }));
      to.addEventListener('input', () => this.upsertBinding({ type: 'plain_text', name: 'EMAIL_TO', text: to.value }));
      host.append(label(tr("Verified sender"), from, '', "mail.sending"), label(tr("Verified recipient"), to, '', "mail.sending"), link(tr("Open Mail onboarding"), '/mail'));
    }
    if (template.id === 'd1') {
      const init = button(tr("Initialize example schema"), () => this.task(async () => {
        const binding = this.draft.bindings.find(b => b.name === 'DB' && b.op === 'upsert')?.binding;
        if (!binding) throw new Error(tr("Choose or create a database first."));
        if (!await confirmed(tr("Initialize D1 example table?"), schema + tr(" This only creates the named example table if missing. It does not alter existing tables."))) return;
        await this.api('schema_init', { database_id: binding.id, confirmed: true }); this.draft.schema_ready = true; ready.checked = true; this.message(tr("Example schema initialization confirmed by D1."));
      }, init));
      host.append(note(tr("The D1 template requires this schema. Initialize it explicitly, or confirm that your selected database already has the table.")), pre(schema), init);
      const ready = el('input', { type: 'checkbox', checked: this.draft.schema_ready === true }); ready.addEventListener('change', () => { this.draft.schema_ready = ready.checked; }); host.append(label(tr("The example table exists in my selected database"), ready));
    }
    if (template.cron) {
      const cron = input(tr("Five-field expression in UTC"), this.draft.cron); cron.addEventListener('input', () => { this.draft.cron = cron.value; this.dirty = true; }); host.append(label(tr("Cron schedule (UTC)"), cron, tr("Runs on Cloudflare even while FlareArc is offline."), "workers.cron"));
    }
    const publicToggle = el('input', { type: 'checkbox', checked: this.draft.public, 'data-tour':'workers.endpoint' }); publicToggle.addEventListener('change', () => { this.draft.public = publicToggle.checked; this.dirty = true; renderAddress(); });
    host.append(label(tr("Enable public workers.dev endpoint after upload"), publicToggle, tr("Preview URLs will be disabled. OAuth login to FlareArc does not authenticate requests to this Worker."), "workers.endpoint"));
    const addressHost = el('div'); host.append(addressHost); const renderAddress = this.addressPanel(addressHost, () => this.draft.public);
    host.append(this.extraDraftConfiguration(), this.advanced());
    const deploy = button(template.resource || template.secrets?.length ? tr("Configure & deploy") : tr("Deploy"), () => this.deployNew(deploy), true);
    deploy.dataset.tour = 'workers.deploy';
    host.append(el('div', { class: 'ws-actions' }, deploy, button(tr("Edit code"), () => this.newCode()), button(tr("Export draft"), () => this.exportDraft())));
  }
  secretInput(name) {
    const field = input(tr("Write-only secret value"), this.draft.secrets.find(s => s.name === name)?.value || '', 'password'); field.autocomplete = 'new-password';
    const update = () => { this.draft.secrets = this.draft.secrets.filter(s => s.name !== name); if (field.value) this.draft.secrets.push({ name, value: field.value }); this.dirty = true; };
    field.addEventListener('input', update);
    const generate = button(tr("Generate secret"), () => { const data = crypto.getRandomValues(new Uint8Array(32)); field.value = [...data].map(x => x.toString(16).padStart(2, '0')).join(''); update(); });
    const reveal = button(tr("Reveal new value"), () => { field.type = field.type === 'password' ? 'text' : 'password'; setText(reveal, field.type === 'password' ? tr("Reveal new value") : tr("Hide value")); });
    return el('div', { class: 'ws-secret-field' }, label(name, field, tr("Never exported or persisted. Copy a generated value now if your client needs it.")), el('div', { class: 'ws-actions' }, generate, reveal));
  }
  upsertBinding(binding) {
    this.draft.bindings = this.draft.bindings.filter(b => b.name !== binding.name);
    this.draft.bindings.push({ op: 'upsert', name: binding.name, binding }); this.dirty = true;
  }
  resourcePicker(kind, suggested) {
    const container = el('section', { class: 'ws-picker' });
    if(kind==='kv')container.append(workspaceHelp('workers.kv')); const bindingName = input(tr("Binding variable"), suggested);
    const picker = select([['', tr("Loading resources…")]], ''); const search = input(tr("Filter resources")); let resources = [];
    const key = row => kind === 'd1' ? row.uuid : kind === 'r2' ? row.name : kind === 'email' ? row.email : row.id;
    const render = () => { const old = picker.value; picker.replaceChildren(el('option', { value: '' }, tr("Choose existing {p0}", { p0: kind })), ...resources.filter(r => (r.name || r.title || r.email || r.id || '').toLowerCase().includes(search.value.toLowerCase())).map(r => el('option', { value: key(r) }, r.name || r.title || r.email || r.id))); picker.value = old; };
    const changed = () => {
      if (!picker.value) return;
      const binding = { name: bindingName.value, type: ({ d1: 'd1', kv: 'kv_namespace', r2: 'r2_bucket', service: 'service', email: 'send_email' })[kind], [({ d1: 'id', kv: 'namespace_id', r2: 'bucket_name', service: 'service', email: 'destination_address' })[kind]]: picker.value };
      if (kind === 'r2') { const resource = resources.find(row => key(row) === picker.value); if (resource?.jurisdiction && resource.jurisdiction !== 'default') binding.jurisdiction = resource.jurisdiction; }
      this.upsertBinding(binding); if (kind === 'd1') this.draft.schema_ready = false;
    };
    picker.addEventListener('change', changed); bindingName.addEventListener('change', changed); search.addEventListener('input', render);
    const refresh = async () => { resources = list(await this.api('resources', { kind })); render(); if (!resources.length) status.replaceChildren(note(tr("No {p0} resources found. Create one explicitly or open the resource module.", { p0: kind }))); else status.replaceChildren(); };
    const status = el('div', { 'aria-live': 'polite' });
    container.append(el('h3', {}, `${suggested} · ${kind.toUpperCase()}`), label(tr("Binding name"), bindingName, tr("Your code accesses this resource as env.{p0}.", { p0: suggested }), "workers.binding"), search, label(tr("Account resource"), picker, '', "workers.binding"), status, button(tr("Refresh resources"), () => this.task(refresh)));
    if (['d1', 'kv', 'r2'].includes(kind)) container.append(button(tr("Create new resource"), () => this.task(async () => {
      const name = await ask(tr("Create {p0} resource", { p0: kind.toUpperCase() }), 'resource-name'); if (name == null) return;
      if (!await confirmed(tr("Create resource on Cloudflare?"), tr("Create {p0} “{p1}” in this account. Provider plan and costs apply. It will remain if a later Worker upload fails.", { p0: kind, p1: name }))) return;
      const created = await this.api('resource_create', { kind, name, confirmed: true });
      this.message(tr("Resource created: {p0}. It is retained independently of the Worker.", { p0: created.uuid || created.id || created.name || name })); await refresh(); picker.value = key(created); changed();
    })));
    container.append(link(tr("Open resource module"), ({ d1: '/databases', r2: '/drive', kv: `https://dash.cloudflare.com/${this.ctx.account}/workers/kv/namespaces`, email: '/mail', service: '/workers' })[kind]));
    this.task(refresh).catch(() => {}); return container;
  }
  extraDraftConfiguration() {
    const section = el('details', {}, el('summary', {}, tr("Additional bindings, variables & secrets")));
    const changes = el('div'); const render = () => changes.replaceChildren(...this.draft.bindings.map(change => el('div', { class: 'ws-binding-row' }, el('code', {}, change.name), el('span', {}, `${change.op} · ${change.binding?.type || 'binding'}`), button(tr("Remove draft change"), () => { this.draft.bindings = this.draft.bindings.filter(b => b !== change); this.dirty = true; render(); }))));
    render();
    const kind = select([['d1', 'D1'], ['kv', 'KV'], ['r2', 'R2'], ['service', tr("Service")], ['email', tr("Email")]], 'd1'); const picker = el('div');
    const variableName = input('VARIABLE_NAME'); const variableValue = input(tr("Plain text value")); const secretName = input('SECRET_NAME'); const secretFields = el('div');
    section.append(changes, el('div', { class: 'ws-actions' }, kind, button(tr("Choose binding"), () => picker.replaceChildren(this.resourcePicker(kind.value, ({ d1: 'DB', kv: 'CACHE', r2: 'BUCKET', service: 'SERVICE', email: 'EMAIL' })[kind.value])))), picker, label(tr("Variable name"), variableName, '', "workers.secrets"), label(tr("Plain text value"), variableValue), button(tr("Stage variable"), () => { this.upsertBinding({ type: 'plain_text', name: variableName.value, text: variableValue.value }); render(); }), label(tr("Secret name"), secretName, '', "workers.secrets"), button(tr("Add write-only secret"), () => { if (!/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(secretName.value)) return this.message(tr("Use a JavaScript identifier for the secret name."), 'bad'); secretFields.append(this.secretInput(secretName.value)); }), secretFields);
    if (this.draft.crons?.length) { const crons = el('textarea', { class: 'input', rows: '3', 'aria-label': tr("Imported cron schedules in UTC") }, this.draft.crons.join('\n')); crons.addEventListener('input', () => { this.draft.crons = crons.value.split('\n').map(v => v.trim()).filter(Boolean); this.dirty = true; }); section.append(label(tr("Imported cron schedules (one per line, UTC)"), crons, '', "workers.cron")); }
    return section;
  }
  advanced() {
    const date = input('YYYY-MM-DD', this.draft.compatibility_date, 'date'); const flags = input(tr("comma-separated flags"), this.draft.compatibility_flags.join(', '));
    const entry = select(this.draft.files.filter(f => /\.m?js$/.test(f.path)).map(f => [f.path, f.path]), this.draft.entrypoint);
    date.disabled = flags.disabled = Boolean(this.draft.base);
    date.addEventListener('change', () => { this.draft.compatibility_date = date.value; this.dirty = true; });
    flags.addEventListener('change', () => { this.draft.compatibility_flags = flags.value.split(',').map(f => f.trim()).filter(Boolean); this.dirty = true; });
    entry.addEventListener('change', () => { this.draft.entrypoint = entry.value; this.dirty = true; });
    return el('details', {}, el('summary', {}, tr("Advanced settings")), label(tr("Entrypoint"), entry, '', "workers.entrypoint"), label(tr("Compatibility date (UTC)"), date, '', "workers.compatibility"), label(tr("Compatibility flags"), flags, tr("nodejs_compat permits supported Node built-ins; it does not bundle npm packages. Existing date and flags are preserved."), "workers.compatibility"));
  }
  async deployNew(control) {
    await this.task(async () => {
      checkSyntax(this.draft.files); this.message(tr("Checking source, resources and deployment effects…"));
      if (this.draft.template === 'd1' && !this.draft.schema_ready) throw new Error(tr("Initialize the example schema or confirm that the selected database has the displayed table."));
      const plan = await this.api('validate', this.draft);
      if (!await confirmed(tr("Deploy Worker?"), tr("{p0} {p1} {p2} bindings configured. Secrets are sent write-only. Provider plan limits apply.", { p0: tr(plan.effects || ''), p1: this.draft.public ? tr("This publishes a public HTTPS endpoint; review template authentication.") : tr("workers.dev and preview URLs will be disabled after upload; provider defaults can briefly apply."), p2: this.draft.bindings.filter(b => b.op === 'upsert').length }))) return;
      this.message(tr("Submitting Worker upload to Cloudflare. Endpoint and trigger setup is verified afterward…"));
      const result = await this.api('upload', { ...this.draft, confirmed: true });
      this.draft.secrets = []; this.content.querySelectorAll('.ws-secret-field input').forEach(field => { field.value = ''; });
      this.dirty = false; this.message(`${result.message} ${result.steps?.filter(s => s.state === 'failed').map(s => `${s.step}: ${s.error}`).join(' ') || ''}`, result.steps?.some(s => s.state === 'failed') ? 'warn' : '');
      await this.open(this.draft.name);
    }, control);
  }
  async newCode() {
    this.resetView(); this.content.append(el('div', { class: 'ws-toolbar' }, button(tr("Back to configuration"), () => this.createFromDraft()), button(tr("Deploy Worker"), () => this.deployNew(), true), button(tr("Export draft"), () => this.exportDraft())));
    this.codePanel(this.content, false);
  }
  createFromDraft() {
    this.resetView(); const config = el('div', { class: 'ws-configure' }); this.content.append(el('h2', {}, this.draft.name), config);
    // Preserve selected bindings, source and pending input; do not recreate a template draft.
    this.configureNew(config, this.template || { id: '', title: 'Worker' });
  }
  async importFiles(files) {
    if (files.length > 256 || files.reduce((n, f) => n + f.size, 0) > 16 * 1024 * 1024) throw new Error(tr("Import is limited to 256 files and 16 MiB compressed/input bytes."));
    if (files.filter(f => ['wrangler.json', 'wrangler.jsonc', 'wrangler.toml'].includes(f.name)).length > 1) throw new Error(tr("Choose one Wrangler configuration file; multiple configurations are ambiguous."));
    const firstRoot = files[0]?.webkitRelativePath?.split('/')[0]; const root = firstRoot && files.every(f => f.webkitRelativePath?.startsWith(firstRoot + '/')) ? firstRoot + '/' : '';
    const zip = files.find(f => f.name.endsWith('.zip'));
    if (zip) { if (files.length !== 1) throw new Error(tr("Import one ZIP at a time.")); return this.api('import', { zip: base64(await zip.arrayBuffer()) }); }
    const modules = []; let config = null;
    for (const file of files) {
      if (file.size > 8 * 1024 * 1024) throw new Error(tr("Individual files cannot exceed 8 MiB."));
      const path = file.webkitRelativePath || file.name;
      if (['README.md', '.dev.vars.example'].includes(file.name)) continue;
      if (['wrangler.json', 'wrangler.jsonc'].includes(file.name)) { config = JSON5.parse(await file.text()); continue; }
      if (file.name === 'wrangler.toml') return this.api('import', { toml: await file.text(), files: await this.readModules(files.filter(f => f !== file && !['README.md', '.dev.vars.example'].includes(f.name)), root) });
      modules.push(...await this.readModules([file], root));
    }
    checkSyntax(modules); return this.api('import', { files: modules, config });
  }
  async readModules(files, root = '') {
    return Promise.all(files.map(async file => {
      const path = (file.webkitRelativePath || file.name).slice(root.length); const type = mime(path);
      return { path, content_type: type, ...(['application/wasm', 'application/octet-stream'].includes(type) ? { base64: base64(await file.arrayBuffer()) } : { text: await file.text() }) };
    }));
  }
  applyConfig(config) {
    const d = this.draft;
    if (config.name) d.name = config.name; if (config.compatibility_date) d.compatibility_date = config.compatibility_date;
    d.compatibility_flags = config.compatibility_flags || []; d.bindings = [];
    for (const [name, text] of Object.entries(config.vars || {})) this.upsertBinding({ type: 'plain_text', name, text: String(text) });
    for (const [field, type, sourceKey, targetKey] of [['d1_databases', 'd1', 'database_id', 'id'], ['kv_namespaces', 'kv_namespace', 'id', 'namespace_id'], ['r2_buckets', 'r2_bucket', 'bucket_name', 'bucket_name'], ['services', 'service', 'service', 'service']]) {
      for (const binding of config[field] || []) this.upsertBinding({ type, name: binding.binding, [targetKey]: binding[sourceKey], ...(binding.environment ? { environment: binding.environment } : {}), ...(binding.jurisdiction ? { jurisdiction: binding.jurisdiction } : {}) });
    }
    for (const binding of config.send_email || []) this.upsertBinding({ type: 'send_email', name: binding.name, destination_address: binding.destination_address });
    d.crons = config.triggers?.crons || []; d.cron = null;
  }
  async open(name) {
    if (!await this.guard()) return;
    this.sourceBlocker = null; this.dirty = false; this.draft = null; this.current = name; this.generation++; const generation = this.generation;
    this.resetView(); this.content.append(note(tr("Reading {p0}…", { p0: name })));
    await this.task(async () => {
      const detail = await this.api('detail', {}, name); if (generation !== this.generation) return;
      this.detail = detail; this.summaries.set(name, { state: list(detail.snapshot.deployments).length ? 'active' : detail.issues?.length ? 'unknown' : 'none', url: this.endpoint() }); this.renderWorkspace();
    });
  }
  endpoint() {
    const detail = this.detail; if (!detail) return null;
    const sub = detail.account_subdomain?.data?.subdomain;
    const active = list(detail.snapshot.deployments)[0];
    return detail.subdomain?.data?.enabled === true && sub && list(active?.versions).length > 0 ? `https://${this.current}.${sub}.workers.dev` : null;
  }
  renderWorkspace() {
    this.resetView(); const endpoint = this.endpoint();
    const status = endpoint ? tr('Active deployment · workers.dev enabled') : list(this.detail.snapshot.deployments).length ? tr('Deployment exists · endpoint unavailable or disabled') : tr('No verified deployment');
    const header = el('div', { class: 'ws-workspace-head', 'data-tour':'workers.live-url' }, el('div', {}, button(tr("All Workers"), () => this.overview()), el('h2', {}, this.current), el('div', { class: 'ws-actions' }, el('span', { class: 'ws-badge' }, this.detail.source), el('span', {}, status))));
    if (endpoint) header.append(el('div', { class: 'ws-actions' }, el('code', {}, endpoint), button(tr("Copy URL"), () => this.copy(endpoint)), link(tr("Open endpoint"), endpoint)));
    else header.append(note(tr("An endpoint becomes live here only after active deployment and enabled routing are read from Cloudflare.")));
    header.append(link(tr("Open Cloudflare"), this.detail.dashboard), this.detail.source === 'Git' && link(tr("Open Deploy"), '/pages'));
    const tabs = ['Overview', 'Code', 'Bindings', 'Variables & Secrets', 'Deployments', 'Logs', 'Triggers & Domains', 'Settings'];
    this.panel = el('section', { class: 'ws-panel', role: 'tabpanel', tabindex: '-1' });
    const nav = el('div', { class: 'ws-tabs', role: 'tablist', 'aria-label': tr("Worker sections") });
    tabs.forEach((tab, index) => {
      const control = el('button', { class: 'ws-tab', type: 'button', role: 'tab', id: `ws-tab-${index}`, 'aria-selected': 'false', tabindex: '-1', 'data-tab': tab, onclick: () => this.showTab(tab) }, tr(tab));
      const anchors = {Overview:'workers.tab.playground',Code:'workers.tab.code',Bindings:'workers.tab.bindings','Variables & Secrets':'workers.tab.secrets',Deployments:'workers.tab.versions',Logs:'workers.tab.logs','Triggers & Domains':'workers.tab.domains'};
      if (anchors[tab]) control.dataset.tour = anchors[tab];
      control.addEventListener('keydown', event => {
        if (['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) { event.preventDefault(); const next = event.key === 'Home' ? 0 : event.key === 'End' ? tabs.length - 1 : (index + (event.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length; nav.children[next].focus(); this.showTab(tabs[next]); }
      }); nav.append(control);
    });
    this.content.append(header, nav, this.panel); this.nav = nav; this.showTab('Overview');
  }
  async showTab(tab) {
    this.tab = tab; this.clearEditor(); this.socket?.close(); this.socket = null; this.playController?.abort();
    [...this.nav.children].forEach(node => { const selected = node.dataset.tab === tab; node.setAttribute('aria-selected', String(selected)); node.tabIndex = selected ? 0 : -1; if (selected) this.panel.setAttribute('aria-labelledby', node.id); });
    const panel = this.panel; panel.replaceChildren(); panel.dataset.tour = ({Overview:'workers.playground',Code:'workers.code-pane',Bindings:'workers.bindings-pane',Deployments:'workers.versions-pane',Logs:'workers.logs-pane'})[tab] || 'workers.settings'; const current = this.current; const generation = this.generation;
    const valid = () => !this.disposed && this.current === current && this.tab === tab && this.generation === generation;
    await this.task(async () => {
      if (tab === 'Overview') {
        const snap = this.detail.snapshot; const active = list(snap.deployments)[0]; const latest = list(snap.versions)[0];
        panel.append(el('div', { class: 'ws-status-grid' }, this.stat(tr("Production versions"), list(active?.versions).map(v => `${v.version_id} · ${v.percentage}%`).join('\n') || tr('Unavailable')), this.stat(tr("Latest uploaded version"), latest?.id || tr('Unavailable')), this.stat(tr("Local draft"), this.dirty ? tr('Unsaved changes') : tr('No unsaved changes'))));
        if (this.detail.source === 'Unknown') panel.append(note(tr("Management source is unknown. Git or Dashboard changes may overwrite direct edits; review the repository association before saving."), 'warn'));
        if (this.detail.edit_blocker) panel.append(note(this.detail.edit_blocker, 'warn'));
        panel.append(el('div', { class: 'fa-section-label' }, el('h3', {}, tr("HTTP Playground")), workspaceHelp("workers.playground")), this.playground(), el('h3', {}, tr("Analytics")));
        const windowSelect = select([['1h', tr("Last hour")], ['24h', tr("Last 24 hours")], ['7d', tr("Last 7 days")]], '24h'); const metrics = el('div');
        const load = button(tr("Load metrics"), () => this.task(async () => { const data = await this.api('analytics', { window: windowSelect.value }); if (!valid()) return; metrics.replaceChildren(note(tr(data.note || ''))); if (data.errors?.length) metrics.append(note(JSON.stringify(data.errors), 'warn')); const rows = data.data?.viewer?.accounts?.[0]?.workersInvocationsAdaptive || []; if (!rows.length) metrics.append(note(tr("No metric rows available for this time window. This is not proof of health."))); else metrics.append(this.metricsTable(rows)); }, load));
        panel.append(el('div', { class: 'ws-actions' }, windowSelect, load), metrics);
      } else if (tab === 'Code') {
        if (!this.draft) { panel.append(note(tr("Downloading deployed modules…"))); const source = await this.api('source'); if (!valid()) return; const settings = source.settings || this.detail.snapshot.settings;
          this.draft = { name: current, files: source.files, entrypoint: source.entrypoint || source.files[0]?.path, base: source.base, compatibility_date: settings.compatibility_date || '', compatibility_flags: settings.compatibility_flags || [], bindings: [], secrets: [], public: false, template: '' }; this.sourceBlocker = source.read_only; }
        panel.replaceChildren(note(tr("Deployed modules/bundle; this is not the original Git/TypeScript project. Drafts live only in this tab.")));
        if (this.sourceBlocker) panel.append(note(this.sourceBlocker, 'warn'));
        const save = button(tr("Save version"), () => this.saveVersion(save), true); save.dataset.tour = 'workers.version.save'; save.disabled = Boolean(this.sourceBlocker || this.detail.edit_blocker);
        const deploy = button(tr("Deploy draft"), () => this.saveVersion(deploy, true)); deploy.dataset.tour = 'workers.deploy'; deploy.disabled = save.disabled;
        panel.append(el('div', { class: 'ws-actions' }, save, deploy, workspaceHelp('workers.versions'), button(tr("Export source"), () => this.exportCurrent()), button(tr("Reload from Cloudflare"), async () => { if (await this.guard()) { this.dirty = false; this.draft = null; this.showTab('Code'); } })));
        this.codePanel(panel, Boolean(this.sourceBlocker || this.detail.edit_blocker)); panel.append(this.advanced());
      } else if (tab === 'Bindings') this.bindingsPanel(panel);
      else if (tab === 'Variables & Secrets') await this.variablesPanel(panel, valid);
      else if (tab === 'Deployments') await this.deploymentsPanel(panel, valid);
      else if (tab === 'Logs') this.logsPanel(panel);
      else if (tab === 'Triggers & Domains') await this.triggersPanel(panel, valid);
      else if (tab === 'Settings') this.settingsPanel(panel);
    });
  }
  stat(title, value) { return el('div', { class: 'ws-stat' }, el('span', {}, title), el('strong', {}, value)); }
  metricsTable(rows) {
    return el('div', { class: 'ws-table-wrap' }, el('table', { class: 'ws-table' }, el('thead', {}, el('tr', {}, [tr("Time"), tr("Outcome"), tr("Requests"), tr("Errors"), tr("CPU P50 (µs)"), tr("CPU P99 (µs)")].map(t => el('th', {}, t)))), el('tbody', {}, rows.map(r => el('tr', {}, [r.dimensions?.datetime, r.dimensions?.status, r.sum?.requests, r.sum?.errors, r.quantiles?.cpuTimeP50, r.quantiles?.cpuTimeP99].map(v => el('td', {}, v ?? tr('Unavailable'))))))));
  }
  codePanel(panel, readOnly) {
    const workspace = el('div', { class: 'ws-code-layout' }); const tree = el('div', { class: 'ws-file-tree', 'aria-label': tr("Module files") }); const host = el('div', { class: 'ws-editor', 'aria-label': tr("JavaScript editor") }); const fileLabel = el('span', { class: 'ws-current-file' }, this.draft.entrypoint);
    const selected = this.draft.files.find(f => f.path === this.draft.entrypoint && f.text != null)?.path || this.draft.files.find(f => f.text != null)?.path;
    const toolbar = el('div', { class: 'ws-toolbar', 'data-tour':'workers.code-toolbar' }, fileLabel, button(tr("Toggle file tree"), () => workspace.classList.toggle('ws-tree-hidden')));
    const rebuild = () => { this.clearEditor(); workspace.closest('.ws-dev-split')?.remove(); workspace.remove(); toolbar.remove(); this.codePanel(panel, readOnly); };
    for (const file of this.draft.files) tree.append(el('div', { class: 'ws-file-row' }, button(file.path, () => { if (file.text == null) { this.message(tr("Binary runtime module; export to download it.")); return; } this.editor?.select(file.path); fileLabel.textContent = file.path; }), !readOnly && button(tr("Rename"), async () => {
      const path = await ask(tr("Rename module"), 'relative/path.js', file.path); if (!path || path === file.path) return;
      if (this.draft.files.some(f => f.path === path)) { this.message(tr("Duplicate file path."), 'bad'); return; }
      if (!await confirmed(tr("Rename module?"), tr("Imports are not automatically refactored. Update any references before saving."))) return;
      if (this.draft.entrypoint === file.path) this.draft.entrypoint = path; file.path = path; file.content_type = mime(path); this.dirty = true; rebuild();
    }), !readOnly && button(tr("Delete"), async () => { if (await confirmed(tr("Delete module?"), tr("{p0} will be removed from this draft only. Update imports and entrypoint before upload.", { p0: file.path }))) { this.draft.files = this.draft.files.filter(f => f !== file); this.dirty = true; rebuild(); } })));
    if (!readOnly) tree.append(button(tr("Add file"), async () => { const path = await ask(tr("Add module"), 'module.js'); if (!path) return; if (this.draft.files.some(f => f.path === path)) return this.message(tr("Duplicate file path."), 'bad'); this.draft.files.push({ path, content_type: mime(path), text: '' }); this.dirty = true; rebuild(); }));
    toolbar.append(button(tr("Search"), () => this.editor?.action('actions.find')), button(tr("Format document"), () => this.editor?.action('editor.action.formatDocument')), button(tr("Format selection"), () => this.editor?.action('editor.action.formatSelection')), button(tr("Fullscreen"), () => { workspace.classList.toggle('ws-fullscreen'); }));
    workspace.append(tree, host, el('button', { class: 'btn btn--secondary ws-exit-fullscreen', type: 'button', onclick: () => workspace.classList.remove('ws-fullscreen') }, tr("Exit fullscreen")));
    if (this.current) {
      const left = el('div', { class: 'ws-editor-pane' }, toolbar, workspace);
      const right = el('aside', { class: 'ws-play-pane' }, el('div', { class: 'fa-section-label' }, el('h3', {}, tr("HTTP Playground")), workspaceHelp("workers.playground")), this.playground());
      const split = el('div', { class: 'ws-dev-split' }, left, right); panel.append(split);
    } else panel.append(toolbar, workspace);
    const escape = event => { if (event.key === 'Escape') workspace.classList.remove('ws-fullscreen'); }; workspace.addEventListener('keydown', escape);
    const generation = this.editorGeneration;
    const version = document.querySelector('meta[name="asset-ver"]')?.content || '';
    let stylesheet = document.querySelector('link[data-workers-editor]'); if (!stylesheet) { stylesheet = el('link', { rel: 'stylesheet', href: `/js/workers-editor.css?v=${encodeURIComponent(version)}`, 'data-workers-editor': '' }); document.head.append(stylesheet); }
    import(`/js/workers-editor.js?v=${encodeURIComponent(version)}`).then(({ openEditor }) => {
      if (this.disposed || !host.isConnected || generation !== this.editorGeneration) return;
      this.editor = openEditor(host, this.draft.files, selected, readOnly, (path, text) => { const file = this.draft.files.find(f => f.path === path); if (file) { file.text = text; this.dirty = true; fileLabel.dataset.dirty = 'true'; } }, () => this.current ? this.saveVersion() : this.deployNew());
    }).catch(error => { if (host.isConnected) host.replaceChildren(note(tr("Monaco could not load: {p0}", { p0: error.message }), 'bad')); });
  }
  async saveVersion(control, deploy = false) {
    if (this.saving) return;
    this.saving = true;
    await this.task(async () => {
      if (this.sourceBlocker || this.detail.edit_blocker) throw new Error(this.sourceBlocker || this.detail.edit_blocker);
      checkSyntax(this.draft.files); const plan = await this.api('validate', this.draft);
      if (!await confirmed(deploy ? tr("Upload and deploy draft?") : tr("Save inactive version?"), deploy ? tr("Upload this draft, then promote the returned version to 100% production traffic. If promotion fails, the saved version remains available for retry; code rollback does not restore data.") : tr("{p0} Bindings will be inherited strictly from the verified latest version. This does not route production traffic to the new version.", { p0: tr(plan.effects || '') }))) return;
      const result = await this.api('upload', { ...this.draft, confirmed: true });
      this.dirty = false; this.message(tr("Version saved: {p0}. Open Deployments to promote. Production was not changed.", { p0: result.version_id || tr("ID unavailable; refresh history") }));
      this.draft.secrets = []; this.draft = null; this.detail = await this.api('detail');
      if (deploy && result.version_id) { try { await this.api('promote', { versions: [{ version_id: result.version_id, percentage: 100 }], base: this.detail.base, confirmed: true }); this.detail = await this.api('detail'); this.message(tr("Version {p0} promoted; active state was refreshed.", { p0: result.version_id })); } catch (error) { this.message(tr("Version {p0} saved, but promotion failed: {p1}. Retry that version from Deployments without uploading again.", { p0: result.version_id, p1: error.message }), 'warn'); } }
      await this.showTab('Deployments');
    }, control); this.saving = false;
  }
  async ensureDraft() {
    if (this.draft) return;
    const source = await this.api('source'); const settings = source.settings || this.detail.snapshot.settings;
    if (source.read_only || this.detail.edit_blocker) throw new Error(source.read_only || this.detail.edit_blocker);
    this.draft = { name: this.current, files: source.files, entrypoint: source.entrypoint, base: source.base, compatibility_date: settings.compatibility_date, compatibility_flags: settings.compatibility_flags || [], bindings: [], secrets: [], template: '', public: false };
  }
  bindingsPanel(panel) {
    panel.append(note(tr("Bindings connect this Worker to account resources. Changes are staged into an inactive version. Removing a binding never deletes the resource.")));
    const bindings = this.detail.snapshot.settings.bindings || [];
    const table = el('div', { class: 'ws-binding-list' });
    for (const binding of bindings) {
      const remove = button(tr("Detach in draft"), () => this.task(async () => {
        await this.ensureDraft(); if (!await confirmed(tr("Detach binding?"), tr("{p0} will be removed from the next version. Its resource/data will remain.", { p0: binding.name }))) return;
        this.draft.bindings = this.draft.bindings.filter(b => b.name !== binding.name); this.draft.bindings.push({ op: 'remove', name: binding.name }); this.dirty = true; this.message(tr("{p0} staged for removal. Save version, then promote to apply.", { p0: binding.name }));
      })); remove.disabled = Boolean(this.detail.edit_blocker);
      table.append(el('article', { class: 'ws-binding-row' }, el('code', {}, binding.name), el('span', {}, binding.type), el('small', {}, binding.id || binding.namespace_id || binding.bucket_name || binding.service || (binding.type === 'secret_text' ? tr("Write-only value") : tr("Preserved by strict inheritance"))), remove));
    }
    if (!bindings.length) table.append(note(tr("No bindings returned.")));
    panel.append(table);
    const kind = select([['d1', tr("D1 database")], ['kv', tr("KV namespace")], ['r2', tr("R2 bucket")], ['service', tr("Worker service")], ['email', tr("Email destination")]], 'd1'); const picker = el('div', {'data-tour':'workers.binding.form'});
    const add = button(tr("Add binding"), () => this.task(async () => { await this.ensureDraft(); picker.replaceChildren(this.resourcePicker(kind.value, ({ d1: 'DB', kv: 'CACHE', r2: 'BUCKET', service: 'SERVICE', email: 'EMAIL' })[kind.value])); })); add.disabled = Boolean(this.detail.edit_blocker); add.dataset.tour='workers.binding.add';
    const saveBinding=button(tr("Save binding version"), () => this.saveVersion()); saveBinding.dataset.tour='workers.binding.save';
    panel.append(el('div', { class: 'ws-actions' }, kind, add, saveBinding), picker);
  }
  async variablesPanel(panel, valid) {
    const names = await this.api('secrets'); if (!valid()) return;
    panel.append(note(tr("Secret values cannot be read. Secret writes/deletes can deploy immediately; variable changes are staged as a version.")));
    const bindings = this.detail.snapshot.settings.bindings || [];
    for (const variable of bindings.filter(b => b.type === 'plain_text')) panel.append(el('div', { class: 'ws-binding-row' }, el('code', {}, variable.name), el('span', {}, variable.text), button(tr("Edit variable"), () => this.task(async () => { await this.ensureDraft(); const value = await ask(tr("Set {p0}", { p0: variable.name }), tr("Value"), variable.text); if (value !== null) { this.upsertBinding({ type: 'plain_text', name: variable.name, text: value }); this.message(tr("Variable staged. Save version and promote to apply.")); } }))));
    const variableName = input('APP_NAME'); const variableValue = input(tr("Value"));
    panel.append(label(tr("Variable name"), variableName, '', "workers.secrets"), label(tr("Variable value"), variableValue), button(tr("Stage variable"), () => this.task(async () => { await this.ensureDraft(); this.upsertBinding({ type: 'plain_text', name: variableName.value, text: variableValue.value }); this.message(tr("Variable staged into the current draft.")); })), button(tr("Save variable version"), () => this.saveVersion()));
    panel.append(el('div', { class: 'fa-section-label' }, el('h3', {}, tr("Write-only secrets")), workspaceHelp("workers.secrets")));
    list(names).forEach(secret => panel.append(el('div', { class: 'ws-binding-row' }, el('code', {}, secret.name), el('span', {}, '••••••••'), button(tr("Delete secret"), () => this.secretMutation('secret_delete', { name: secret.name })))));
    const name = input('API_KEY'); const value = input(tr("New value"), '', 'password'); value.autocomplete = 'new-password';
    const save = button(tr("Save and deploy secret"), async () => { const pending = value.value; value.value = ''; await this.secretMutation('secret_put', { name: name.value, value: pending }); }); save.disabled = Boolean(this.detail.edit_blocker);
    panel.append(label(tr("Secret name"), name, '', "workers.secrets"), label(tr("New secret value"), value), save);
  }
  async secretMutation(action, input) {
    if (this.dirty) return this.message(tr("Save or discard the current draft before changing production secrets."), 'warn');
    if (!await confirmed(tr("Change production secret?"), tr("This action can create an immediate production deployment. The old value cannot be read or restored by FlareArc."), '', 'workers.secrets')) return;
    await this.task(async () => { await this.api(action, { ...input, base: this.detail.base, confirmed: true }); this.message(tr("Secret mutation confirmed by Cloudflare.")); this.detail = await this.api('detail'); this.draft = null; await this.showTab('Variables & Secrets'); });
  }
  async deploymentsPanel(panel, valid) {
    const data = await this.api('versions'); if (!valid()) return;
    const active = list(data.deployments)[0]; const versions = list(data.versions);
    panel.append(note(tr("Saving a version does not deploy it. Promote or rollback changes production traffic. Database/storage contents, cron and domains are not restored by a rollback.")), el('div', { class: 'fa-section-label' }, el('h3', {}, tr("Active deployment")), workspaceHelp("workers.versions")), pre(active || tr("No verified deployment")));
    for (const version of versions) {
      panel.append(el('article', { class: 'ws-version' }, el('div', {}, el('code', {}, version.id), el('p', {}, version.metadata?.created_on || version.created_on || tr("Time unavailable")), el('small', {}, version.annotations?.['workers/message'] || tr("No version message"))), button(tr("Deploy 100% / rollback"), () => this.promote([{ version_id: version.id, percentage: 100 }]))));
    }
    if (!versions.length) panel.append(note(tr("No versions returned; check permissions and eligibility in Dashboard.")));
    if (versions.length >= 2) {
      const options = versions.map(v => [v.id, v.id]); const a = select(options, versions[0].id); const b = select(options, versions[1].id); const percentage = input(tr("Traffic % to first version"), '10', 'number'); percentage.min = '0.001'; percentage.max = '99.999'; percentage.step = '0.001';
      panel.append(el('h3', {}, tr("Gradual deployment")), label(tr("First version"), a, '', "workers.versions"), label(tr("Second version"), b, '', "workers.versions"), label(tr("First version traffic (%)"), percentage, '', "workers.versions"), button(tr("Review traffic split"), () => this.promote([{ version_id: a.value, percentage: Number(percentage.value) }, { version_id: b.value, percentage: 100 - Number(percentage.value) }])));
    }
    panel.append(el('details', {}, el('summary', {}, tr("Deployment history")), pre(data.deployments)));
  }
  async promote(versions) {
    if (this.dirty) return this.message(tr("Save or discard your draft before changing production traffic."), 'warn');
    if (!await confirmed(tr("Change production traffic?"), tr("Current: {p0}. Target: {p1}. Rollback restores code versions, not data or external configuration.", { p0: JSON.stringify(list(this.detail.snapshot.deployments)[0]?.versions || []), p1: JSON.stringify(versions) }))) return;
    await this.task(async () => { const result = await this.api('promote', { versions, base: this.detail.base, confirmed: true }); this.message(tr("Deployment accepted: {p0}. Active traffic is read back from Cloudflare.", { p0: result.deployment.id || tr("refresh for ID") })); this.detail = await this.api('detail'); this.draft = null; this.renderWorkspace(); await this.showTab('Deployments'); });
  }
  logsPanel(panel) {
    const output = el('div', { class: 'ws-log-events', tabindex: '0', 'aria-label': tr("Sanitized live log events") });
    const search = input(tr("Search sanitized logs")); const outcome = select([['all', tr("All outcomes")], ['ok', tr("OK")], ['exception', tr("Exception")], ['error', tr("Errors")]], 'all');
    let paused = false; this.logs = []; let dropped = 0; let bytes = 0;
    const status = note(tr("Tail stopped. No historical logs are stored by FlareArc."));
    const render = () => {
      if (paused) return; const atEnd = output.scrollTop + output.clientHeight >= output.scrollHeight - 32;
      output.replaceChildren(...this.logs.filter(item => (!search.value || item.text.toLowerCase().includes(search.value.toLowerCase())) && (outcome.value === 'all' || item.event.outcome === outcome.value || outcome.value === 'error' && item.event.exceptions?.length)).map(item => el('pre', {}, item.text)));
      if (atEnd) output.scrollTop = output.scrollHeight;
    };
    search.addEventListener('input', render); outcome.addEventListener('change', render);
    const start = button(tr("Start tail"), () => {
      if (this.socket) return;
      const url = new URL('/ws/workers', location.href); url.protocol = location.protocol === 'https:' ? 'wss:' : 'ws:';
      let tailFailed = false; const socket = new WebSocket(url); this.socket = socket; setText(status, tr("Connecting to Cloudflare tail…"));
      socket.onopen = () => socket.send(JSON.stringify({ ctx: this.ctx, name: this.current, action: 'tail' }));
      socket.onmessage = event => {
        let message; try { message = JSON.parse(event.data); } catch { return; }
        if (message.type === 'ready') setText(status, tr("Tail connected until {p0}. {p1}", { p0: message.expires_at, p1: tr(message.note || '') }));
        else if (message.type === 'error') { tailFailed = true; setText(status, tr("{p0} {p1}", { p0: message.error, p1: tr(message.recovery || '') })); }
        else if (message.type === 'event') {
          const text = JSON.stringify(message.event, null, 2); this.logs.push({ text, event: message.event }); bytes += new TextEncoder().encode(text).length;
          while (this.logs.length > 500 || bytes > 2 * 1024 * 1024) { bytes -= new TextEncoder().encode(this.logs.shift().text).length; dropped++; }
          if (dropped) setText(status, tr("Tail active. {p0} older events dropped by the bounded buffer. Provider sampling may also apply.", { p0: dropped })); render();
        }
      };
      socket.onclose = () => { if (this.socket === socket) this.socket = null; if (status.isConnected && !tailFailed) setText(status, tr(" Tail disconnected. Start again to reconnect; no automatic retries.")); };
      socket.onerror = () => { tailFailed = true; setText(status, tr("Tail connection failed. Reconnect permissions or open Dashboard Real-time logs.")); };
    });
    const pause = button(tr("Pause scroll"), () => { paused = !paused; setText(pause, paused ? tr("Resume scroll") : tr("Pause scroll")); if (!paused) render(); });
    start.dataset.tour='workers.logs.start';
    panel.append(note(tr("Redaction is best-effort. Do not log secrets in Worker code. Logs remain in this tab only; provider sampling and drops can occur. No events does not imply a healthy Worker.")), el('div', { class: 'ws-actions' }, start, button(tr("Stop tail"), () => { this.socket?.close(); this.socket = null; setText(status, tr("Tail stopped.")); }), pause, button(tr("Copy sanitized logs"), () => this.copy(this.logs.map(i => i.text).join('\n'))), link(tr("Dashboard Real-time logs"), `${this.detail.dashboard}/logs`)), el('div', { class: 'ws-toolbar' }, search, outcome), status, output);
  }
  async triggersPanel(panel, valid) {
    const data = await this.api('triggers'); if (!valid()) return;
    panel.append(el('div', { class: 'fa-section-label' }, el('h3', {}, tr("workers.dev & preview URLs")), workspaceHelp("workers.endpoint")));
    const endpoint = data.endpoint.data || {}; const enabled = el('input', { type: 'checkbox', checked: endpoint.enabled === true }); const previews = el('input', { type: 'checkbox', checked: endpoint.previews_enabled === true });
    panel.append(label(tr("Production workers.dev endpoint"), enabled, '', "workers.endpoint"), label(tr("Version preview URLs"), previews, '', "workers.endpoint"), button(tr("Save endpoint exposure"), () => this.task(async () => {
      if (!await confirmed(tr("Change public endpoints?"), tr("Production workers.dev: {p0}. Preview URLs: {p1}. Custom domains/routes may remain reachable. OAuth in FlareArc does not protect runtime traffic.", { p0: enabled.checked ? 'enabled' : 'disabled', p1: previews.checked ? 'enabled' : 'disabled' }))) return;
      await this.api('endpoint', { enabled: enabled.checked, previews_enabled: previews.checked, confirmed: true }); this.detail = await this.api('detail'); this.message(tr("Endpoint state read back from Cloudflare.")); this.showTab('Triggers & Domains');
    })));
    const addressHost = el('div'); panel.append(addressHost); const renderAddress = this.addressPanel(addressHost, () => enabled.checked); enabled.addEventListener('change', renderAddress);
    if (data.endpoint.error) panel.append(note(data.endpoint.error, 'warn'));
    panel.append(el('div', { class: 'fa-section-label' }, el('h3', {}, tr("Cron schedules · UTC")), workspaceHelp("workers.cron")));
    const schedules = list(data.schedules.data); const baseline = data.schedules.digest;
    const cron = input('0 * * * *', '0 * * * *');
    const preset = select([['0 * * * *', tr("Hourly (UTC)")], ['0 0 * * *', tr("Daily at midnight UTC")], ['0 0 * * MON', tr("Monday at midnight UTC")]], '0 * * * *'); preset.addEventListener('change', () => { cron.value = preset.value; });
    const update = async (add, remove = '') => {
      if (!await confirmed(tr("Change cron schedule?"), tr("{p0}{p1}Other schedules are preserved. Changes may take several minutes to propagate. No job is run by this action.", { p0: remove ? `Remove ${remove}. ` : '', p1: add ? `Add ${add} (UTC). ` : '' }))) return;
      await this.api('cron', { add, remove, base: baseline, confirmed: true }); this.message(tr("Cron update confirmed. Cloudflare handles execution.")); this.showTab('Triggers & Domains');
    };
    if (data.schedules.state === 'available') {
      schedules.forEach(s => panel.append(el('div', { class: 'ws-binding-row' }, el('code', {}, s.cron), button(tr("Edit cron"), () => this.task(async () => { const value = await ask(tr("Edit cron (UTC)"), tr("Five-field cron expression"), s.cron); if (value !== null) await update(value, s.cron); })), button(tr("Delete cron"), () => this.task(() => update('', s.cron))))));
      panel.append(label(tr("Preset"), preset), label(tr("Five-field expression (UTC)"), cron, tr("Arbitrary source may not export a scheduled handler. Verify your code; no Run now endpoint is created."), "workers.cron"), button(tr("Add cron"), () => this.task(() => update(cron.value))));
    } else panel.append(note(data.schedules.error || tr("Schedules unavailable"), 'warn'));
    panel.append(el('div', { class: 'fa-section-label' }, el('h3', {}, tr("Custom domains & routes")), workspaceHelp("workers.routing")), note(tr("A Custom Domain makes this Worker the origin. A Route runs in front of an existing proxied origin. Existing DNS/Tunnel/Pages associations are never overwritten. Certificate readiness may remain pending.")));
    const zones = Array.isArray(data.zones) ? data.zones : []; const zone = select(zones.map(z => [z.id, z.name]), zones[0]?.id); const hostname = input('api.your-domain'); const type = select([['domain_add', tr("Custom Domain")], ['route_add', tr("Route with existing proxied origin")]], 'domain_add'); const pattern = input('api.your-domain/*');
    panel.append(label(tr("Zone in this account"), zone, '', "workers.routing"), label(tr("Hostname"), hostname, '', "workers.routing"), label(tr("Routing type"), type, '', "workers.routing"), label(tr("Route pattern (routes only)"), pattern, '', "workers.routing"), button(tr("Connect hostname"), () => this.task(async () => {
      if (!await confirmed(tr("Connect public hostname?"), tr("{p0} → {p1}. This can affect public traffic and provision a certificate. Studio refuses existing DNS/domain/route conflicts.", { p0: hostname.value, p1: this.current }))) return;
      const result = await this.api(type.value, { zone_id: zone.value, hostname: hostname.value, pattern: pattern.value, confirmed: true }); this.message(tr("Cloudflare accepted the routing change. Review provisioning state below.")); this.showTab('Triggers & Domains');
    })));
    const domains = list(data.domains.data).filter(d => d.service === this.current);
    domains.forEach(d => panel.append(el('div', { class: 'ws-binding-row' }, el('code', {}, d.hostname), el('span', {}, d.status || tr("Provider domain attached; certificate readiness unknown")), button(tr("Remove domain"), () => this.task(async () => {
      if (!await confirmed(tr("Remove Worker domain?"), tr("{p0} will detach from this Worker. Other zones and DNS records are not deleted.", { p0: d.hostname }))) return;
      await this.api('domain_delete', { id: d.id, zone_id: d.zone_id, hostname: d.hostname, confirmed: true }); this.showTab('Triggers & Domains');
    })))));
    const routeOutput = el('div'); const routeZone = select(zones.map(z => [z.id, z.name]), zones[0]?.id);
    panel.append(el('h3', {}, tr("Zone routes")), label(tr("Zone to inspect routes"), routeZone), button(tr("Load routes"), () => this.task(async () => {
      const routes = await this.api('routes', { zone_id: routeZone.value }); if (!valid()) return;
      routeOutput.replaceChildren(...list(routes).filter(r => r.script === this.current).map(r => el('div', { class: 'ws-binding-row' }, el('code', {}, r.pattern), button(tr("Remove route"), () => this.task(async () => {
        const host = r.pattern.replace(/^https?:\/\//, '').split('/')[0];
        if (!await confirmed(tr("Remove Worker route?"), r.pattern)) return;
        await this.api('route_delete', { id: r.id, zone_id: routeZone.value, hostname: host, confirmed: true }); this.message(tr("Route removed. Refresh routes."));
      })))));
    })), routeOutput, el('h3', {}, tr("Access protection")), note(tr("FlareArc OAuth protects the control plane only. Review an Access application/policy for supported runtime hostnames through the existing Access module. No bypass policy is created.")), link(tr("Open Access applications"), '/applications'), link(tr("Open Mail triggers"), '/mail'), link(tr("Review queues and other triggers"), this.detail.dashboard));
  }
  settingsPanel(panel) {
    panel.append(el('div', { class: 'fa-section-label' }, el('h3', {}, tr("Diagnostics & limits")), workspaceHelp("workers.logs")), note(tr("Diagnostics use provider state only. Opening this page never invokes your production Worker.")), this.stat(tr("Source management"), tr(this.detail.source)), this.stat(tr("Direct editing"), this.detail.edit_blocker || tr("Eligible for guarded direct version upload")), this.stat(tr("Compatibility date"), this.detail.snapshot.settings.compatibility_date || tr("Unknown")), this.stat(tr("Worker plan / remaining quota"), tr("Unavailable from this response")));
    panel.append(el('p', {}, tr("Cloudflare reference limits: Free 100,000 requests/day, HTTP CPU 10 ms, memory 128 MB/isolate. These references are not your account usage or remaining allowance. D1, KV, R2 and Mail have separate limits.")), link(tr("Cloudflare current limits"), 'https://developers.cloudflare.com/workers/platform/limits/'), el('details', {}, el('summary', {}, tr("Provider settings")), pre(this.detail.snapshot.settings)), el('h3', {}, tr("Delete Worker")), note(tr("Deletion removes this Worker and its endpoints/cron. D1/KV/R2 resources remain. Git/service dependencies may exist; all dependencies cannot be verified here."), 'warn'));
    panel.append(button(tr("Inspect OAuth permissions"), () => this.task(async () => { const data = await this.api('permissions'); const diagnostics = el('details', { open: '' }, el('summary', {}, tr("OAuth grant and official registry")), pre(data)); panel.append(diagnostics); })), link(tr("Grant permissions"), '/auth/login?access=workers'));
    panel.append(button(tr("Delete Worker"), () => this.task(async () => {
      if (!await confirmed(tr("Delete this Worker?"), tr("Delete {p0}. Known bindings: {p1}. Source: {p2}. Dependent services may break. No force or storage cascade.", { p0: this.current, p1: (this.detail.snapshot.settings.bindings || []).map(b => b.name).join(', ') || tr("none returned"), p2: this.detail.source }), this.current)) return;
      await this.api('delete', { confirmation: this.current }); this.dirty = false; this.message(tr("Worker deletion confirmed by Cloudflare read-back.")); this.overview();
    })));
  }
  playground() {
    const endpoints = []; const endpoint = this.endpoint(); if (endpoint) endpoints.push(endpoint);
    for (const domain of list(this.detail?.domains?.data).filter(d => d.service === this.current && /^[a-z0-9.-]+$/.test(d.hostname))) endpoints.push(`https://${domain.hostname}`);
    const host = el('section', { class: 'ws-playground' });
    if (!endpoints.length) { host.append(note(tr("Enable and verify a Worker endpoint in Triggers & Domains before sending a request."))); return host; }
    const selected = select(endpoints.map(url => [url, url]), endpoints[0]); const method = select(['GET', 'HEAD', 'POST', 'PUT', 'PATCH', 'DELETE', 'OPTIONS'].map(v => [v, v]), 'GET'); const path = input('/path?query=value', '/health');
    const headers = el('textarea', { class: 'input', rows: '3', placeholder: '{"Content-Type":"application/json","Authorization":"Bearer REPLACE_ME"}', 'aria-label': tr("Request headers JSON") });
    const body = el('textarea', { class: 'input', rows: '4', placeholder: tr("Request body"), 'aria-label': tr("Request body") }); const output = el('div', { class: 'ws-play-response' });
    let last = null; const request = () => {
      if (!path.value.startsWith('/') || path.value.startsWith('//') || /[\\\u0000-\u001f]/.test(path.value) || path.value.length > 4096) throw new Error(tr("Use a relative /path within the selected endpoint."));
      const base = new URL(selected.value); const url = new URL(path.value, base);
      if (base.protocol !== 'https:' || url.origin !== base.origin || url.username || url.password) throw new Error(tr("Request must stay on the selected HTTPS endpoint."));
      const raw = headers.value.trim() ? JSON.parse(headers.value) : {}; if (!raw || Array.isArray(raw) || typeof raw !== 'object') throw new Error(tr("Headers must be a JSON object."));
      if (Object.entries(raw).some(([k, v]) => typeof v !== 'string' || /[\r\n]/.test(k + v) || /^(cookie|host|origin|referer|proxy-authorization)$/i.test(k))) throw new Error(tr("Invalid or browser-controlled header."));
      if (new TextEncoder().encode(body.value).length > 256 * 1024) throw new Error(tr("Request body exceeds 256 KiB."));
      return { url: url.href, method: method.value, headers: raw, body: ['GET', 'HEAD'].includes(method.value) ? undefined : body.value };
    };
    const send = button(tr("Send request"), () => this.task(async () => {
      const req = request(); if (!['GET', 'HEAD', 'OPTIONS'].includes(req.method) && !await confirmed(tr("Send request with side effects?"), tr("{p0} {p1}. This directly invokes your Cloudflare Worker once.", { p0: req.method, p1: req.url }))) return;
      this.playController?.abort(); const controller = new AbortController(); this.playController = controller; const start = performance.now(); const timer = setTimeout(() => controller.abort(), 30000);
      output.replaceChildren(note(tr("Sending {p0} {p1}…", { p0: req.method, p1: req.url })));
      try {
        const response = await fetch(req.url, { ...req, credentials: 'omit', redirect: 'error', signal: controller.signal, cache: 'no-store' });
        const reader = response.body?.getReader(); const chunks = []; let size = 0;
        if (reader) { try { for (;;) { const part = await reader.read(); if (part.done) break; size += part.value.length; if (size > 256 * 1024) { await reader.cancel(); throw new Error(tr("Response exceeds the 256 KiB preview limit.")); } chunks.push(part.value); } } finally { reader.releaseLock(); } }
        const bytes = new Uint8Array(size); let offset = 0; for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.length; }
        const mime = response.headers.get('content-type') || ''; const text = /json|text|javascript|xml/.test(mime) ? new TextDecoder().decode(bytes) : `Binary response: ${size} bytes (${mime || tr("unknown MIME")})`;
        let display = text; try { display = JSON.stringify(JSON.parse(text), null, 2); } catch {}
        last = { bytes, text: display, mime }; output.replaceChildren(note(tr("{p0} {p1} · {p2} ms · {p3} bytes", { p0: response.status, p1: response.statusText, p2: Math.round(performance.now() - start), p3: size })), pre(Object.fromEntries(response.headers)), pre(display), button(tr("Copy response"), () => this.copy(display)), button(tr("Download response"), () => download('worker-response.txt', bytes, 'application/octet-stream')));
      } catch (error) { if (output.isConnected) output.replaceChildren(note(error.name === 'AbortError' ? tr("Request cancelled or timed out after 30 seconds.") : tr("Browser request failed: {p0}. CORS, Access, redirects or network restrictions may prevent reading the response. Use cURL or open the endpoint; no server proxy is used.", { p0: error.message }), 'bad')); }
      finally { clearTimeout(timer); this.playController = null; }
    }, send));
    const language = select([['curl', 'cURL'], ['js', 'JavaScript fetch'], ['python', 'Python requests'], ['rust', 'Rust reqwest']], 'curl');
    host.append(el('div', { class: 'ws-toolbar' }, method, selected, path, send, button(tr("Cancel request"), () => this.playController?.abort())), label(tr("Headers (JSON; temporary only)"), headers, '', "workers.playground"), label(tr("Body"), body, '', "workers.playground"), el('div', { class: 'ws-actions' }, language, button(tr("Copy request snippet"), () => this.task(async () => { const req = request(); this.copy(snippet(req, language.value)); }))), output);
    send.dataset.tour='workers.playground.send';
    return host;
  }
  async copy(value) { await this.task(async () => { await navigator.clipboard.writeText(value); this.message(tr("Copied to clipboard.")); }); }
  async exportDraft() {
    await this.task(async () => { const { files, name, entrypoint, compatibility_date, compatibility_flags, bindings, cron, crons } = this.draft; const secret_names = this.draft.secrets.map(s => s.name); downloadZip(await this.api('export', { draft: { files, name, entrypoint, compatibility_date, compatibility_flags, bindings, cron, crons, secret_names } }, '')); this.message(tr("Draft exported without pending secret values. Review configuration before external deployment.")); });
  }
  async exportCurrent() { await this.task(async () => downloadZip(await this.api('export'))); }
}
function snippet(request, language) {
  request = { ...request }; const url = new URL(request.url); for (const key of url.searchParams.keys()) if (/token|secret|password|key|authorization|cookie/i.test(key)) url.searchParams.set(key, 'REPLACE_ME'); request.url = url.href;
  if (request.body) { try { const redact = value => Array.isArray(value) ? value.map(redact) : value && typeof value === 'object' ? Object.fromEntries(Object.entries(value).map(([key, value]) => [key, /token|secret|password|key|authorization|cookie/i.test(key) ? 'REPLACE_ME' : redact(value)])) : value; request.body = JSON.stringify(redact(JSON.parse(request.body))); } catch {} }
  const headers = Object.fromEntries(Object.entries(request.headers).map(([key, value]) => [key, /authorization|token|secret|key|cookie/i.test(key) ? (/^Bearer /i.test(value) ? 'Bearer REPLACE_ME' : 'REPLACE_ME') : value]));
  const shell = text => `'${String(text).replaceAll("'", "'\\''")}'`;
  const literal = value => JSON.stringify(value);
  if (language === 'curl') return `curl --max-time 30 --request ${request.method} ${shell(request.url)}${Object.entries(headers).map(([k, v]) => ` \\\n  --header ${shell(k + ': ' + v)}`).join('')}${request.body ? ` \\\n  --data-raw ${shell(request.body)}` : ''}`;
  if (language === 'js') return `const response = await fetch(${literal(request.url)}, ${JSON.stringify({ method: request.method, headers, ...(request.body ? { body: request.body } : {}), credentials: 'omit', redirect: 'error' }, null, 2)});\nconsole.log(response.status, await response.text());`;
  if (language === 'python') return `import requests\nresponse = requests.request(${literal(request.method)}, ${literal(request.url)}, headers=${JSON.stringify(headers)}, data=${literal(request.body || '')}, timeout=30, allow_redirects=False)\nprint(response.status_code, response.text)`;
  const rust = value => JSON.stringify(value).replace(/\\u([0-9a-fA-F]{4})/g, '\\u{$1}').replaceAll('\\b', '\\x08').replaceAll('\\f', '\\x0c');
  return `let client = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(std::time::Duration::from_secs(30)).build()?;\nlet response = client.request(reqwest::Method::${request.method}, ${rust(request.url)})${Object.entries(headers).map(([k, v]) => `\n    .header(${rust(k)}, ${rust(v)})`).join('')}${request.body ? `\n    .body(${rust(request.body)}.to_owned())` : ''}\n    .send().await?;\nprintln!("{}", response.text().await?);`;
}
