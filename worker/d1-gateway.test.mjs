import test from 'node:test';
import assert from 'node:assert/strict';
import { handleRequest } from './d1-gateway.js';
import { webcrypto } from 'node:crypto';

if (!globalThis.crypto) globalThis.crypto = webcrypto;

const key = 'test-only-key-with-more-than-256-bits-of-entropy-1234567890';
const digest = Buffer.from(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(key))).toString('hex');
const manifest = {
  format_version: 1, template_version: '1.0.0', disabled: false,
  limits: { default_page_size: 20, max_page_size: 100, max_body_bytes: 262144, max_filters: 8 },
  tables: [{ alias: 'products', actual_table: 'products', identity_columns: ['id'], read_columns: ['id', 'name'], insert_columns: ['name'], update_columns: ['name'], operations: ['read'], filters: ['name'], sorts: ['id'] }],
  queries: [],
};

function db() {
  const calls = [];
  return {
    calls,
    prepare(sql) {
      const call = { sql, binds: [] }; calls.push(call);
      return {
        bind(...values) { call.binds = values; return this; },
        async first() { return { ok: 1 }; },
        async all() {
          if (sql.startsWith('PRAGMA')) return { results: [{ name: 'id', pk: 1 }, { name: 'name', pk: 0 }] };
          return { results: [{ id: 1, name: 'Keyboard', secret: 'hidden' }] };
        },
        async run() { return { meta: { changes: 1 } }; },
      };
    },
  };
}

function env(overrides = {}) { return { DB: db(), GATEWAY_KEY_DIGEST: digest, GATEWAY_MANIFEST: JSON.stringify(manifest), ...overrides }; }
function request(path, init = {}) { return new Request(`https://gateway.example${path}`, { ...init, headers: { authorization: `Bearer ${key}`, ...(init.headers || {}) } }); }

test('fails closed without a key or verifier', async () => {
  assert.equal((await handleRequest(new Request('https://gateway.example/v1/health'), env())).status, 401);
  assert.equal((await handleRequest(request('/v1/health'), env({ GATEWAY_KEY_DIGEST: '' }))).status, 401);
});

test('health uses only env.DB and returns no identifiers', async () => {
  const response = await handleRequest(request('/v1/health'), env());
  assert.equal(response.status, 200);
  const body = await response.json();
  assert.equal(body.data.status, 'ready');
  assert.equal(JSON.stringify(body).includes('database'), false);
});

test('list projects allowed columns and binds filters', async () => {
  const environment = env();
  const response = await handleRequest(request('/v1/tables/products?filter[name][eq]=Keyboard&limit=5'), environment);
  assert.equal(response.status, 200);
  assert.deepEqual((await response.json()).data, [{ id: 1, name: 'Keyboard' }]);
  const select = environment.DB.calls.find(call => call.sql.startsWith('SELECT'));
  assert.match(select.sql, /"name" = \?/);
  assert.deepEqual(select.binds, ['Keyboard', 6, 0]);
});

test('read-only policy denies mutation before SQL', async () => {
  const environment = env();
  const response = await handleRequest(request('/v1/tables/products', { method: 'POST', body: JSON.stringify({ name: 'Mouse' }) }), environment);
  assert.equal(response.status, 403);
  assert.equal(environment.DB.calls.some(call => call.sql.startsWith('INSERT')), false);
});

test('unknown routes, fields and oversized bodies are rejected', async () => {
  assert.equal((await handleRequest(request('/v1/query'), env())).status, 404);
  const writable = structuredClone(manifest); writable.tables[0].operations.push('insert');
  assert.equal((await handleRequest(request('/v1/tables/products', { method: 'POST', body: JSON.stringify({ secret: 'x' }) }), env({ GATEWAY_MANIFEST: JSON.stringify(writable) }))).status, 403);
  assert.equal((await handleRequest(request('/v1/tables/products', { method: 'POST', headers: { 'content-length': '999999' }, body: '{}' }), env({ GATEWAY_MANIFEST: JSON.stringify(writable) }))).status, 413);
});

test('schema drift fails closed and errors redact SQL', async () => {
  const environment = env();
  environment.DB.prepare = sql => ({ bind() { return this; }, async first() { return { ok: 1 }; }, async all() { if (sql.startsWith('PRAGMA')) return { results: [{ name: 'id', pk: 0 }] }; throw new Error('SELECT secret FROM products'); } });
  const response = await handleRequest(request('/v1/tables/products'), environment);
  assert.equal(response.status, 409);
  assert.equal(JSON.stringify(await response.json()).includes('SELECT secret'), false);
});
