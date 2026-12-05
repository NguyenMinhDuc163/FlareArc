const json = `const json = (data, status = 200, headers = {}) => Response.json(data, { status, headers });\n`;
const auth = `async function authorized(request, env) {
  if (!env.API_KEY) return false;
  const value = request.headers.get('Authorization') || '';
  const wanted = 'Bearer ' + env.API_KEY;
  const digest = text => crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
  const [a, b] = await Promise.all([digest(value), digest(wanted)]);
  return new Uint8Array(a).reduce((n, byte, i) => n | (byte ^ new Uint8Array(b)[i]), 0) === 0;
}
`;
const body = `async function readBody(request, limit = 65536) {
  if (Number(request.headers.get('content-length')) > limit) throw new Error('Payload too large');
  const reader = request.body?.getReader(); if (!reader) return '';
  const chunks = []; let size = 0;
  try { for (;;) { const { done, value } = await reader.read(); if (done) break;
    size += value.byteLength; if (size > limit) { await reader.cancel(); throw new Error('Payload too large'); } chunks.push(value); }
  } finally { reader.releaseLock(); }
  const bytes = new Uint8Array(size); let offset = 0;
  for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.length; }
  return new TextDecoder().decode(bytes);
}
`;
const publicFetch = `export default {
  async fetch(request) {
    const url = new URL(request.url);
    const headers = { 'Access-Control-Allow-Origin': '*' };
    if (request.method !== 'GET' && request.method !== 'HEAD') return json({ error: 'Method not allowed' }, 405, { ...headers, Allow: 'GET, HEAD' });
    if (url.pathname !== '/' && url.pathname !== '/health') return json({ error: 'Not found' }, 404, headers);
    return json({ ok: true, service: 'worker' }, 200, headers);
  },
};`;
const protectedFetch = `export default {
  async fetch(request, env) {
    if (!await authorized(request, env)) return json({ error: 'Unauthorized' }, 401);
    const url = new URL(request.url);
    if (request.method === 'GET' && url.pathname === '/health') return json({ ok: true });
    if (request.method === 'POST' && url.pathname === '/echo') {
      try { return json({ received: JSON.parse(await readBody(request)) }); }
      catch { return json({ error: 'Invalid JSON or payload too large' }, 400); }
    }
    return json({ error: 'Not found' }, 404);
  },
};`;
const d1 = `export default {
  async fetch(request, env) {
    if (!await authorized(request, env)) return json({ error: 'Unauthorized' }, 401);
    const url = new URL(request.url);
    const match = /^\\/items(?:\\/(\\d+))?$/.exec(url.pathname);
    if (!match) return json({ error: 'Not found' }, 404);
    if (!env.DB) return json({ error: 'Database not configured' }, 503);
    try {
      const id = match[1] ? Number(match[1]) : null;
      if (request.method === 'GET') {
        if (id) { const item = await env.DB.prepare('SELECT id, title FROM flarearc_studio_items WHERE id = ?').bind(id).first(); return json(item || { error: 'Not found' }, item ? 200 : 404); }
        const offset = Number(url.searchParams.get('offset') || 0);
        if (!Number.isSafeInteger(offset) || offset < 0 || offset > 100000) return json({ error: 'Invalid offset' }, 400);
        return json(await env.DB.prepare('SELECT id, title FROM flarearc_studio_items ORDER BY id LIMIT 50 OFFSET ?').bind(offset).all());
      }
      if ((request.method === 'POST' && !id) || (request.method === 'PUT' && id)) {
        const data = JSON.parse(await readBody(request));
        if (typeof data.title !== 'string' || !data.title.trim() || data.title.length > 200) return json({ error: 'title must contain 1–200 characters' }, 400);
        const result = id ? await env.DB.prepare('UPDATE flarearc_studio_items SET title = ? WHERE id = ?').bind(data.title, id).run() : await env.DB.prepare('INSERT INTO flarearc_studio_items (title) VALUES (?)').bind(data.title).run();
        return json({ id: id || result.meta.last_row_id, changes: result.meta.changes }, id ? 200 : 201);
      }
      if (request.method === 'DELETE' && id) { const result = await env.DB.prepare('DELETE FROM flarearc_studio_items WHERE id = ?').bind(id).run(); return json({ changes: result.meta.changes }); }
      return json({ error: 'Method not allowed' }, 405, { Allow: 'GET, POST, PUT, DELETE' });
    } catch { return json({ error: 'Database operation failed; verify schema and input' }, 400); }
  },
};`;
const kv = `export default {
  async fetch(request, env) {
    if (!await authorized(request, env)) return json({ error: 'Unauthorized' }, 401);
    const url = new URL(request.url); const key = url.pathname.slice(1);
    if (!/^[a-zA-Z0-9_-]{1,128}$/.test(key)) return json({ error: 'Invalid key' }, 400);
    if (!env.CACHE) return json({ error: 'Cache not configured' }, 503);
    if (request.method === 'GET') { const value = await env.CACHE.get(key); return value === null ? json({ error: 'Not found' }, 404) : new Response(value, { headers: { 'Content-Type': 'text/plain;charset=utf-8' } }); }
    if (request.method === 'PUT') {
      const ttl = Number(url.searchParams.get('ttl') || 3600);
      if (!Number.isSafeInteger(ttl) || ttl < 60 || ttl > 2592000) return json({ error: 'TTL must be 60–2592000 seconds' }, 400);
      try { await env.CACHE.put(key, await readBody(request), { expirationTtl: ttl }); return json({ saved: true, consistency: 'eventual' }); }
      catch { return json({ error: 'Payload too large or write failed' }, 400); }
    }
    if (request.method === 'DELETE') { await env.CACHE.delete(key); return json({ deleted: true, consistency: 'eventual' }); }
    return json({ error: 'Method not allowed' }, 405, { Allow: 'GET, PUT, DELETE' });
  },
};`;
const r2 = `export default {
  async fetch(request, env) {
    if (!await authorized(request, env)) return json({ error: 'Unauthorized' }, 401);
    const key = new URL(request.url).pathname.slice(1);
    if (!/^[a-zA-Z0-9][a-zA-Z0-9_./-]{0,239}$/.test(key) || key.split('/').some(s => s === '..' || s === '.' || !s)) return json({ error: 'Invalid object key' }, 400);
    if (!env.BUCKET) return json({ error: 'Bucket not configured' }, 503);
    if (request.method === 'GET') {
      const object = await env.BUCKET.get(key); if (!object) return json({ error: 'Not found' }, 404);
      return new Response(object.body, { headers: { 'Content-Type': 'application/octet-stream', 'Content-Disposition': 'attachment', ETag: object.httpEtag, 'X-Content-Type-Options': 'nosniff' } });
    }
    if (request.method === 'PUT') {
      // Buffer at most 1 MiB to enforce actual bytes even when Content-Length is missing.
      const limit = 1048576; const reader = request.body?.getReader(); const chunks = []; let size = 0;
      if (!reader) return json({ error: 'Body required' }, 400);
      try { for (;;) { const part = await reader.read(); if (part.done) break; size += part.value.byteLength;
        if (size > limit) { await reader.cancel(); return json({ error: 'Maximum upload is 1 MiB' }, 413); } chunks.push(part.value); }
      } finally { reader.releaseLock(); }
      const data = new Uint8Array(size); let offset = 0; for (const chunk of chunks) { data.set(chunk, offset); offset += chunk.length; }
      const result = await env.BUCKET.put(key, data, { onlyIf: { etagDoesNotMatch: '*' } });
      return json(result ? { key, etag: result.etag } : { error: 'Object already exists; overwrite is disabled' }, result ? 201 : 412);
    }
    if (request.method === 'DELETE') { await env.BUCKET.delete(key); return json({ deleted: true }); }
    return json({ error: 'Method not allowed' }, 405, { Allow: 'GET, PUT, DELETE' });
  },
};`;
const shortener = `export default {
  async fetch(request, env) {
    const url = new URL(request.url); const key = url.pathname.slice(1);
    if (!env.CACHE) return json({ error: 'Cache not configured' }, 503);
    if (request.method === 'GET' && /^[a-zA-Z0-9_-]{6,32}$/.test(key)) {
      const target = await env.CACHE.get('link:' + key); if (!target) return json({ error: 'Not found' }, 404);
      let parsed; try { parsed = new URL(target); } catch { return json({ error: 'Invalid stored link' }, 500); }
      if (!['http:', 'https:'].includes(parsed.protocol) || parsed.username || parsed.password) return json({ error: 'Invalid stored link' }, 500);
      return Response.redirect(parsed.href, 302);
    }
    if (request.method !== 'POST' || url.pathname !== '/') return json({ error: 'Not found' }, 404);
    if (!await authorized(request, env)) return json({ error: 'Unauthorized' }, 401);
    try {
      const data = JSON.parse(await readBody(request)); const target = new URL(data.url);
      if (!['http:', 'https:'].includes(target.protocol) || target.username || target.password || target.href.length > 2048) return json({ error: 'Invalid HTTP URL' }, 400);
      const slug = crypto.randomUUID().replaceAll('-', '').slice(0, 16);
      await env.CACHE.put('link:' + slug, target.href);
      return json({ url: url.origin + '/' + slug, note: 'KV is eventually consistent; new links can take time to appear' }, 201);
    } catch { return json({ error: 'Invalid input' }, 400); }
  },
};`;
const webhook = `export default {
  async fetch(request, env) {
    if (request.method !== 'POST') return json({ error: 'Method not allowed' }, 405, { Allow: 'POST' });
    if (!env.WEBHOOK_SECRET) return json({ error: 'Webhook secret not configured' }, 503);
    // Protocol: X-Webhook-Timestamp = Unix seconds, X-Webhook-Signature = hex HMAC-SHA256(timestamp + '.' + raw body).
    // Five-minute replay window; repeated valid deliveries inside the window require durable deduplication in your application.
    const timestamp = request.headers.get('X-Webhook-Timestamp') || '';
    const signature = request.headers.get('X-Webhook-Signature') || '';
    if (!/^\\d{10,}$/.test(timestamp) || Math.abs(Date.now() / 1000 - Number(timestamp)) > 300 || !/^[a-fA-F0-9]{64}$/.test(signature)) return json({ error: 'Invalid signature or timestamp' }, 401);
    try {
      const raw = await readBody(request); const key = await crypto.subtle.importKey('raw', new TextEncoder().encode(env.WEBHOOK_SECRET), { name: 'HMAC', hash: 'SHA-256' }, false, ['verify']);
      const bytes = Uint8Array.from(signature.match(/../g), pair => parseInt(pair, 16));
      const valid = await crypto.subtle.verify('HMAC', key, bytes, new TextEncoder().encode(timestamp + '.' + raw));
      if (!valid) return json({ error: 'Invalid signature' }, 401);
      // Add your idempotent webhook processing here. Never log credentials or raw sensitive payloads.
      return json({ accepted: true }, 202);
    } catch { return json({ error: 'Invalid or oversized webhook' }, 400); }
  },
};`;
const gateway = `export default {
  async fetch(request, env) {
    if (!await authorized(request, env)) return json({ error: 'Unauthorized' }, 401);
    if (request.method !== 'GET' || new URL(request.url).pathname !== '/health') return json({ error: 'Not found' }, 404);
    if (!env.SERVICE) return json({ error: 'Service not configured' }, 503);
    // Fixed service-bound target; client URLs and Authorization are never forwarded.
    return env.SERVICE.fetch(new Request('https://service.internal/health', { method: 'GET', redirect: 'error', headers: { Accept: 'application/json' } }));
  },
};`;
const email = `export default {
  async fetch(request, env) {
    if (!await authorized(request, env)) return json({ error: 'Unauthorized' }, 401);
    if (request.method !== 'POST' || new URL(request.url).pathname !== '/send') return json({ error: 'Not found' }, 404);
    if (!env.EMAIL || !env.EMAIL_FROM || !env.EMAIL_TO) return json({ error: 'Verified sender and destination are required' }, 503);
    try {
      const data = JSON.parse(await readBody(request, 16384));
      if (typeof data.subject !== 'string' || data.subject.length > 200 || /[\\r\\n]/.test(data.subject) || typeof data.text !== 'string' || data.text.length > 10000) return json({ error: 'Invalid subject/text' }, 400);
      await env.EMAIL.send({ from: env.EMAIL_FROM, to: env.EMAIL_TO, subject: data.subject, text: data.text });
      return json({ accepted: true }, 202);
    } catch { return json({ error: 'Mail send rejected; verify sender, destination and plan in Mail' }, 400); }
  },
};`;
export const schema = 'CREATE TABLE IF NOT EXISTS flarearc_studio_items (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL);';
export const templates = [
  { id: 'hello', title: 'Hello World', description: 'A public JSON endpoint with /health and read-only CORS.', code: json + publicFetch, public: true },
  { id: 'blank', title: 'Blank Worker', description: 'A valid JavaScript module ready for your fetch handler.', code: json + publicFetch, public: true },
  { id: 'rest', title: 'REST API', description: 'Health and bounded JSON echo. Mutation requires a bearer secret.', code: json + auth + body + protectedFetch, secrets: ['API_KEY'], public: true },
  { id: 'd1', title: 'D1 CRUD', description: 'Private items API with prepared SQL, pagination and input validation.', code: json + auth + body + d1, resource: 'd1', binding: 'DB', secrets: ['API_KEY'], public: true },
  { id: 'r2', title: 'R2 File API', description: 'Private object reads, bounded uploads and deletes. Overwrites disabled.', code: json + auth + r2, resource: 'r2', binding: 'BUCKET', secrets: ['API_KEY'], public: true },
  { id: 'kv', title: 'KV Cache API', description: 'Private key/value API, explicit TTL and eventual consistency.', code: json + auth + body + kv, resource: 'kv', binding: 'CACHE', secrets: ['API_KEY'], public: true },
  { id: 'webhook', title: 'Webhook Handler', description: 'HMAC-SHA256 raw body verification with a five-minute timestamp window.', code: json + body + webhook, secrets: ['WEBHOOK_SECRET'], public: true },
  { id: 'shortener', title: 'URL Shortener', description: 'Authenticated link creation and intentional public redirects using KV.', code: json + auth + body + shortener, resource: 'kv', binding: 'CACHE', secrets: ['API_KEY'], public: true },
  { id: 'cron', title: 'Scheduled Job', description: 'A harmless hourly scheduled handler. No public HTTP endpoint.', code: `export default { async scheduled(controller, env, ctx) { console.log({ event: 'scheduled', cron: controller.cron, time: controller.scheduledTime }); } };`, cron: '0 * * * *', public: false },
  { id: 'health', title: 'Health Check', description: 'Read-only status for this Worker. No arbitrary target URLs.', code: json + publicFetch, public: true },
  { id: 'email', title: 'Email Sender', description: 'Authenticated send through verified Email Service sender and destination.', code: json + auth + body + email, resource: 'email', binding: 'EMAIL', secrets: ['API_KEY'], public: true },
  { id: 'gateway', title: 'API Gateway', description: 'Authenticated GET /health through a fixed service binding.', code: json + auth + gateway, resource: 'service', binding: 'SERVICE', secrets: ['API_KEY'], public: true },
  { id: 'auth', title: 'Authenticated API', description: 'Fail-closed bearer authentication; secrets stay out of source.', code: json + auth + body + protectedFetch, secrets: ['API_KEY'], public: true },
];
