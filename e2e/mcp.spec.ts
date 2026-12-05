import { createHash, randomBytes } from 'node:crypto';
import { createServer } from 'node:http';
import { test as base, expect } from './support';

const test = base.extend<{ oauthCallback: string }>({
  oauthCallback: async ({}, use) => {
    const path = '/flarearc-e2e-callback';
    const server = createServer((request, response) => {
      if (request.method !== 'GET' || request.url?.split('?')[0] !== path) {
        response.writeHead(404).end();
        return;
      }
      response.writeHead(200, { 'Content-Type': 'text/html', 'Cache-Control': 'no-store', 'Referrer-Policy': 'no-referrer' });
      response.end('<p>FlareArc E2E callback</p>');
    });
    try {
      await new Promise<void>((resolve, reject) => {
        server.once('error', reject);
        server.listen(0, '127.0.0.1', resolve);
      });
      const address = server.address();
      if (!address || typeof address === 'string') throw new Error('OAuth callback listener is unavailable.');
      await use(`http://127.0.0.1:${address.port}${path}`);
    } finally {
      server.closeAllConnections();
      await new Promise<void>(resolve => server.close(() => resolve()));
    }
  },
});

test.beforeEach(async ({ authenticated }) => { void authenticated; });

test('MCP | OAuth consent, PKCE, inventory tools, refresh và revoke', async ({ page, context, oauthCallback }) => {
  test.setTimeout(240_000);
  const origin = new URL(process.env.E2E_BASE_URL!).origin;
  const callback = oauthCallback;
  const verifier = randomBytes(48).toString('base64url');
  const challenge = createHash('sha256').update(verifier).digest('base64url');
  const state = randomBytes(16).toString('hex');
  const account = await page.locator('#acct-select').inputValue();
  const scopes = ['infra:read', 'infra:diagnose', 'workers:read', 'pages:read', 'r2:read', 'd1:read', 'mail:read'];
  const registration = await context.request.post(`${origin}/mcp/oauth/register`, {
    data: { client_name: 'FlareArc E2E', redirect_uris: [callback], token_endpoint_auth_method: 'none', grant_types: ['authorization_code', 'refresh_token'], response_types: ['code'] },
  });
  expect(registration.status(), 'MCP client registration').toBe(201);
  const client = await registration.json();
  const authorization = new URL('/mcp/oauth/authorize', origin);
  for (const [key, value] of Object.entries({ response_type: 'code', client_id: client.client_id, redirect_uri: callback, state, code_challenge: challenge, code_challenge_method: 'S256', resource: `${origin}/mcp`, scope: scopes.join(' ') })) authorization.searchParams.set(key, value);
  let access = '';
  let refresh = '';
  let session = '';
  let requestId = 1;
  const rpc = async (method: string, params?: object, notification = false) => {
    const response = await context.request.post(`${origin}/mcp`, {
      headers: { Authorization: `Bearer ${access}`, Accept: 'application/json, text/event-stream', 'MCP-Protocol-Version': '2025-06-18', ...(session ? { 'Mcp-Session-Id': session } : {}) },
      data: { jsonrpc: '2.0', ...(notification ? {} : { id: requestId++ }), method, ...(params ? { params } : {}) },
      timeout: 45_000,
    });
    const sid = response.headers()['mcp-session-id'];
    if (sid) session = sid;
    if (notification) return { status: response.status(), message: null };
    const text = await response.text();
    let message;
    try { message = JSON.parse(text); }
    catch { const events = text.split('\n').filter(line => line.startsWith('data:')).map(line => JSON.parse(line.slice(5))); message = events.find(event => event.id != null); }
    return { status: response.status(), message };
  };
  const call = async (name: string, args: object = {}) => {
    const { status, message } = await rpc('tools/call', { name, arguments: args });
    expect.soft(status, `${name} HTTP`).toBe(200);
    const failed = Boolean(message?.error || message?.result?.isError);
    expect.soft(failed, `${name} trả kết quả hợp lệ`).toBe(false);
    const data = message?.result?.structuredContent;
    const visit = (value: unknown) => {
      if (!value || typeof value !== 'object') return;
      for (const [key, child] of Object.entries(value)) {
        expect.soft(/^(access_token|refresh_token|client_secret|private_key|smtp_password|source_code|script_content|env_vars)$/i.test(key), `${name}: chỉ có metadata`).toBe(false);
        visit(child);
      }
    };
    visit(data);
    test.info().annotations.push({ type: 'coverage', description: `${name}: ${failed ? 'FAIL' : 'đã gọi tool thật'}` });
    return data;
  };
  try {
    const authorizationResponse = await page.goto(authorization.href);
    expect(authorizationResponse?.status()).toBe(200);
    const formPolicy = authorizationResponse?.headers()['content-security-policy']
      ?.split(';').find(directive => directive.trim().startsWith('form-action '))?.trim().split(/\s+/) || [];
    expect(formPolicy).toContain("'self'");
    expect(formPolicy).toContain(new URL(callback).origin);
    expect(formPolicy).not.toContain('*');
    await expect(page.locator('form[action="/mcp/oauth/consent"]')).toBeVisible();
    await page.locator('select[name="account"]').selectOption(account);
    await page.locator('select[name="mode"]').selectOption('read_only');
    await page.locator('select[name="duration"]').selectOption('1');
    if (process.env.E2E_ZONE_ID) await page.locator('input[name="zones"]').fill(process.env.E2E_ZONE_ID);
    for (const scope of scopes.slice(1)) await page.locator(`input[type="checkbox"][name="tools"][value="${scope}"]`).check();
    const consentResponse = page.waitForResponse(response => new URL(response.url()).pathname === '/mcp/oauth/consent' && response.request().method() === 'POST');
    await page.locator('button[name="decision"][value="allow"]').click();
    expect((await consentResponse).status(), 'Form consent được xử lý và chuyển hướng về callback').toBe(303);
    await expect(page).toHaveURL(url => url.origin === new URL(callback).origin && url.pathname === new URL(callback).pathname);
    const returned = new URL(page.url());
    expect(Boolean(returned.searchParams.get('state') === state), 'OAuth state khớp').toBe(true);
    expect(returned.searchParams.has('error'), 'Consent thành công').toBe(false);
    const exchange = await context.request.post(`${origin}/mcp/oauth/token`, { form: { grant_type: 'authorization_code', client_id: client.client_id, code: returned.searchParams.get('code')!, redirect_uri: callback, code_verifier: verifier, resource: `${origin}/mcp` } });
    expect(exchange.status(), 'PKCE exchange').toBe(200);
    const tokens = await exchange.json(); access = tokens.access_token; refresh = tokens.refresh_token;
    expect(Boolean(access && refresh), 'Có token cho client E2E').toBe(true);
    const initialized = await rpc('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'flarearc-e2e', version: '1.0.0' } });
    expect(initialized.status).toBe(200);
    expect(Boolean(initialized.message?.result?.serverInfo), 'MCP initialize có serverInfo').toBe(true);
    await rpc('notifications/initialized', {}, true);
    const listed = await rpc('tools/list');
    expect(listed.status).toBe(200);
    const names: string[] = listed.message.result.tools.map((tool: { name: string }) => tool.name);
    for (const name of ['workers_list', 'worker_inspect', 'pages_list', 'pages_inspect', 'r2_list_buckets', 'r2_bucket_inspect', 'd1_list_databases', 'd1_inspect_database', 'd1_database_schema', 'mail_status', 'mail_list_rules', 'mail_diagnose']) expect.soft(names, 'MCP tool inventory').toContain(name);
    await call('list_accounts');
    await call('list_zones');
    const workers = await call('workers_list', { limit: 5 });
    if (workers?.items?.length) await call('worker_inspect', { name: workers.items[0].name });
    const pages = await call('pages_list', { limit: 5 });
    if (pages?.items?.length) await call('pages_inspect', { name: pages.items[0].name });
    const buckets = await call('r2_list_buckets', { limit: 5 });
    if (buckets?.items?.length) {
      const item = buckets.items[0];
      await call('r2_bucket_inspect', { name: item.bucket?.name || item.name, jurisdiction: item.bucket?.jurisdiction || item.jurisdiction || 'default' });
    }
    const databases = await call('d1_list_databases', { limit: 5 });
    if (databases?.items?.length) {
      await call('d1_inspect_database', { database_id: databases.items[0].uuid });
      await call('d1_database_schema', { database_id: databases.items[0].uuid });
    }
    if (process.env.E2E_ZONE_ID) {
      for (const name of ['mail_status', 'mail_list_rules', 'mail_diagnose']) await call(name, { zone_id: process.env.E2E_ZONE_ID });
    } else test.info().annotations.push({ type: 'coverage', description: 'Mail MCP chưa chạy: chưa chọn zone.' });
    const rotated = await context.request.post(`${origin}/mcp/oauth/token`, { form: { grant_type: 'refresh_token', refresh_token: refresh, client_id: client.client_id, resource: `${origin}/mcp` } });
    expect(rotated.status(), 'MCP refresh token').toBe(200);
    const next = await rotated.json();
    expect(Boolean(next.refresh_token && next.refresh_token !== refresh), 'Refresh token được rotate').toBe(true);
    access = next.access_token; refresh = next.refresh_token;
    expect((await rpc('tools/list')).status).toBe(200);
    await context.request.post(`${origin}/mcp/oauth/revoke`, { form: { token: access } });
    const revoked = await context.request.post(`${origin}/mcp`, { headers: { Authorization: `Bearer ${access}`, Accept: 'application/json, text/event-stream' }, data: { jsonrpc: '2.0', id: 999, method: 'tools/list' } });
    expect(revoked.status(), 'Token đã revoke bị từ chối').toBe(401);
  } finally {
    if (access) await context.request.post(`${origin}/mcp/oauth/revoke`, { form: { token: access } });
    if (refresh) await context.request.post(`${origin}/mcp/oauth/revoke`, { form: { token: refresh } });
    const settingsResponse = await page.goto('/settings');
    expect(settingsResponse?.headers()['content-security-policy']).not.toContain(new URL(callback).origin);
    await expect(page.locator('#acct-select'), 'Browser owner vẫn đăng nhập sau khi revoke client thử').toBeVisible();
  }
});
