import JSON5 from 'json5';
import { parse } from 'acorn';
import { templates, schema } from './workers-templates.js';

// Every provider/code/log/response string enters the DOM as text, never HTML.
function el(tag, attrs = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attrs)) {
    if (key.startsWith('on')) node.addEventListener(key.slice(2).toLowerCase(), value);
    else if (key === 'class') node.className = value;
    else if (key === 'value') node.value = value;
    else if (key === 'checked') node.checked = value;
    else if (key === 'disabled') node.disabled = value;
    else if (value != null) node.setAttribute(key, value);
  }
  for (const child of children.flat(Infinity)) if (child != null && child !== false) node.append(child instanceof Node ? child : document.createTextNode(String(child)));
  return node;
}
const button = (text, action, primary = false) => el('button', { type: 'button', class: `btn ${primary ? 'btn--primary' : 'btn--secondary'}`, onclick: action }, text);
const note = (text, tone = '') => el('div', { class: `ws-note ${tone}`, role: tone === 'bad' ? 'alert' : 'status' }, text);
const list = value => Array.isArray(value) ? value : value?.items || value?.deployments || [];
const pre = value => el('pre', { class: 'ws-output', tabindex: '0' }, typeof value === 'string' ? value : JSON.stringify(value, null, 2));
const input = (placeholder, value = '', type = 'text') => el('input', { class: 'input', type, placeholder, 'aria-label': placeholder, value, autocomplete: 'off', spellcheck: 'false' });
const label = (text, control, hint = '') => el('label', { class: 'ws-field' }, el('span', {}, text), control, hint && el('small', {}, hint));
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
function confirmed(title, text, required = '') {
  return new Promise(resolve => {
    const dialog = el('dialog', { class: 'ws-dialog', 'aria-label': title, 'data-ws-owned': '' });
    const field = required ? input(`Type ${required}`) : null;
    const close = value => { dialog.close(); dialog.remove(); resolve(value); };
    dialog.append(el('h2', {}, title), el('p', {}, text), field && label('Confirmation', field), el('div', { class: 'ws-actions' }, button('Cancel', () => close(false)), button('Confirm change', () => {
      if (field && field.value !== required) { field.setCustomValidity(`Type exactly ${required}`); field.reportValidity(); return; } close(true);
    }, true)));
    dialog.addEventListener('close', () => { dialog.remove(); resolve(false); }, { once: true });
    dialog.addEventListener('cancel', event => { event.preventDefault(); close(false); });
    document.body.append(dialog); dialog.showModal(); (field || dialog.querySelector('button')).focus();
  });
}
async function ask(title, placeholder, defaultValue = '') {
  return new Promise(resolve => {
    const dialog = el('dialog', { class: 'ws-dialog', 'aria-label': title, 'data-ws-owned': '' }); const field = input(placeholder, defaultValue);
    const done = value => { dialog.close(); dialog.remove(); resolve(value); };
    dialog.append(el('h2', {}, title), label(title, field), el('div', { class: 'ws-actions' }, button('Cancel', () => done(null)), button('Continue', () => done(field.value), true)));
    dialog.addEventListener('close', () => { dialog.remove(); resolve(null); }, { once: true });
    dialog.addEventListener('cancel', event => { event.preventDefault(); done(null); }); document.body.append(dialog); dialog.showModal(); field.focus();
  });
}

export class Studio {
  constructor(host, ctx) {
    this.host = host; this.ctx = ctx; this.summaries = new Map(); this.controllers = new Set(); this.disposed = false; this.generation = 0;
    this.writing = 0; this.dirty = false; this.draft = null; this.detail = null; this.editor = null; this.socket = null; this.current = ''; this.tab = '';
    this.notice = el('div', { class: 'ws-notices', 'aria-live': 'polite' });
    this.content = el('div', { class: 'ws-content' }); host.replaceChildren(this.notice, this.content);
    this.beforeUnload = event => { if (this.dirty) { event.preventDefault(); event.returnValue = ''; } };
    window.addEventListener('beforeunload', this.beforeUnload);
    this.navigation = event => { const anchor = event.target.closest?.('a[href]'); if (anchor && anchor.origin === location.origin && anchor.pathname !== location.pathname && this.dirty) {
      event.preventDefault(); this.guard().then(ok => { if (ok && !this.disposed) { this.dirty = false; location.assign(anchor.href); } });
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
    this.disposed = true; this.generation++; this.controllers.forEach(c => c.abort()); this.controllers.clear();
    this.editor?.dispose(); this.editor = null; this.socket?.close(); this.socket = null;
    this.playController?.abort(); document.querySelectorAll('dialog[data-ws-owned]').forEach(dialog => dialog.close()); this.draft = null; this.detail = null; this.logs = [];
    window.removeEventListener('beforeunload', this.beforeUnload); document.removeEventListener('click', this.navigation, true); document.removeEventListener('change', this.accountGuard, true); document.removeEventListener('submit', this.logoutGuard, true);
    this.host.replaceChildren();
  }
  message(text, tone = '') { if (!this.disposed) this.notice.replaceChildren(note(text, tone)); }
  async api(action, input = {}, name = this.current) {
    if (this.disposed) throw new DOMException('Workspace closed', 'AbortError');
    const controller = new AbortController(); this.controllers.add(controller);
    const mutation = ['upload', 'promote', 'delete', 'endpoint', 'secret_put', 'secret_delete', 'cron', 'domain_add', 'domain_delete', 'route_add', 'route_delete', 'resource_create', 'schema_init', 'account_subdomain'].includes(action);
    if (mutation) this.writing++;
    try {
      const response = await fetch('/api/workers/studio', { method: 'POST', credentials: 'same-origin', cache: 'no-store', redirect: 'error', signal: controller.signal,
        headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ ctx: this.ctx, action, name, input }) });
      const result = await response.json();
      if (this.disposed) throw new DOMException('Workspace closed', 'AbortError');
      if (!response.ok || !result.ok) { const error = new Error(result.error?.error || `HTTP ${response.status}`); error.state = result.error?.state; error.status = response.status; throw error; }
      return result.data;
    } finally { this.controllers.delete(controller); if (mutation) this.writing--; }
  }
  async task(action, control) {
    if (control?.disabled) return;
    if (control) control.disabled = true;
    try { return await action(); } catch (error) {
      if (error.name !== 'AbortError') {
        this.message(error.message, 'bad');
        if (error.status >= 500) this.notice.append(button('Read operation journal', () => this.task(async () => { const data = await this.api('recover'); this.notice.append(note(data.note), pre(data.operations)); })));
        if (error.status === 401 || error.status === 403) this.notice.append(link('Grant permissions', '/auth/login?access=workers'));
      }
    } finally { if (control?.isConnected) control.disabled = false; }
  }
  async guard() { if (this.writing) { this.message('A Cloudflare change is in progress. Wait for the result before leaving this Worker.', 'warn'); return false; } return !this.dirty || await confirmed('Leave this draft?', 'Unsaved source and pending secret input exist only in this tab. Export the draft first if you need to keep it.'); }
  clearEditor() { this.editor?.dispose(); this.editor = null; this.editorGeneration = (this.editorGeneration || 0) + 1; }
  resetView() { this.clearEditor(); this.socket?.close(); this.socket = null; this.playController?.abort(); this.content.replaceChildren(); }
  async overview() {
    if (!await this.guard()) return;
    this.dirty = false; this.draft = null; this.detail = null; this.current = ''; this.generation++; const generation = this.generation;
    this.resetView(); this.content.append(note('Reading Workers from this account…'));
    await this.task(async () => {
      const data = await this.api('list'); if (generation !== this.generation) return;
      this.listData = data; this.content.replaceChildren();
      const search = input('Search Workers'); const filter = select([['all', 'All sources'], ['Direct', 'Direct'], ['Git', 'Git-managed'], ['Unknown', 'Unknown']], 'all');
      const stateFilter = select([['all', 'All deployment states'], ['active', 'Verified active'], ['none', 'Verified no deployment'], ['unknown', 'Not yet verified']], 'all');
      const results = el('div', { class: 'ws-worker-list' });
      const render = () => {
        const rows = data.workers.filter(w => w.name.includes(search.value.toLowerCase()) && (filter.value === 'all' || filter.value === w.source) && (stateFilter.value === 'all' || (this.summaries.get(w.name)?.state || 'unknown') === stateFilter.value));
        results.replaceChildren(...rows.map(w => {
          const open = button(w.name, () => this.open(w.name)); open.className = 'ws-worker-main';
          open.replaceChildren(el('span', { class: 'ws-worker-glyph', 'aria-hidden': 'true' }, '↗'), el('span', {}, el('strong', {}, w.name), el('small', {}, `${w.source}${w.source === 'Git' ? ' · Repository is source of truth' : ' · Open to verify deployment and endpoint'}`)), el('span', { class: 'ws-worker-date' }, w.modified_on ? new Date(w.modified_on).toLocaleString() : 'Time unavailable'));
          const summary = this.summaries.get(w.name);
          return el('article', { class: 'ws-worker-row' }, open, el('div', { class: 'ws-row-actions' }, el('small', {}, summary?.state === 'active' ? 'Verified active deployment' : summary?.state === 'none' ? 'Verified no deployment' : 'Deployment and URL not verified · open details'), summary?.url && button('Copy URL', () => this.copy(summary.url)), summary?.url && link('Open endpoint', summary.url), button('Delete Worker', () => this.task(async () => { if (!await confirmed('Delete Worker?', `Delete ${w.name}; endpoints/cron stop. D1/KV/R2 data remains. Git/service dependencies may exist. No force deletion.`, w.name)) return; await this.api('delete', { confirmation: w.name }, w.name); this.summaries.delete(w.name); this.message('Worker deletion confirmed.'); this.overview(); }))));
        }));
        if (!rows.length) results.append(el('section', { class: 'ws-empty' }, el('div', { class: 'ws-empty-mark', 'aria-hidden': 'true' }, '{ }'), el('h2', {}, search.value ? 'No matching Workers' : 'Your next endpoint starts here'), el('p', {}, search.value ? 'Try another name or source filter.' : 'Deploy JavaScript on your Cloudflare account. A custom domain is optional.'), button('Create Worker', () => this.create(), true)));
      };
      search.addEventListener('input', render); filter.addEventListener('change', render); stateFilter.addEventListener('change', render);
      this.content.append(el('div', { class: 'ws-overview-top' }, el('div', {}, el('span', { class: 'ws-eyebrow' }, 'Cloudflare Workers'), el('h2', {}, 'From an idea to an endpoint.'), el('p', {}, `${data.workers.length} Workers in this account. Code runs on Cloudflare, independently of FlareArc.`)), button('Create Worker', () => this.create(), true)), el('div', { class: 'ws-toolbar' }, search, filter, stateFilter, button('Refresh Workers', () => this.overview()), button('Recover recent operations', () => this.task(async () => { const data = await this.api('recover'); this.notice.replaceChildren(note(data.note), pre(data.operations)); data.operations.filter(o => o.worker).forEach(o => this.notice.append(button(`Open ${o.worker}`, () => this.open(o.worker)))); }))), results);
      if (data.subdomain.state !== 'available' || !data.subdomain.data?.subdomain) this.content.append(note('Set up your account workers.dev subdomain once to publish endpoints.'), button('Set up workers.dev', () => this.setupSubdomain()));
      render();
    });
  }
  async setupSubdomain() {
    const value = await ask('Set up account subdomain', 'your-account'); if (value == null) return;
    if (!await confirmed('Create workers.dev subdomain?', `${value}.workers.dev becomes the public account subdomain used by Workers. An existing subdomain will never be renamed here.`)) return;
    await this.task(async () => { await this.api('account_subdomain', { subdomain: value, confirmed: true }); this.message('Account subdomain saved. Refresh endpoint settings.'); this.listData = null; });
  }
  async create() {
    if (!await this.guard()) return;
    this.sourceBlocker = null; this.dirty = false; this.current = ''; this.detail = null; this.generation++; this.resetView();
    const suggested = `worker-${crypto.randomUUID().slice(0, 8)}`;
    const workerName = input('Worker name', suggested); workerName.maxLength = 63;
    const endpoint = el('small', { class: 'ws-endpoint' });
    const updateEndpoint = () => { endpoint.textContent = `Proposed: https://${workerName.value}.${this.listData?.subdomain?.data?.subdomain || '<account-subdomain>'}.workers.dev — not live`; if (this.draft) this.draft.name = workerName.value; };
    workerName.addEventListener('input', () => { updateEndpoint(); this.dirty = true; }); workerName.addEventListener('blur', () => { workerName.value = workerName.value.trim().toLowerCase().replace(/[^a-z0-9-]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 63); updateEndpoint(); }); updateEndpoint();
    const cards = el('div', { class: 'ws-templates' }); const configure = el('div', { class: 'ws-configure' });
    this.content.append(el('div', { class: 'ws-toolbar' }, button('Back to Workers', () => this.overview()), link('Import GitHub project', '/pages')), el('h2', {}, 'Create a Worker'), label('Worker name', workerName), endpoint, cards, configure);
    let selectionRevision = 0;
    const choose = template => {
      selectionRevision++; this.template = template; this.dirty = true;
      this.draft = { name: workerName.value, entrypoint: 'index.js', compatibility_date: this.listData?.compatibility_date || new Date().toISOString().slice(0, 10), compatibility_flags: [], files: [{ path: 'index.js', content_type: 'application/javascript+module', text: template.code }], bindings: [], secrets: [], public: template.public, template: template.id, cron: template.cron || null, base: null };
      cards.querySelectorAll('button').forEach(card => card.setAttribute('aria-pressed', String(card.dataset.template === template.id)));
      this.configureNew(configure, template);
    };
    templates.forEach(template => {
      const card = el('button', { class: 'ws-template', type: 'button', 'data-template': template.id, 'aria-pressed': 'false', onclick: async () => { if (await this.guard()) choose(template); } }, el('span', { class: 'ws-template__kind' }, template.resource ? `${template.resource.toUpperCase()} binding` : 'JavaScript module'), el('h3', {}, template.title), el('p', {}, template.description), el('small', {}, `${template.secrets?.length ? 'Secret required' : 'No secret required'} · ${template.public ? 'Public endpoint after review' : 'No public endpoint'} · Provider plan limits apply`)); cards.append(card);
    });
    const importInput = el('input', { type: 'file', multiple: '', accept: '.js,.mjs,.wasm,.txt,.json,.jsonc,.toml,.css,.html,.bin,.zip', 'aria-label': 'Import runtime-ready modules or ZIP' });
    const onImport = files => this.task(async () => {
      if (!files.length || !await this.guard()) return; const revision = selectionRevision;
      const result = await this.importFiles(files); if (this.disposed || revision !== selectionRevision) return;
      choose(templates.find(t => t.id === 'blank'));
      this.draft.files = result.files; this.draft.entrypoint = result.entrypoint; this.draft.template = '';
      this.applyConfig(result.config || {}); workerName.value = this.draft.name; updateEndpoint(); this.configureNew(configure, { ...templates.find(t => t.id === 'blank'), id: '', title: 'Imported source' });
      this.message(`Runtime-ready source imported. Configuration was mapped; resource ownership is revalidated before upload.${result.ignored?.length ? ' Skipped non-runtime documentation/example files: ' + result.ignored.join(', ') : ''}`);
    });
    importInput.addEventListener('change', () => onImport([...importInput.files]));
    const folderInput = el('input', { type: 'file', multiple: '', webkitdirectory: '', 'aria-label': 'Import runtime module folder' }); folderInput.addEventListener('change', () => onImport([...folderInput.files]));
    this.content.insertBefore(el('details', {}, el('summary', {}, 'Import source or a bundled artifact'), el('p', {}, 'JavaScript ES modules, local imports, optional text/WASM modules or bounded ZIP. Framework/npm projects belong in Git Deploy.'), importInput, label('Or choose a runtime-ready folder', folderInput)), cards);
    choose(templates[0]); this.dirty = false;
  }
  configureNew(host, template) {
    host.replaceChildren(el('h3', {}, `Configure ${template.title}`));
    if (template.resource) host.append(this.resourcePicker(template.resource, template.binding));
    (template.secrets || []).forEach(name => host.append(this.secretInput(name)));
    if (template.id === 'email') {
      const from = input('verified-sender@your-domain'); const to = input('verified-destination');
      from.addEventListener('input', () => this.upsertBinding({ type: 'plain_text', name: 'EMAIL_FROM', text: from.value }));
      to.addEventListener('input', () => this.upsertBinding({ type: 'plain_text', name: 'EMAIL_TO', text: to.value }));
      host.append(label('Verified sender', from), label('Verified recipient', to), link('Open Mail onboarding', '/mail'));
    }
    if (template.id === 'd1') {
      const init = button('Initialize example schema', () => this.task(async () => {
        const binding = this.draft.bindings.find(b => b.name === 'DB' && b.op === 'upsert')?.binding;
        if (!binding) throw new Error('Choose or create a database first.');
        if (!await confirmed('Initialize D1 example table?', schema + ' This only creates the named example table if missing. It does not alter existing tables.')) return;
        await this.api('schema_init', { database_id: binding.id, confirmed: true }); this.draft.schema_ready = true; ready.checked = true; this.message('Example schema initialization confirmed by D1.');
      }, init));
      host.append(note('The D1 template requires this schema. Initialize it explicitly, or confirm that your selected database already has the table.'), pre(schema), init);
      const ready = el('input', { type: 'checkbox', checked: this.draft.schema_ready === true }); ready.addEventListener('change', () => { this.draft.schema_ready = ready.checked; }); host.append(label('The example table exists in my selected database', ready));
    }
    if (template.cron) {
      const cron = input('Five-field expression in UTC', this.draft.cron); cron.addEventListener('input', () => { this.draft.cron = cron.value; this.dirty = true; }); host.append(label('Cron schedule (UTC)', cron, 'Runs on Cloudflare even while FlareArc is offline.'));
    }
    if (!this.current) host.append(button('Set up workers.dev', () => this.setupSubdomain()));
    const publicToggle = el('input', { type: 'checkbox', checked: this.draft.public }); publicToggle.addEventListener('change', () => { this.draft.public = publicToggle.checked; this.dirty = true; });
    host.append(label('Enable public workers.dev endpoint after upload', publicToggle, 'Preview URLs will be disabled. OAuth login to FlareArc does not authenticate requests to this Worker.'));
    host.append(this.extraDraftConfiguration(), this.advanced());
    const deploy = button(template.resource || template.secrets?.length ? 'Configure & deploy' : 'Deploy', () => this.deployNew(deploy), true);
    host.append(el('div', { class: 'ws-actions' }, deploy, button('Edit code', () => this.newCode()), button('Export draft', () => this.exportDraft())));
  }
  secretInput(name) {
    const field = input('Write-only secret value', this.draft.secrets.find(s => s.name === name)?.value || '', 'password'); field.autocomplete = 'new-password';
    const update = () => { this.draft.secrets = this.draft.secrets.filter(s => s.name !== name); if (field.value) this.draft.secrets.push({ name, value: field.value }); this.dirty = true; };
    field.addEventListener('input', update);
    const generate = button('Generate secret', () => { const data = crypto.getRandomValues(new Uint8Array(32)); field.value = [...data].map(x => x.toString(16).padStart(2, '0')).join(''); update(); });
    const reveal = button('Reveal new value', () => { field.type = field.type === 'password' ? 'text' : 'password'; reveal.textContent = field.type === 'password' ? 'Reveal new value' : 'Hide value'; });
    return el('div', { class: 'ws-secret-field' }, label(name, field, 'Never exported or persisted. Copy a generated value now if your client needs it.'), el('div', { class: 'ws-actions' }, generate, reveal));
  }
  upsertBinding(binding) {
    this.draft.bindings = this.draft.bindings.filter(b => b.name !== binding.name);
    this.draft.bindings.push({ op: 'upsert', name: binding.name, binding }); this.dirty = true;
  }
  resourcePicker(kind, suggested) {
    const container = el('section', { class: 'ws-picker' }); const bindingName = input('Binding variable', suggested);
    const picker = select([['', 'Loading resources…']], ''); const search = input('Filter resources'); let resources = [];
    const key = row => kind === 'd1' ? row.uuid : kind === 'r2' ? row.name : kind === 'email' ? row.email : row.id;
    const render = () => { const old = picker.value; picker.replaceChildren(el('option', { value: '' }, `Choose existing ${kind}`), ...resources.filter(r => (r.name || r.title || r.email || r.id || '').toLowerCase().includes(search.value.toLowerCase())).map(r => el('option', { value: key(r) }, r.name || r.title || r.email || r.id))); picker.value = old; };
    const changed = () => {
      if (!picker.value) return;
      const binding = { name: bindingName.value, type: ({ d1: 'd1', kv: 'kv_namespace', r2: 'r2_bucket', service: 'service', email: 'send_email' })[kind], [({ d1: 'id', kv: 'namespace_id', r2: 'bucket_name', service: 'service', email: 'destination_address' })[kind]]: picker.value };
      if (kind === 'r2') { const resource = resources.find(row => key(row) === picker.value); if (resource?.jurisdiction && resource.jurisdiction !== 'default') binding.jurisdiction = resource.jurisdiction; }
      this.upsertBinding(binding); if (kind === 'd1') this.draft.schema_ready = false;
    };
    picker.addEventListener('change', changed); bindingName.addEventListener('change', changed); search.addEventListener('input', render);
    const refresh = async () => { resources = list(await this.api('resources', { kind })); render(); if (!resources.length) status.replaceChildren(note(`No ${kind} resources found. Create one explicitly or open the resource module.`)); else status.replaceChildren(); };
    const status = el('div', { 'aria-live': 'polite' });
    container.append(el('h3', {}, `${suggested} · ${kind.toUpperCase()}`), label('Binding name', bindingName, `Your code accesses this resource as env.${suggested}.`), search, label('Account resource', picker), status, button('Refresh resources', () => this.task(refresh)));
    if (['d1', 'kv', 'r2'].includes(kind)) container.append(button('Create new resource', () => this.task(async () => {
      const name = await ask(`Create ${kind.toUpperCase()} resource`, 'resource-name'); if (name == null) return;
      if (!await confirmed('Create resource on Cloudflare?', `Create ${kind} “${name}” in this account. Provider plan and costs apply. It will remain if a later Worker upload fails.`)) return;
      const created = await this.api('resource_create', { kind, name, confirmed: true });
      this.message(`Resource created: ${created.uuid || created.id || created.name || name}. It is retained independently of the Worker.`); await refresh(); picker.value = key(created); changed();
    })));
    container.append(link('Open resource module', ({ d1: '/databases', r2: '/drive', kv: `https://dash.cloudflare.com/${this.ctx.account}/workers/kv/namespaces`, email: '/mail', service: '/workers' })[kind]));
    this.task(refresh).catch(() => {}); return container;
  }
  extraDraftConfiguration() {
    const section = el('details', {}, el('summary', {}, 'Additional bindings, variables & secrets'));
    const changes = el('div'); const render = () => changes.replaceChildren(...this.draft.bindings.map(change => el('div', { class: 'ws-binding-row' }, el('code', {}, change.name), el('span', {}, `${change.op} · ${change.binding?.type || 'binding'}`), button('Remove draft change', () => { this.draft.bindings = this.draft.bindings.filter(b => b !== change); this.dirty = true; render(); }))));
    render();
    const kind = select([['d1', 'D1'], ['kv', 'KV'], ['r2', 'R2'], ['service', 'Service'], ['email', 'Email']], 'd1'); const picker = el('div');
    const variableName = input('VARIABLE_NAME'); const variableValue = input('Plain text value'); const secretName = input('SECRET_NAME'); const secretFields = el('div');
    section.append(changes, el('div', { class: 'ws-actions' }, kind, button('Choose binding', () => picker.replaceChildren(this.resourcePicker(kind.value, ({ d1: 'DB', kv: 'CACHE', r2: 'BUCKET', service: 'SERVICE', email: 'EMAIL' })[kind.value])))), picker, label('Variable name', variableName), label('Plain text value', variableValue), button('Stage variable', () => { this.upsertBinding({ type: 'plain_text', name: variableName.value, text: variableValue.value }); render(); }), label('Secret name', secretName), button('Add write-only secret', () => { if (!/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(secretName.value)) return this.message('Use a JavaScript identifier for the secret name.', 'bad'); secretFields.append(this.secretInput(secretName.value)); }), secretFields);
    if (this.draft.crons?.length) { const crons = el('textarea', { class: 'input', rows: '3', 'aria-label': 'Imported cron schedules in UTC' }, this.draft.crons.join('\n')); crons.addEventListener('input', () => { this.draft.crons = crons.value.split('\n').map(v => v.trim()).filter(Boolean); this.dirty = true; }); section.append(label('Imported cron schedules (one per line, UTC)', crons)); }
    return section;
  }
  advanced() {
    const date = input('YYYY-MM-DD', this.draft.compatibility_date, 'date'); const flags = input('comma-separated flags', this.draft.compatibility_flags.join(', '));
    const entry = select(this.draft.files.filter(f => /\.m?js$/.test(f.path)).map(f => [f.path, f.path]), this.draft.entrypoint);
    date.disabled = flags.disabled = Boolean(this.draft.base);
    date.addEventListener('change', () => { this.draft.compatibility_date = date.value; this.dirty = true; });
    flags.addEventListener('change', () => { this.draft.compatibility_flags = flags.value.split(',').map(f => f.trim()).filter(Boolean); this.dirty = true; });
    entry.addEventListener('change', () => { this.draft.entrypoint = entry.value; this.dirty = true; });
    return el('details', {}, el('summary', {}, 'Advanced settings'), label('Entrypoint', entry), label('Compatibility date (UTC)', date), label('Compatibility flags', flags, 'nodejs_compat permits supported Node built-ins; it does not bundle npm packages. Existing date and flags are preserved.'));
  }
  async deployNew(control) {
    await this.task(async () => {
      checkSyntax(this.draft.files); this.message('Checking source, resources and deployment effects…');
      if (this.draft.template === 'd1' && !this.draft.schema_ready) throw new Error('Initialize the example schema or confirm that the selected database has the displayed table.');
      const plan = await this.api('validate', this.draft);
      if (!await confirmed('Deploy Worker?', `${plan.effects} ${this.draft.public ? 'This publishes a public HTTPS endpoint; review template authentication.' : 'workers.dev and preview URLs will be disabled after upload; provider defaults can briefly apply.'} ${this.draft.bindings.filter(b => b.op === 'upsert').length} bindings configured. Secrets are sent write-only. Provider plan limits apply.`)) return;
      this.message('Submitting Worker upload to Cloudflare. Endpoint and trigger setup is verified afterward…');
      const result = await this.api('upload', { ...this.draft, confirmed: true });
      this.draft.secrets = []; this.content.querySelectorAll('.ws-secret-field input').forEach(field => { field.value = ''; });
      this.dirty = false; this.message(`${result.message} ${result.steps?.filter(s => s.state === 'failed').map(s => `${s.step}: ${s.error}`).join(' ') || ''}`, result.steps?.some(s => s.state === 'failed') ? 'warn' : '');
      await this.open(this.draft.name);
    }, control);
  }
  async newCode() {
    this.resetView(); this.content.append(el('div', { class: 'ws-toolbar' }, button('Back to configuration', () => this.createFromDraft()), button('Deploy Worker', () => this.deployNew(), true), button('Export draft', () => this.exportDraft())));
    this.codePanel(this.content, false);
  }
  createFromDraft() {
    this.resetView(); const config = el('div', { class: 'ws-configure' }); this.content.append(el('h2', {}, this.draft.name), config);
    // Preserve selected bindings, source and pending input; do not recreate a template draft.
    this.configureNew(config, this.template || { id: '', title: 'Worker' });
  }
  async importFiles(files) {
    if (files.length > 256 || files.reduce((n, f) => n + f.size, 0) > 16 * 1024 * 1024) throw new Error('Import is limited to 256 files and 16 MiB compressed/input bytes.');
    if (files.filter(f => ['wrangler.json', 'wrangler.jsonc', 'wrangler.toml'].includes(f.name)).length > 1) throw new Error('Choose one Wrangler configuration file; multiple configurations are ambiguous.');
    const firstRoot = files[0]?.webkitRelativePath?.split('/')[0]; const root = firstRoot && files.every(f => f.webkitRelativePath?.startsWith(firstRoot + '/')) ? firstRoot + '/' : '';
    const zip = files.find(f => f.name.endsWith('.zip'));
    if (zip) { if (files.length !== 1) throw new Error('Import one ZIP at a time.'); return this.api('import', { zip: base64(await zip.arrayBuffer()) }); }
    const modules = []; let config = null;
    for (const file of files) {
      if (file.size > 8 * 1024 * 1024) throw new Error('Individual files cannot exceed 8 MiB.');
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
    this.resetView(); this.content.append(note(`Reading ${name}…`));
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
    const status = endpoint ? 'Active deployment · workers.dev enabled' : list(this.detail.snapshot.deployments).length ? 'Deployment exists · endpoint unavailable or disabled' : 'No verified deployment';
    const header = el('div', { class: 'ws-workspace-head' }, el('div', {}, button('All Workers', () => this.overview()), el('h2', {}, this.current), el('div', { class: 'ws-actions' }, el('span', { class: 'ws-badge' }, this.detail.source), el('span', {}, status))));
    if (endpoint) header.append(el('div', { class: 'ws-actions' }, el('code', {}, endpoint), button('Copy URL', () => this.copy(endpoint)), link('Open endpoint', endpoint)));
    else header.append(note('An endpoint becomes live here only after active deployment and enabled routing are read from Cloudflare.'));
    header.append(link('Open Cloudflare', this.detail.dashboard), this.detail.source === 'Git' && link('Open Deploy', '/pages'));
    const tabs = ['Overview', 'Code', 'Bindings', 'Variables & Secrets', 'Deployments', 'Logs', 'Triggers & Domains', 'Settings'];
    this.panel = el('section', { class: 'ws-panel', role: 'tabpanel', tabindex: '-1' });
    const nav = el('div', { class: 'ws-tabs', role: 'tablist', 'aria-label': 'Worker sections' });
    tabs.forEach((tab, index) => {
      const control = el('button', { class: 'ws-tab', type: 'button', role: 'tab', id: `ws-tab-${index}`, 'aria-selected': 'false', tabindex: '-1', onclick: () => this.showTab(tab) }, tab);
      control.addEventListener('keydown', event => {
        if (['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) { event.preventDefault(); const next = event.key === 'Home' ? 0 : event.key === 'End' ? tabs.length - 1 : (index + (event.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length; nav.children[next].focus(); this.showTab(tabs[next]); }
      }); nav.append(control);
    });
    this.content.append(header, nav, this.panel); this.nav = nav; this.showTab('Overview');
  }
  async showTab(tab) {
    this.tab = tab; this.clearEditor(); this.socket?.close(); this.socket = null; this.playController?.abort();
    [...this.nav.children].forEach(node => { const selected = node.textContent === tab; node.setAttribute('aria-selected', String(selected)); node.tabIndex = selected ? 0 : -1; if (selected) this.panel.setAttribute('aria-labelledby', node.id); });
    const panel = this.panel; panel.replaceChildren(); const current = this.current; const generation = this.generation;
    const valid = () => !this.disposed && this.current === current && this.tab === tab && this.generation === generation;
    await this.task(async () => {
      if (tab === 'Overview') {
        const snap = this.detail.snapshot; const active = list(snap.deployments)[0]; const latest = list(snap.versions)[0];
        panel.append(el('div', { class: 'ws-status-grid' }, this.stat('Production versions', list(active?.versions).map(v => `${v.version_id} · ${v.percentage}%`).join('\n') || 'Unavailable'), this.stat('Latest uploaded version', latest?.id || 'Unavailable'), this.stat('Local draft', this.dirty ? 'Unsaved changes' : 'No unsaved changes')));
        if (this.detail.source === 'Unknown') panel.append(note('Management source is unknown. Git or Dashboard changes may overwrite direct edits; review the repository association before saving.', 'warn'));
        if (this.detail.edit_blocker) panel.append(note(this.detail.edit_blocker, 'warn'));
        panel.append(el('h3', {}, 'HTTP Playground'), this.playground(), el('h3', {}, 'Analytics'));
        const windowSelect = select([['1h', 'Last hour'], ['24h', 'Last 24 hours'], ['7d', 'Last 7 days']], '24h'); const metrics = el('div');
        const load = button('Load metrics', () => this.task(async () => { const data = await this.api('analytics', { window: windowSelect.value }); if (!valid()) return; metrics.replaceChildren(note(data.note)); if (data.errors?.length) metrics.append(note(JSON.stringify(data.errors), 'warn')); const rows = data.data?.viewer?.accounts?.[0]?.workersInvocationsAdaptive || []; if (!rows.length) metrics.append(note('No metric rows available for this time window. This is not proof of health.')); else metrics.append(this.metricsTable(rows)); }, load));
        panel.append(el('div', { class: 'ws-actions' }, windowSelect, load), metrics);
      } else if (tab === 'Code') {
        if (!this.draft) { panel.append(note('Downloading deployed modules…')); const source = await this.api('source'); if (!valid()) return; const settings = source.settings || this.detail.snapshot.settings;
          this.draft = { name: current, files: source.files, entrypoint: source.entrypoint || source.files[0]?.path, base: source.base, compatibility_date: settings.compatibility_date || '', compatibility_flags: settings.compatibility_flags || [], bindings: [], secrets: [], public: false, template: '' }; this.sourceBlocker = source.read_only; }
        panel.replaceChildren(note('Deployed modules/bundle; this is not the original Git/TypeScript project. Drafts live only in this tab.'));
        if (this.sourceBlocker) panel.append(note(this.sourceBlocker, 'warn'));
        const save = button('Save version', () => this.saveVersion(save), true); save.disabled = Boolean(this.sourceBlocker || this.detail.edit_blocker);
        const deploy = button('Deploy draft', () => this.saveVersion(deploy, true)); deploy.disabled = save.disabled;
        panel.append(el('div', { class: 'ws-actions' }, save, deploy, button('Export source', () => this.exportCurrent()), button('Reload from Cloudflare', async () => { if (await this.guard()) { this.dirty = false; this.draft = null; this.showTab('Code'); } })));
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
    return el('div', { class: 'ws-table-wrap' }, el('table', { class: 'ws-table' }, el('thead', {}, el('tr', {}, ['Time', 'Outcome', 'Requests', 'Errors', 'CPU P50 (µs)', 'CPU P99 (µs)'].map(t => el('th', {}, t)))), el('tbody', {}, rows.map(r => el('tr', {}, [r.dimensions?.datetime, r.dimensions?.status, r.sum?.requests, r.sum?.errors, r.quantiles?.cpuTimeP50, r.quantiles?.cpuTimeP99].map(v => el('td', {}, v ?? 'Unavailable')))))));
  }
  codePanel(panel, readOnly) {
    const workspace = el('div', { class: 'ws-code-layout' }); const tree = el('div', { class: 'ws-file-tree', 'aria-label': 'Module files' }); const host = el('div', { class: 'ws-editor', 'aria-label': 'JavaScript editor' }); const fileLabel = el('span', { class: 'ws-current-file' }, this.draft.entrypoint);
    const selected = this.draft.files.find(f => f.path === this.draft.entrypoint && f.text != null)?.path || this.draft.files.find(f => f.text != null)?.path;
    const toolbar = el('div', { class: 'ws-toolbar' }, fileLabel, button('Toggle file tree', () => workspace.classList.toggle('ws-tree-hidden')));
    const rebuild = () => { this.clearEditor(); workspace.closest('.ws-dev-split')?.remove(); workspace.remove(); toolbar.remove(); this.codePanel(panel, readOnly); };
    for (const file of this.draft.files) tree.append(el('div', { class: 'ws-file-row' }, button(file.path, () => { if (file.text == null) { this.message('Binary runtime module; export to download it.'); return; } this.editor?.select(file.path); fileLabel.textContent = file.path; }), !readOnly && button('Rename', async () => {
      const path = await ask('Rename module', 'relative/path.js', file.path); if (!path || path === file.path) return;
      if (this.draft.files.some(f => f.path === path)) { this.message('Duplicate file path.', 'bad'); return; }
      if (!await confirmed('Rename module?', 'Imports are not automatically refactored. Update any references before saving.')) return;
      if (this.draft.entrypoint === file.path) this.draft.entrypoint = path; file.path = path; file.content_type = mime(path); this.dirty = true; rebuild();
    }), !readOnly && button('Delete', async () => { if (await confirmed('Delete module?', `${file.path} will be removed from this draft only. Update imports and entrypoint before upload.`)) { this.draft.files = this.draft.files.filter(f => f !== file); this.dirty = true; rebuild(); } })));
    if (!readOnly) tree.append(button('Add file', async () => { const path = await ask('Add module', 'module.js'); if (!path) return; if (this.draft.files.some(f => f.path === path)) return this.message('Duplicate file path.', 'bad'); this.draft.files.push({ path, content_type: mime(path), text: '' }); this.dirty = true; rebuild(); }));
    toolbar.append(button('Search', () => this.editor?.action('actions.find')), button('Format document', () => this.editor?.action('editor.action.formatDocument')), button('Format selection', () => this.editor?.action('editor.action.formatSelection')), button('Fullscreen', () => { workspace.classList.toggle('ws-fullscreen'); }));
    workspace.append(tree, host, el('button', { class: 'btn btn--secondary ws-exit-fullscreen', type: 'button', onclick: () => workspace.classList.remove('ws-fullscreen') }, 'Exit fullscreen'));
    if (this.current) {
      const left = el('div', { class: 'ws-editor-pane' }, toolbar, workspace);
      const right = el('aside', { class: 'ws-play-pane' }, el('h3', {}, 'HTTP Playground'), this.playground());
      const split = el('div', { class: 'ws-dev-split' }, left, right); panel.append(split);
    } else panel.append(toolbar, workspace);
    const escape = event => { if (event.key === 'Escape') workspace.classList.remove('ws-fullscreen'); }; workspace.addEventListener('keydown', escape);
    const generation = this.editorGeneration;
    const version = document.querySelector('meta[name="asset-ver"]')?.content || '';
    let stylesheet = document.querySelector('link[data-workers-editor]'); if (!stylesheet) { stylesheet = el('link', { rel: 'stylesheet', href: `/js/workers-editor.css?v=${encodeURIComponent(version)}`, 'data-workers-editor': '' }); document.head.append(stylesheet); }
    import(`/js/workers-editor.js?v=${encodeURIComponent(version)}`).then(({ openEditor }) => {
      if (this.disposed || !host.isConnected || generation !== this.editorGeneration) return;
      this.editor = openEditor(host, this.draft.files, selected, readOnly, (path, text) => { const file = this.draft.files.find(f => f.path === path); if (file) { file.text = text; this.dirty = true; fileLabel.dataset.dirty = 'true'; } }, () => this.current ? this.saveVersion() : this.deployNew());
    }).catch(error => { if (host.isConnected) host.replaceChildren(note(`Monaco could not load: ${error.message}`, 'bad')); });
  }
  async saveVersion(control, deploy = false) {
    if (this.saving) return;
    this.saving = true;
    await this.task(async () => {
      if (this.sourceBlocker || this.detail.edit_blocker) throw new Error(this.sourceBlocker || this.detail.edit_blocker);
      checkSyntax(this.draft.files); const plan = await this.api('validate', this.draft);
      if (!await confirmed(deploy ? 'Upload and deploy draft?' : 'Save inactive version?', deploy ? 'Upload this draft, then promote the returned version to 100% production traffic. If promotion fails, the saved version remains available for retry; code rollback does not restore data.' : `${plan.effects} Bindings will be inherited strictly from the verified latest version. This does not route production traffic to the new version.`)) return;
      const result = await this.api('upload', { ...this.draft, confirmed: true });
      this.dirty = false; this.message(`Version saved: ${result.version_id || 'ID unavailable; refresh history'}. Open Deployments to promote. Production was not changed.`);
      this.draft.secrets = []; this.draft = null; this.detail = await this.api('detail');
      if (deploy && result.version_id) { try { await this.api('promote', { versions: [{ version_id: result.version_id, percentage: 100 }], base: this.detail.base, confirmed: true }); this.detail = await this.api('detail'); this.message(`Version ${result.version_id} promoted; active state was refreshed.`); } catch (error) { this.message(`Version ${result.version_id} saved, but promotion failed: ${error.message}. Retry that version from Deployments without uploading again.`, 'warn'); } }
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
    panel.append(note('Bindings connect this Worker to account resources. Changes are staged into an inactive version. Removing a binding never deletes the resource.'));
    const bindings = this.detail.snapshot.settings.bindings || [];
    const table = el('div', { class: 'ws-binding-list' });
    for (const binding of bindings) {
      const remove = button('Detach in draft', () => this.task(async () => {
        await this.ensureDraft(); if (!await confirmed('Detach binding?', `${binding.name} will be removed from the next version. Its resource/data will remain.`)) return;
        this.draft.bindings = this.draft.bindings.filter(b => b.name !== binding.name); this.draft.bindings.push({ op: 'remove', name: binding.name }); this.dirty = true; this.message(`${binding.name} staged for removal. Save version, then promote to apply.`);
      })); remove.disabled = Boolean(this.detail.edit_blocker);
      table.append(el('article', { class: 'ws-binding-row' }, el('code', {}, binding.name), el('span', {}, binding.type), el('small', {}, binding.id || binding.namespace_id || binding.bucket_name || binding.service || (binding.type === 'secret_text' ? 'Write-only value' : 'Preserved by strict inheritance')), remove));
    }
    if (!bindings.length) table.append(note('No bindings returned.'));
    panel.append(table);
    const kind = select([['d1', 'D1 database'], ['kv', 'KV namespace'], ['r2', 'R2 bucket'], ['service', 'Worker service'], ['email', 'Email destination']], 'd1'); const picker = el('div');
    const add = button('Add binding', () => this.task(async () => { await this.ensureDraft(); picker.replaceChildren(this.resourcePicker(kind.value, ({ d1: 'DB', kv: 'CACHE', r2: 'BUCKET', service: 'SERVICE', email: 'EMAIL' })[kind.value])); })); add.disabled = Boolean(this.detail.edit_blocker);
    panel.append(el('div', { class: 'ws-actions' }, kind, add, button('Save binding version', () => this.saveVersion())), picker);
  }
  async variablesPanel(panel, valid) {
    const names = await this.api('secrets'); if (!valid()) return;
    panel.append(note('Secret values cannot be read. Secret writes/deletes can deploy immediately; variable changes are staged as a version.'));
    const bindings = this.detail.snapshot.settings.bindings || [];
    for (const variable of bindings.filter(b => b.type === 'plain_text')) panel.append(el('div', { class: 'ws-binding-row' }, el('code', {}, variable.name), el('span', {}, variable.text), button('Edit variable', () => this.task(async () => { await this.ensureDraft(); const value = await ask(`Set ${variable.name}`, 'Value', variable.text); if (value !== null) { this.upsertBinding({ type: 'plain_text', name: variable.name, text: value }); this.message('Variable staged. Save version and promote to apply.'); } }))));
    const variableName = input('APP_NAME'); const variableValue = input('Value');
    panel.append(label('Variable name', variableName), label('Variable value', variableValue), button('Stage variable', () => this.task(async () => { await this.ensureDraft(); this.upsertBinding({ type: 'plain_text', name: variableName.value, text: variableValue.value }); this.message('Variable staged into the current draft.'); })), button('Save variable version', () => this.saveVersion()));
    panel.append(el('h3', {}, 'Write-only secrets'));
    list(names).forEach(secret => panel.append(el('div', { class: 'ws-binding-row' }, el('code', {}, secret.name), el('span', {}, '••••••••'), button('Delete secret', () => this.secretMutation('secret_delete', { name: secret.name })))));
    const name = input('API_KEY'); const value = input('New value', '', 'password'); value.autocomplete = 'new-password';
    const save = button('Save and deploy secret', async () => { const pending = value.value; value.value = ''; await this.secretMutation('secret_put', { name: name.value, value: pending }); }); save.disabled = Boolean(this.detail.edit_blocker);
    panel.append(label('Secret name', name), label('New secret value', value), save);
  }
  async secretMutation(action, input) {
    if (this.dirty) return this.message('Save or discard the current draft before changing production secrets.', 'warn');
    if (!await confirmed('Change production secret?', 'This action can create an immediate production deployment. The old value cannot be read or restored by FlareArc.')) return;
    await this.task(async () => { await this.api(action, { ...input, base: this.detail.base, confirmed: true }); this.message('Secret mutation confirmed by Cloudflare.'); this.detail = await this.api('detail'); this.draft = null; await this.showTab('Variables & Secrets'); });
  }
  async deploymentsPanel(panel, valid) {
    const data = await this.api('versions'); if (!valid()) return;
    const active = list(data.deployments)[0]; const versions = list(data.versions);
    panel.append(note('Saving a version does not deploy it. Promote or rollback changes production traffic. Database/storage contents, cron and domains are not restored by a rollback.'), el('h3', {}, 'Active deployment'), pre(active || 'No verified deployment'));
    for (const version of versions) {
      panel.append(el('article', { class: 'ws-version' }, el('div', {}, el('code', {}, version.id), el('p', {}, version.metadata?.created_on || version.created_on || 'Time unavailable'), el('small', {}, version.annotations?.['workers/message'] || 'No version message')), button('Deploy 100% / rollback', () => this.promote([{ version_id: version.id, percentage: 100 }]))));
    }
    if (!versions.length) panel.append(note('No versions returned; check permissions and eligibility in Dashboard.'));
    if (versions.length >= 2) {
      const options = versions.map(v => [v.id, v.id]); const a = select(options, versions[0].id); const b = select(options, versions[1].id); const percentage = input('Traffic % to first version', '10', 'number'); percentage.min = '0.001'; percentage.max = '99.999'; percentage.step = '0.001';
      panel.append(el('h3', {}, 'Gradual deployment'), label('First version', a), label('Second version', b), label('First version traffic (%)', percentage), button('Review traffic split', () => this.promote([{ version_id: a.value, percentage: Number(percentage.value) }, { version_id: b.value, percentage: 100 - Number(percentage.value) }])));
    }
    panel.append(el('details', {}, el('summary', {}, 'Deployment history'), pre(data.deployments)));
  }
  async promote(versions) {
    if (this.dirty) return this.message('Save or discard your draft before changing production traffic.', 'warn');
    if (!await confirmed('Change production traffic?', `Current: ${JSON.stringify(list(this.detail.snapshot.deployments)[0]?.versions || [])}. Target: ${JSON.stringify(versions)}. Rollback restores code versions, not data or external configuration.`)) return;
    await this.task(async () => { const result = await this.api('promote', { versions, base: this.detail.base, confirmed: true }); this.message(`Deployment accepted: ${result.deployment.id || 'refresh for ID'}. Active traffic is read back from Cloudflare.`); this.detail = await this.api('detail'); this.draft = null; this.renderWorkspace(); await this.showTab('Deployments'); });
  }
  logsPanel(panel) {
    const output = el('div', { class: 'ws-log-events', tabindex: '0', 'aria-label': 'Sanitized live log events' });
    const search = input('Search sanitized logs'); const outcome = select([['all', 'All outcomes'], ['ok', 'OK'], ['exception', 'Exception'], ['error', 'Errors']], 'all');
    let paused = false; this.logs = []; let dropped = 0; let bytes = 0;
    const status = note('Tail stopped. No historical logs are stored by FlareArc.');
    const render = () => {
      if (paused) return; const atEnd = output.scrollTop + output.clientHeight >= output.scrollHeight - 32;
      output.replaceChildren(...this.logs.filter(item => (!search.value || item.text.toLowerCase().includes(search.value.toLowerCase())) && (outcome.value === 'all' || item.event.outcome === outcome.value || outcome.value === 'error' && item.event.exceptions?.length)).map(item => el('pre', {}, item.text)));
      if (atEnd) output.scrollTop = output.scrollHeight;
    };
    search.addEventListener('input', render); outcome.addEventListener('change', render);
    const start = button('Start tail', () => {
      if (this.socket) return;
      const url = new URL('/ws/workers', location.href); url.protocol = location.protocol === 'https:' ? 'wss:' : 'ws:';
      const socket = new WebSocket(url); this.socket = socket; status.textContent = 'Connecting to Cloudflare tail…';
      socket.onopen = () => socket.send(JSON.stringify({ ctx: this.ctx, name: this.current, action: 'tail' }));
      socket.onmessage = event => {
        let message; try { message = JSON.parse(event.data); } catch { return; }
        if (message.type === 'ready') status.textContent = `Tail connected until ${message.expires_at}. ${message.note}`;
        else if (message.type === 'error') status.textContent = `${message.error} ${message.recovery}`;
        else if (message.type === 'event') {
          const text = JSON.stringify(message.event, null, 2); this.logs.push({ text, event: message.event }); bytes += new TextEncoder().encode(text).length;
          while (this.logs.length > 500 || bytes > 2 * 1024 * 1024) { bytes -= new TextEncoder().encode(this.logs.shift().text).length; dropped++; }
          if (dropped) status.textContent = `Tail active. ${dropped} older events dropped by the bounded buffer. Provider sampling may also apply.`; render();
        }
      };
      socket.onclose = () => { if (this.socket === socket) this.socket = null; if (status.isConnected && !status.textContent.includes('failed')) status.textContent += ' Tail disconnected. Start again to reconnect; no automatic retries.'; };
      socket.onerror = () => { status.textContent = 'Tail connection failed. Reconnect permissions or open Dashboard Real-time logs.'; };
    });
    const pause = button('Pause scroll', () => { paused = !paused; pause.textContent = paused ? 'Resume scroll' : 'Pause scroll'; if (!paused) render(); });
    panel.append(note('Redaction is best-effort. Do not log secrets in Worker code. Logs remain in this tab only; provider sampling and drops can occur. No events does not imply a healthy Worker.'), el('div', { class: 'ws-actions' }, start, button('Stop tail', () => { this.socket?.close(); this.socket = null; status.textContent = 'Tail stopped.'; }), pause, button('Copy sanitized logs', () => this.copy(this.logs.map(i => i.text).join('\n'))), link('Dashboard Real-time logs', `${this.detail.dashboard}/logs`)), el('div', { class: 'ws-toolbar' }, search, outcome), status, output);
  }
  async triggersPanel(panel, valid) {
    const data = await this.api('triggers'); if (!valid()) return;
    panel.append(el('h3', {}, 'workers.dev & preview URLs'));
    const endpoint = data.endpoint.data || {}; const enabled = el('input', { type: 'checkbox', checked: endpoint.enabled === true }); const previews = el('input', { type: 'checkbox', checked: endpoint.previews_enabled === true });
    panel.append(label('Production workers.dev endpoint', enabled), label('Version preview URLs', previews), button('Save endpoint exposure', () => this.task(async () => {
      if (!await confirmed('Change public endpoints?', `Production workers.dev: ${enabled.checked ? 'enabled' : 'disabled'}. Preview URLs: ${previews.checked ? 'enabled' : 'disabled'}. Custom domains/routes may remain reachable. OAuth in FlareArc does not protect runtime traffic.`)) return;
      await this.api('endpoint', { enabled: enabled.checked, previews_enabled: previews.checked, confirmed: true }); this.detail = await this.api('detail'); this.message('Endpoint state read back from Cloudflare.'); this.showTab('Triggers & Domains');
    })), button('Set up account subdomain', () => this.setupSubdomain()));
    if (data.endpoint.error) panel.append(note(data.endpoint.error, 'warn'));
    panel.append(el('h3', {}, 'Cron schedules · UTC'));
    const schedules = list(data.schedules.data); const baseline = data.schedules.digest;
    const cron = input('0 * * * *', '0 * * * *');
    const preset = select([['0 * * * *', 'Hourly (UTC)'], ['0 0 * * *', 'Daily at midnight UTC'], ['0 0 * * MON', 'Monday at midnight UTC']], '0 * * * *'); preset.addEventListener('change', () => { cron.value = preset.value; });
    const update = async (add, remove = '') => {
      if (!await confirmed('Change cron schedule?', `${remove ? `Remove ${remove}. ` : ''}${add ? `Add ${add} (UTC). ` : ''}Other schedules are preserved. Changes may take several minutes to propagate. No job is run by this action.`)) return;
      await this.api('cron', { add, remove, base: baseline, confirmed: true }); this.message('Cron update confirmed. Cloudflare handles execution.'); this.showTab('Triggers & Domains');
    };
    if (data.schedules.state === 'available') {
      schedules.forEach(s => panel.append(el('div', { class: 'ws-binding-row' }, el('code', {}, s.cron), button('Edit cron', () => this.task(async () => { const value = await ask('Edit cron (UTC)', 'Five-field cron expression', s.cron); if (value !== null) await update(value, s.cron); })), button('Delete cron', () => this.task(() => update('', s.cron))))));
      panel.append(label('Preset', preset), label('Five-field expression (UTC)', cron, 'Arbitrary source may not export a scheduled handler. Verify your code; no Run now endpoint is created.'), button('Add cron', () => this.task(() => update(cron.value))));
    } else panel.append(note(data.schedules.error || 'Schedules unavailable', 'warn'));
    panel.append(el('h3', {}, 'Custom domains & routes'), note('A Custom Domain makes this Worker the origin. A Route runs in front of an existing proxied origin. Existing DNS/Tunnel/Pages associations are never overwritten. Certificate readiness may remain pending.'));
    const zones = Array.isArray(data.zones) ? data.zones : []; const zone = select(zones.map(z => [z.id, z.name]), zones[0]?.id); const hostname = input('api.your-domain'); const type = select([['domain_add', 'Custom Domain'], ['route_add', 'Route with existing proxied origin']], 'domain_add'); const pattern = input('api.your-domain/*');
    panel.append(label('Zone in this account', zone), label('Hostname', hostname), label('Routing type', type), label('Route pattern (routes only)', pattern), button('Connect hostname', () => this.task(async () => {
      if (!await confirmed('Connect public hostname?', `${hostname.value} → ${this.current}. This can affect public traffic and provision a certificate. Studio refuses existing DNS/domain/route conflicts.`)) return;
      const result = await this.api(type.value, { zone_id: zone.value, hostname: hostname.value, pattern: pattern.value, confirmed: true }); this.message('Cloudflare accepted the routing change. Review provisioning state below.'); this.showTab('Triggers & Domains');
    })));
    const domains = list(data.domains.data).filter(d => d.service === this.current);
    domains.forEach(d => panel.append(el('div', { class: 'ws-binding-row' }, el('code', {}, d.hostname), el('span', {}, d.status || 'Provider domain attached; certificate readiness unknown'), button('Remove domain', () => this.task(async () => {
      if (!await confirmed('Remove Worker domain?', `${d.hostname} will detach from this Worker. Other zones and DNS records are not deleted.`)) return;
      await this.api('domain_delete', { id: d.id, zone_id: d.zone_id, hostname: d.hostname, confirmed: true }); this.showTab('Triggers & Domains');
    })))));
    const routeOutput = el('div'); const routeZone = select(zones.map(z => [z.id, z.name]), zones[0]?.id);
    panel.append(el('h3', {}, 'Zone routes'), label('Zone to inspect routes', routeZone), button('Load routes', () => this.task(async () => {
      const routes = await this.api('routes', { zone_id: routeZone.value }); if (!valid()) return;
      routeOutput.replaceChildren(...list(routes).filter(r => r.script === this.current).map(r => el('div', { class: 'ws-binding-row' }, el('code', {}, r.pattern), button('Remove route', () => this.task(async () => {
        const host = r.pattern.replace(/^https?:\/\//, '').split('/')[0];
        if (!await confirmed('Remove Worker route?', r.pattern)) return;
        await this.api('route_delete', { id: r.id, zone_id: routeZone.value, hostname: host, confirmed: true }); this.message('Route removed. Refresh routes.');
      })))));
    })), routeOutput, el('h3', {}, 'Access protection'), note('FlareArc OAuth protects the control plane only. Review an Access application/policy for supported runtime hostnames through the existing Access module. No bypass policy is created.'), link('Open Access applications', '/applications'), link('Open Mail triggers', '/mail'), link('Review queues and other triggers', this.detail.dashboard));
  }
  settingsPanel(panel) {
    panel.append(el('h3', {}, 'Diagnostics & limits'), note('Diagnostics use provider state only. Opening this page never invokes your production Worker.'), this.stat('Source management', this.detail.source), this.stat('Direct editing', this.detail.edit_blocker || 'Eligible for guarded direct version upload'), this.stat('Compatibility date', this.detail.snapshot.settings.compatibility_date || 'Unknown'), this.stat('Worker plan / remaining quota', 'Unavailable from this response'));
    panel.append(el('p', {}, 'Cloudflare reference limits: Free 100,000 requests/day, HTTP CPU 10 ms, memory 128 MB/isolate. These references are not your account usage or remaining allowance. D1, KV, R2 and Mail have separate limits.'), link('Cloudflare current limits', 'https://developers.cloudflare.com/workers/platform/limits/'), el('details', {}, el('summary', {}, 'Provider settings'), pre(this.detail.snapshot.settings)), el('h3', {}, 'Delete Worker'), note('Deletion removes this Worker and its endpoints/cron. D1/KV/R2 resources remain. Git/service dependencies may exist; all dependencies cannot be verified here.', 'warn'));
    panel.append(button('Inspect OAuth permissions', () => this.task(async () => { const data = await this.api('permissions'); const diagnostics = el('details', { open: '' }, el('summary', {}, 'OAuth grant and official registry'), pre(data)); panel.append(diagnostics); })), link('Grant permissions', '/auth/login?access=workers'));
    panel.append(button('Delete Worker', () => this.task(async () => {
      if (!await confirmed('Delete this Worker?', `Delete ${this.current}. Known bindings: ${(this.detail.snapshot.settings.bindings || []).map(b => b.name).join(', ') || 'none returned'}. Source: ${this.detail.source}. Dependent services may break. No force or storage cascade.`, this.current)) return;
      await this.api('delete', { confirmation: this.current }); this.dirty = false; this.message('Worker deletion confirmed by Cloudflare read-back.'); this.overview();
    })));
  }
  playground() {
    const endpoints = []; const endpoint = this.endpoint(); if (endpoint) endpoints.push(endpoint);
    for (const domain of list(this.detail?.domains?.data).filter(d => d.service === this.current && /^[a-z0-9.-]+$/.test(d.hostname))) endpoints.push(`https://${domain.hostname}`);
    const host = el('section', { class: 'ws-playground' });
    if (!endpoints.length) { host.append(note('Enable and verify a Worker endpoint in Triggers & Domains before sending a request.')); return host; }
    const selected = select(endpoints.map(url => [url, url]), endpoints[0]); const method = select(['GET', 'HEAD', 'POST', 'PUT', 'PATCH', 'DELETE', 'OPTIONS'].map(v => [v, v]), 'GET'); const path = input('/path?query=value', '/health');
    const headers = el('textarea', { class: 'input', rows: '3', placeholder: '{"Content-Type":"application/json","Authorization":"Bearer REPLACE_ME"}', 'aria-label': 'Request headers JSON' });
    const body = el('textarea', { class: 'input', rows: '4', placeholder: 'Request body', 'aria-label': 'Request body' }); const output = el('div', { class: 'ws-play-response' });
    let last = null; const request = () => {
      if (!path.value.startsWith('/') || path.value.startsWith('//') || /[\\\u0000-\u001f]/.test(path.value) || path.value.length > 4096) throw new Error('Use a relative /path within the selected endpoint.');
      const base = new URL(selected.value); const url = new URL(path.value, base);
      if (base.protocol !== 'https:' || url.origin !== base.origin || url.username || url.password) throw new Error('Request must stay on the selected HTTPS endpoint.');
      const raw = headers.value.trim() ? JSON.parse(headers.value) : {}; if (!raw || Array.isArray(raw) || typeof raw !== 'object') throw new Error('Headers must be a JSON object.');
      if (Object.entries(raw).some(([k, v]) => typeof v !== 'string' || /[\r\n]/.test(k + v) || /^(cookie|host|origin|referer|proxy-authorization)$/i.test(k))) throw new Error('Invalid or browser-controlled header.');
      if (new TextEncoder().encode(body.value).length > 256 * 1024) throw new Error('Request body exceeds 256 KiB.');
      return { url: url.href, method: method.value, headers: raw, body: ['GET', 'HEAD'].includes(method.value) ? undefined : body.value };
    };
    const send = button('Send request', () => this.task(async () => {
      const req = request(); if (!['GET', 'HEAD', 'OPTIONS'].includes(req.method) && !await confirmed('Send request with side effects?', `${req.method} ${req.url}. This directly invokes your Cloudflare Worker once.`)) return;
      this.playController?.abort(); const controller = new AbortController(); this.playController = controller; const start = performance.now(); const timer = setTimeout(() => controller.abort(), 30000);
      output.replaceChildren(note(`Sending ${req.method} ${req.url}…`));
      try {
        const response = await fetch(req.url, { ...req, credentials: 'omit', redirect: 'error', signal: controller.signal, cache: 'no-store' });
        const reader = response.body?.getReader(); const chunks = []; let size = 0;
        if (reader) { try { for (;;) { const part = await reader.read(); if (part.done) break; size += part.value.length; if (size > 256 * 1024) { await reader.cancel(); throw new Error('Response exceeds the 256 KiB preview limit.'); } chunks.push(part.value); } } finally { reader.releaseLock(); } }
        const bytes = new Uint8Array(size); let offset = 0; for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.length; }
        const mime = response.headers.get('content-type') || ''; const text = /json|text|javascript|xml/.test(mime) ? new TextDecoder().decode(bytes) : `Binary response: ${size} bytes (${mime || 'unknown MIME'})`;
        let display = text; try { display = JSON.stringify(JSON.parse(text), null, 2); } catch {}
        last = { bytes, text: display, mime }; output.replaceChildren(note(`${response.status} ${response.statusText} · ${Math.round(performance.now() - start)} ms · ${size} bytes`), pre(Object.fromEntries(response.headers)), pre(display), button('Copy response', () => this.copy(display)), button('Download response', () => download('worker-response.txt', bytes, 'application/octet-stream')));
      } catch (error) { if (output.isConnected) output.replaceChildren(note(error.name === 'AbortError' ? 'Request cancelled or timed out after 30 seconds.' : `Browser request failed: ${error.message}. CORS, Access, redirects or network restrictions may prevent reading the response. Use cURL or open the endpoint; no server proxy is used.`, 'bad')); }
      finally { clearTimeout(timer); this.playController = null; }
    }, send));
    const language = select([['curl', 'cURL'], ['js', 'JavaScript fetch'], ['python', 'Python requests'], ['rust', 'Rust reqwest']], 'curl');
    host.append(el('div', { class: 'ws-toolbar' }, method, selected, path, send, button('Cancel request', () => this.playController?.abort())), label('Headers (JSON; temporary only)', headers), label('Body', body), el('div', { class: 'ws-actions' }, language, button('Copy request snippet', () => this.task(async () => { const req = request(); this.copy(snippet(req, language.value)); }))), output);
    return host;
  }
  async copy(value) { await this.task(async () => { await navigator.clipboard.writeText(value); this.message('Copied to clipboard.'); }); }
  async exportDraft() {
    await this.task(async () => { const { files, name, entrypoint, compatibility_date, compatibility_flags, bindings, cron, crons } = this.draft; const secret_names = this.draft.secrets.map(s => s.name); downloadZip(await this.api('export', { draft: { files, name, entrypoint, compatibility_date, compatibility_flags, bindings, cron, crons, secret_names } }, '')); this.message('Draft exported without pending secret values. Review configuration before external deployment.'); });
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
