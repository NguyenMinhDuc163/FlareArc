const textEncoder = new TextEncoder();
const MAX_KEY_LENGTH = 512;

function json(body, status = 200, requestId = crypto.randomUUID(), maximum = Infinity) {
  const encoded = JSON.stringify(body);
  if (textEncoder.encode(encoded).length > maximum) return failure('RESULT_TOO_LARGE', 'result exceeds the configured response limit; reduce limit or filters', 413, requestId);
  return new Response(encoded, {
    status,
    headers: {
      'content-type': 'application/json; charset=utf-8',
      'cache-control': 'no-store',
      'x-content-type-options': 'nosniff',
      'x-request-id': requestId,
    },
  });
}

function failure(code, message, status, requestId) {
  return json({ ok: false, error: { code, message, request_id: requestId } }, status, requestId);
}

function quoteIdentifier(value) {
  if (typeof value !== 'string' || !value || /[\0-\x1f\x7f]/.test(value)) throw new Error('invalid manifest identifier');
  return `"${value.replaceAll('"', '""')}"`;
}

function safeObject(value) {
  return value && typeof value === 'object' && !Array.isArray(value) && Object.getPrototypeOf(value) === Object.prototype;
}

function alias(value) {
  return typeof value === 'string' && /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/.test(value);
}

function parseManifest(raw) {
  const manifest = typeof raw === 'string' ? JSON.parse(raw) : raw;
  if (!safeObject(manifest) || manifest.format_version !== 1 || !Array.isArray(manifest.tables) || !Array.isArray(manifest.queries)) throw new Error('invalid manifest');
  const tableAliases = new Set();
  const queryAliases = new Set();
  for (const table of manifest.tables) {
    if (!safeObject(table) || !alias(table.alias) || tableAliases.has(table.alias)) throw new Error('invalid table policy');
    tableAliases.add(table.alias);
    for (const key of ['identity_columns', 'read_columns', 'insert_columns', 'update_columns', 'operations', 'filters', 'sorts']) {
      if (!Array.isArray(table[key])) throw new Error('invalid table policy');
    }
    quoteIdentifier(table.actual_table);
    for (const column of [...table.identity_columns, ...table.read_columns, ...table.insert_columns, ...table.update_columns, ...table.filters, ...table.sorts]) quoteIdentifier(column);
  }
  for (const query of manifest.queries) {
    if (!safeObject(query) || !alias(query.alias) || tableAliases.has(query.alias) || queryAliases.has(query.alias)) throw new Error('invalid query policy');
    queryAliases.add(query.alias);
  }
  return manifest;
}

function hex(bytes) {
  return [...new Uint8Array(bytes)].map(value => value.toString(16).padStart(2, '0')).join('');
}

async function digest(value) {
  return hex(await crypto.subtle.digest('SHA-256', textEncoder.encode(value)));
}

function constantTimeEqual(left, right) {
  if (typeof left !== 'string' || typeof right !== 'string') return false;
  let mismatch = left.length ^ right.length;
  const count = Math.max(left.length, right.length);
  for (let index = 0; index < count; index++) mismatch |= (left.charCodeAt(index % Math.max(1, left.length)) || 0) ^ (right.charCodeAt(index % Math.max(1, right.length)) || 0);
  return mismatch === 0;
}

async function authorize(request, expected) {
  if (typeof expected !== 'string' || !/^[a-f0-9]{64}$/.test(expected)) return false;
  const header = request.headers.get('authorization') || '';
  const match = /^Bearer ([A-Za-z0-9_-]+)$/.exec(header);
  if (!match || match[1].length > MAX_KEY_LENGTH) return false;
  return constantTimeEqual(await digest(match[1]), expected);
}

function operation(table, name) {
  return table.operations.includes(name);
}

function findTable(manifest, name) {
  return manifest.tables.find(table => table.alias === name);
}

function findQuery(manifest, name) {
  return manifest.queries.find(query => query.alias === name && query.enabled);
}

function publicRow(row, columns) {
  const out = Object.create(null);
  for (const column of columns) out[column] = row[column] ?? null;
  return out;
}

async function readBody(request, maximum) {
  const declared = Number(request.headers.get('content-length') || 0);
  if (declared > maximum) throw Object.assign(new Error('request body is too large'), { status: 413, code: 'BODY_TOO_LARGE' });
  const bytes = new Uint8Array(await request.arrayBuffer());
  if (bytes.length > maximum) throw Object.assign(new Error('request body is too large'), { status: 413, code: 'BODY_TOO_LARGE' });
  if (!bytes.length) return Object.create(null);
  let value;
  try { value = JSON.parse(new TextDecoder().decode(bytes)); } catch (_) { throw Object.assign(new Error('request body must be valid JSON'), { status: 400, code: 'INVALID_JSON' }); }
  if (!safeObject(value)) throw Object.assign(new Error('request body must be a JSON object'), { status: 400, code: 'INVALID_INPUT' });
  return value;
}

function validateValues(body, allowed, { requireOne = true } = {}) {
  const entries = Object.entries(body);
  if (requireOne && !entries.length) throw Object.assign(new Error('at least one field is required'), { status: 400, code: 'INVALID_INPUT' });
  if (entries.length > 100) throw Object.assign(new Error('too many fields'), { status: 400, code: 'INVALID_INPUT' });
  for (const [name, value] of entries) {
    if (!allowed.includes(name) || name === '__proto__' || name === 'constructor' || name === 'prototype') throw Object.assign(new Error(`field ${name} is not allowed`), { status: 403, code: 'FIELD_DENIED' });
    if (value !== null && !['string', 'number', 'boolean'].includes(typeof value)) throw Object.assign(new Error(`field ${name} must be scalar`), { status: 400, code: 'INVALID_INPUT' });
    if (typeof value === 'number' && !Number.isFinite(value)) throw Object.assign(new Error(`field ${name} must be finite`), { status: 400, code: 'INVALID_INPUT' });
    if (typeof value === 'string' && textEncoder.encode(value).length > 2_000_000) throw Object.assign(new Error(`field ${name} is too large`), { status: 413, code: 'VALUE_TOO_LARGE' });
  }
  return entries;
}

function identityFrom(url, table) {
  const values = [];
  for (const column of table.identity_columns) {
    const all = url.searchParams.getAll(column);
    if (all.length !== 1 || all[0] === '') throw Object.assign(new Error(`identity ${column} is required exactly once`), { status: 400, code: 'INVALID_IDENTITY' });
    values.push(all[0]);
  }
  return values;
}

async function checkSchema(db, table) {
  const quoted = quoteIdentifier(table.actual_table);
  const response = await db.prepare(`PRAGMA table_xinfo(${quoted})`).all();
  const actual = new Map((response.results || []).map(column => [column.name, column]));
  const required = new Set([...table.identity_columns, ...table.read_columns, ...table.insert_columns, ...table.update_columns, ...table.filters, ...table.sorts]);
  for (const name of required) if (!actual.has(name)) throw Object.assign(new Error('published policy no longer matches the D1 schema'), { status: 409, code: 'SCHEMA_CHANGED' });
  for (const name of table.identity_columns) if (!actual.get(name)?.pk) throw Object.assign(new Error('published identity no longer matches the D1 primary key'), { status: 409, code: 'SCHEMA_CHANGED' });
}

async function listRows(request, env, manifest, table, requestId) {
  if (!operation(table, 'read')) return failure('OPERATION_DENIED', 'read is not enabled for this table', 403, requestId);
  await checkSchema(env.DB, table);
  const url = new URL(request.url);
  const defaultLimit = manifest.limits?.default_page_size || 20;
  const maxLimit = Math.min(manifest.limits?.max_page_size || 100, 200);
  const limit = url.searchParams.has('limit') ? Number(url.searchParams.get('limit')) : defaultLimit;
  const offset = url.searchParams.has('offset') ? Number(url.searchParams.get('offset')) : 0;
  if (!Number.isInteger(limit) || limit < 1 || limit > maxLimit) return failure('INVALID_INPUT', `limit must be between 1 and ${maxLimit}`, 400, requestId);
  if (!Number.isInteger(offset) || offset < 0 || offset > 100_000) return failure('INVALID_INPUT', 'offset must be between 0 and 100000', 400, requestId);
  const allowedParams = new Set(['limit', 'offset', 'sort', 'direction']);
  let sql = `SELECT ${table.read_columns.map(quoteIdentifier).join(', ')} FROM ${quoteIdentifier(table.actual_table)}`;
  const predicates = [];
  const binds = [];
  for (const [name, value] of url.searchParams) {
    const match = /^filter\[([^\]]+)\]\[(eq|ne|lt|lte|gt|gte|contains|starts_with|is_null|is_not_null)\]$/.exec(name);
    if (!match) { if (!allowedParams.has(name)) return failure('INVALID_INPUT', `parameter ${name} is not allowed`, 400, requestId); continue; }
    const [, column, operator] = match;
    if (!table.filters.includes(column) || !table.read_columns.includes(column)) return failure('FIELD_DENIED', `filter ${column} is not allowed`, 403, requestId);
    if (predicates.length >= (manifest.limits?.max_filters || 8)) return failure('INVALID_INPUT', 'too many filters', 400, requestId);
    const quoted = quoteIdentifier(column);
    if (operator === 'is_null' || operator === 'is_not_null') predicates.push(`${quoted} IS ${operator === 'is_not_null' ? 'NOT ' : ''}NULL`);
    else {
      const operators = { eq: '=', ne: '<>', lt: '<', lte: '<=', gt: '>', gte: '>=' };
      if (operator === 'contains' || operator === 'starts_with') {
        const escaped = value.replaceAll('\\', '\\\\').replaceAll('%', '\\%').replaceAll('_', '\\_');
        binds.push(operator === 'contains' ? `%${escaped}%` : `${escaped}%`);
        predicates.push(`${quoted} LIKE ? ESCAPE '\\'`);
      } else { binds.push(value); predicates.push(`${quoted} ${operators[operator]} ?`); }
    }
  }
  if (predicates.length) sql += ` WHERE ${predicates.join(' AND ')}`;
  const sort = url.searchParams.get('sort');
  const direction = (url.searchParams.get('direction') || 'asc').toLowerCase();
  if (sort) {
    if (!table.sorts.includes(sort) || !table.read_columns.includes(sort)) return failure('FIELD_DENIED', `sort ${sort} is not allowed`, 403, requestId);
    if (!['asc', 'desc'].includes(direction)) return failure('INVALID_INPUT', 'direction must be asc or desc', 400, requestId);
    sql += ` ORDER BY ${quoteIdentifier(sort)} ${direction.toUpperCase()}`;
  } else if (table.identity_columns.length) sql += ` ORDER BY ${table.identity_columns.map(column => `${quoteIdentifier(column)} ASC`).join(', ')}`;
  sql += ' LIMIT ? OFFSET ?'; binds.push(limit + 1, offset);
  const response = await env.DB.prepare(sql).bind(...binds).all();
  const rows = (response.results || []).slice(0, limit).map(row => publicRow(row, table.read_columns));
  return json({ ok: true, data: rows, meta: { limit, has_more: (response.results || []).length > limit, next_cursor: rows.length ? String(offset + rows.length) : null } }, 200, requestId, manifest.limits?.max_result_bytes || 1048576);
}

async function getRow(request, env, table, requestId) {
  if (!operation(table, 'read')) return failure('OPERATION_DENIED', 'read is not enabled for this table', 403, requestId);
  await checkSchema(env.DB, table);
  const url = new URL(request.url); const values = identityFrom(url, table);
  const where = table.identity_columns.map(column => `${quoteIdentifier(column)} IS ?`).join(' AND ');
  const row = await env.DB.prepare(`SELECT ${table.read_columns.map(quoteIdentifier).join(', ')} FROM ${quoteIdentifier(table.actual_table)} WHERE ${where} LIMIT 1`).bind(...values).first();
  if (!row) return failure('NOT_FOUND', 'row not found', 404, requestId);
  return json({ ok: true, data: publicRow(row, table.read_columns) }, 200, requestId);
}

async function insertRow(request, env, manifest, table, requestId) {
  if (!operation(table, 'insert')) return failure('OPERATION_DENIED', 'insert is not enabled for this table', 403, requestId);
  await checkSchema(env.DB, table);
  const body = await readBody(request, manifest.limits?.max_body_bytes || 262144);
  const entries = validateValues(body, table.insert_columns);
  const sql = `INSERT INTO ${quoteIdentifier(table.actual_table)} (${entries.map(([name]) => quoteIdentifier(name)).join(', ')}) VALUES (${entries.map(() => '?').join(', ')})`;
  const response = await env.DB.prepare(sql).bind(...entries.map(([, value]) => value)).run();
  return json({ ok: true, data: { affected: Number(response.meta?.changes || 0) } }, 201, requestId);
}

async function updateRow(request, env, manifest, table, requestId) {
  if (!operation(table, 'update')) return failure('OPERATION_DENIED', 'update is not enabled for this table', 403, requestId);
  await checkSchema(env.DB, table);
  const url = new URL(request.url); const identity = identityFrom(url, table);
  const body = await readBody(request, manifest.limits?.max_body_bytes || 262144);
  const entries = validateValues(body, table.update_columns);
  if (entries.some(([name]) => table.identity_columns.includes(name))) return failure('FIELD_DENIED', 'primary-key edits are disabled', 403, requestId);
  const set = entries.map(([name]) => `${quoteIdentifier(name)} = ?`).join(', ');
  const where = table.identity_columns.map(column => `${quoteIdentifier(column)} IS ?`).join(' AND ');
  const response = await env.DB.prepare(`UPDATE ${quoteIdentifier(table.actual_table)} SET ${set} WHERE ${where}`).bind(...entries.map(([, value]) => value), ...identity).run();
  const affected = Number(response.meta?.changes || 0);
  if (!affected) return failure('NOT_FOUND', 'row not found or unchanged', 404, requestId);
  if (affected !== 1) return failure('CONFLICT', 'identity changed more than one row', 409, requestId);
  return json({ ok: true, data: { affected } }, 200, requestId);
}

async function deleteRow(request, env, table, requestId) {
  if (!operation(table, 'delete')) return failure('OPERATION_DENIED', 'delete is not enabled for this table', 403, requestId);
  await checkSchema(env.DB, table);
  const identity = identityFrom(new URL(request.url), table);
  const where = table.identity_columns.map(column => `${quoteIdentifier(column)} IS ?`).join(' AND ');
  const response = await env.DB.prepare(`DELETE FROM ${quoteIdentifier(table.actual_table)} WHERE ${where}`).bind(...identity).run();
  const affected = Number(response.meta?.changes || 0);
  if (!affected) return failure('NOT_FOUND', 'row not found', 404, requestId);
  if (affected !== 1) return failure('CONFLICT', 'identity changed more than one row', 409, requestId);
  return json({ ok: true, data: { affected } }, 200, requestId);
}

function parameterValue(parameter, supplied) {
  let value = supplied[parameter.name];
  if (value === undefined) value = parameter.default_value;
  if (value === undefined && parameter.required) throw Object.assign(new Error(`parameter ${parameter.name} is required`), { status: 400, code: 'INVALID_PARAMETER' });
  if (value === undefined) return null;
  if (parameter.value_type === 'text') {
    if (typeof value !== 'string' || (parameter.max_length && value.length > parameter.max_length)) throw Object.assign(new Error(`parameter ${parameter.name} must be text`), { status: 400, code: 'INVALID_PARAMETER' });
  } else if (parameter.value_type === 'integer') {
    if (!Number.isSafeInteger(value)) throw Object.assign(new Error(`parameter ${parameter.name} must be a safe integer`), { status: 400, code: 'INVALID_PARAMETER' });
  } else if (parameter.value_type === 'real') {
    if (typeof value !== 'number' || !Number.isFinite(value)) throw Object.assign(new Error(`parameter ${parameter.name} must be finite`), { status: 400, code: 'INVALID_PARAMETER' });
  } else if (parameter.value_type === 'boolean') {
    if (typeof value !== 'boolean') throw Object.assign(new Error(`parameter ${parameter.name} must be boolean`), { status: 400, code: 'INVALID_PARAMETER' });
    value = value ? 1 : 0;
  } else if (parameter.value_type !== 'null') throw Object.assign(new Error('published parameter type is unsupported'), { status: 503, code: 'POLICY_INVALID' });
  return value;
}

async function publishedQuery(request, env, manifest, query, requestId) {
  if (request.method === 'GET' && !query.allow_get) return failure('METHOD_NOT_ALLOWED', 'GET is not enabled for this published query', 405, requestId);
  if (query.dependencies?.length) {
    const placeholders = query.dependencies.map(() => '?').join(', ');
    const found = await env.DB.prepare(`SELECT name FROM sqlite_schema WHERE name IN (${placeholders})`).bind(...query.dependencies).all();
    const names = new Set((found.results || []).map(value => value.name));
    if (query.dependencies.some(name => !names.has(name))) return failure('SCHEMA_CHANGED', 'published query dependency no longer exists', 409, requestId);
  }
  const body = request.method === 'POST' ? await readBody(request, manifest.limits?.max_body_bytes || 262144) : Object.fromEntries(new URL(request.url).searchParams);
  const params = safeObject(body.params) ? body.params : body;
  for (const name of Object.keys(params)) if (!query.parameters.some(parameter => parameter.name === name)) return failure('INVALID_PARAMETER', `parameter ${name} is not declared`, 400, requestId);
  const values = [...query.parameters].sort((a, b) => a.position - b.position).map(parameter => parameterValue(parameter, params));
  const response = await env.DB.prepare(query.statement).bind(...values).all();
  const rows = (response.results || []).slice(0, query.limit).map(row => publicRow(row, query.output_columns));
  return json({ ok: true, data: rows, meta: { limit: query.limit, has_more: (response.results || []).length > query.limit, next_cursor: null } }, 200, requestId, manifest.limits?.max_result_bytes || 1048576);
}

export async function handleRequest(request, env) {
  const requestId = crypto.randomUUID();
  try {
    if (request.method === 'OPTIONS') return failure('METHOD_NOT_ALLOWED', 'CORS is disabled; call this API from a trusted backend', 405, requestId);
    if (!env?.DB) return failure('CONFIGURATION_ERROR', 'database binding is unavailable', 503, requestId);
    if (!await authorize(request, env.GATEWAY_KEY_DIGEST)) return failure('UNAUTHORIZED', 'missing or invalid API key', 401, requestId);
    let manifest;
    try { manifest = parseManifest(env.GATEWAY_MANIFEST); } catch (_) { return failure('POLICY_INVALID', 'gateway policy is unavailable', 503, requestId); }
    if (manifest.disabled) return failure('GATEWAY_DISABLED', 'gateway is disabled', 503, requestId);
    const url = new URL(request.url);
    if (url.protocol !== 'https:' && !['localhost', '127.0.0.1'].includes(url.hostname)) return failure('HTTPS_REQUIRED', 'HTTPS is required', 400, requestId);
    const segments = url.pathname.split('/').filter(Boolean).map(segment => { try { return decodeURIComponent(segment); } catch (_) { throw Object.assign(new Error('malformed path'), { status: 400, code: 'INVALID_PATH' }); } });
    if (segments.some(segment => !alias(segment))) return failure('NOT_FOUND', 'route not found', 404, requestId);
    if (segments.length === 2 && segments[0] === 'v1' && segments[1] === 'health' && request.method === 'GET') {
      const row = await env.DB.prepare('SELECT 1 AS ok').first();
      return json({ ok: true, data: { status: row?.ok === 1 ? 'ready' : 'unavailable', template_version: manifest.template_version } }, 200, requestId);
    }
    if (segments[0] !== 'v1') return failure('NOT_FOUND', 'route not found', 404, requestId);
    if (segments[1] === 'tables' && (segments.length === 3 || (segments.length === 4 && segments[3] === 'row'))) {
      const table = findTable(manifest, segments[2]);
      if (!table) return failure('NOT_FOUND', 'route not found', 404, requestId);
      if (segments.length === 3 && request.method === 'GET') return await listRows(request, env, manifest, table, requestId);
      if (segments.length === 3 && request.method === 'POST') return await insertRow(request, env, manifest, table, requestId);
      if (segments.length === 4 && request.method === 'GET') return await getRow(request, env, table, requestId);
      if (segments.length === 4 && request.method === 'PATCH') return await updateRow(request, env, manifest, table, requestId);
      if (segments.length === 4 && request.method === 'DELETE') return await deleteRow(request, env, table, requestId);
      return failure('METHOD_NOT_ALLOWED', 'method is not enabled for this route', 405, requestId);
    }
    if (segments[1] === 'queries' && segments.length === 3 && ['GET', 'POST'].includes(request.method)) {
      const query = findQuery(manifest, segments[2]);
      if (!query) return failure('NOT_FOUND', 'route not found', 404, requestId);
      return await publishedQuery(request, env, manifest, query, requestId);
    }
    return failure('NOT_FOUND', 'route not found', 404, requestId);
  } catch (error) {
    const status = Number(error?.status || 500);
    const code = error?.code || (status === 500 ? 'INTERNAL_ERROR' : 'INVALID_INPUT');
    const message = status >= 500 && code !== 'SCHEMA_CHANGED' ? 'gateway request failed' : String(error?.message || 'request failed');
    return failure(code, message, status, requestId);
  }
}

export default { fetch: handleRequest };
