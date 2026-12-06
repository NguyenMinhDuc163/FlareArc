import { test as base, expect, type Page, type Locator, type Request } from '@playwright/test';
import { mkdir, writeFile } from 'node:fs/promises';
import { dirname } from 'node:path';

export { expect };
type Network = { pending: Set<Request>; failures: { path: string; status: number }[] };
const networks = new WeakMap<Page, Network>();
export const test = base.extend<{ authenticated: void; observed: void }>({
  observed: [async ({ page }, use) => {
    const state: Network = { pending: new Set(), failures: [] };
    networks.set(page, state);
    const ownApi = (request: Request) => {
      const url = new URL(request.url());
      return url.origin === new URL(process.env.E2E_BASE_URL || 'http://127.0.0.1:3334').origin && url.pathname.startsWith('/api/');
    };
    page.on('request', request => { if (ownApi(request)) state.pending.add(request); });
    page.on('requestfinished', request => state.pending.delete(request));
    page.on('requestfailed', request => state.pending.delete(request));
    page.on('response', response => {
      if (ownApi(response.request()) && response.status() >= 400) {
        state.failures.push({ path: new URL(response.url()).pathname.replace(/\d{12,}$/, ''), status: response.status() });
      }
    });
    await use();
  }, { auto: true }],
  authenticated: async ({ page, context }, use) => {
    test.skip(!process.env.E2E_BASE_URL, 'BLOCKED: E2E_BASE_URL chưa được cấu hình.');
    await context.addCookies([{ name: 'flarearc_lang', value: 'en', url: new URL(process.env.E2E_BASE_URL!).origin }]);
    await page.goto('/settings');
    await expect.poll(async () => {
      if (/\/login(?:[?#]|$)/.test(page.url())) return 'login';
      return await page.locator('#acct-select').isVisible() ? 'ready' : 'loading';
    }).not.toBe('loading');
    test.skip(/\/login(?:[?#]|$)/.test(page.url()), 'BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn.');
    await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
    const account = process.env.E2E_ACCOUNT_ID;
    if (account) {
      await page.evaluate(id => localStorage.setItem('flarearc.account', id), account);
      await page.locator('#acct-select').selectOption(account);
      await expect(page.locator('#acct-select')).toHaveValue(account);
    }
    await use();
    if (test.info().status !== 'skipped' && !page.isClosed() && await page.locator('#acct-select').isVisible() && !networks.get(page)?.failures.some(item => item.status === 401)) {
      const state = await context.storageState();
      const origin = new URL(process.env.E2E_BASE_URL!).origin;
      const host = new URL(origin).hostname;
      state.cookies = state.cookies.filter(cookie => { const domain = cookie.domain.replace(/^\./, ''); return host === domain || host.endsWith(`.${domain}`); });
      state.origins = state.origins.filter(entry => entry.origin === origin);
      const output = process.env.E2E_AUTH_STATE || 'playwright/.auth/user.json';
      await mkdir(dirname(output), { recursive: true, mode: 0o700 });
      await writeFile(output, JSON.stringify(state), { mode: 0o600 });
    }
  },
});

test.beforeEach(async ({ page }) => {
  test.skip(!process.env.E2E_BASE_URL, 'BLOCKED: E2E_BASE_URL chưa được cấu hình.');
  const errors: string[] = [];
  page.on('pageerror', error => errors.push(error.name + ': ' + error.message));
  (page as Page & { e2eErrors?: string[] }).e2eErrors = errors;
});

test.afterEach(async ({ page }, info) => {
  if (info.status !== 'passed') return;
  const errors = (page as Page & { e2eErrors?: string[] }).e2eErrors || [];
  expect(errors, 'Không có lỗi JS/WASM chưa được xử lý').toEqual([]);
});

export async function settled(page: Page) {
  await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
  const network = networks.get(page);
  if (network) await expect.poll(() => network.pending.size, { message: 'API đọc dữ liệu hoàn tất trong 30 giây', timeout: 30_000 }).toBe(0);
  await expect(page.locator('.sk-rows:visible, .ws-loading:visible')).toHaveCount(0, { timeout: 30_000 });
  const errors = page.locator('#main .state--bad:visible, .ws-note.bad:visible');
  if (await errors.count()) {
    const text = await errors.first().innerText();
    test.info().annotations.push({ type: 'coverage', description: `Module state: ${text}` });
    test.skip(/permission|forbidden|unauthori[sz]ed|scope|not enabled|not available|activate|billing|403|401|quota|rate.limit/i.test(text),
      'BLOCKED: provider/permission/product setup; xem lỗi module trên UI.');
    throw new Error('Module hiển thị lỗi. Xem trace/screenshot local để đọc chi tiết.');
  }
  if (network?.failures.length) {
    const summary = network.failures.map(item => `${item.path}: HTTP ${item.status}`).join('; ');
    test.skip(network.failures.some(item => [401, 403, 429].includes(item.status)), `BLOCKED: API từ chối phiên/quyền/quota. ${summary}`);
    throw new Error(`API đọc dữ liệu trả lỗi: ${summary}`);
  }
}

export function resetFailures(page: Page) {
  const network = networks.get(page);
  if (network) network.failures.length = 0;
}

export async function openModule(page: Page, route: string, waitForData = true) {
  resetFailures(page);
  // Settings link lives in rail__foot, all others in .nav
  await page.locator(`.rail a[href="${route}"]`).first().click();
  await expect(page).toHaveURL(url => url.pathname === route);
  await expect(page.locator('#main h1').first()).toBeVisible();
  if (waitForData) await settled(page);
}

export function field(scope: Page | Locator, label: string) {
  const root = 'page' in scope ? scope.page() : scope;
  return scope.locator('.field').filter({ has: root.getByText(label, { exact: true }) }).locator('input:not([type="hidden"]), textarea, select').first();
}

export async function zone(page: Page) {
  const picker = page.locator('select').filter({ has: page.locator('option[value="' + (process.env.E2E_ZONE_ID || '__none__') + '"]') });
  if (process.env.E2E_ZONE_ID) await picker.first().selectOption(process.env.E2E_ZONE_ID);
}

export function mutations(...required: string[]) {
  test.skip(process.env.E2E_ALLOW_MUTATIONS !== 'true', 'BLOCKED: chưa cho phép mutation trên tài nguyên thử.');
  for (const key of ['E2E_ACCOUNT_ID', ...required]) test.skip(!process.env[key], `BLOCKED: thiếu ${key} xác định phạm vi tài nguyên thử.`);
}

export function resourceName(prefix = 'fa-e2e') {
  return `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
}
