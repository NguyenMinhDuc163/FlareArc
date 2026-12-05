import { chromium } from '@playwright/test';
import { mkdir } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { spawn } from 'node:child_process';
import { setTimeout as delay } from 'node:timers/promises';

const target = process.env.E2E_BASE_URL;
if (!target) throw new Error('Set E2E_BASE_URL to the instance to test.');
const origin = new URL(target).origin;
const access = process.env.E2E_LOGIN_ACCESS || '';
if (access && !['r2', 'mail', 'workers'].includes(access)) throw new Error('Invalid E2E_LOGIN_ACCESS.');
const loginUrl = access ? `${origin}/auth/login?access=${access}` : `${origin}/login`;
const output = resolve(process.env.E2E_AUTH_STATE || 'playwright/.auth/user.json');
if (!access) {
  let check;
  try {
    check = await chromium.launch({ headless: true });
    const context = await check.newContext({ storageState: output });
    const page = await context.newPage();
    await page.goto(`${origin}/settings`, { timeout: 30_000 });
    await page.locator('#acct-select').waitFor({ state: 'visible', timeout: 15_000 });
    console.log('Saved FlareArc session is valid; reusing it.');
    await check.close();
    process.exit(0);
  } catch {
    console.log('No usable saved session; opening the dedicated login browser.');
  } finally {
    if (check) await check.close();
  }
}
const profile = resolve('playwright/.auth/manual-profile');
await mkdir(profile, { recursive: true, mode: 0o700 });
const executablePath = process.env.E2E_BROWSER_EXECUTABLE || chromium.executablePath();
const port = Number(process.env.E2E_LOGIN_PORT || '9337');
if (!Number.isInteger(port) || port < 1024 || port > 65535) throw new Error('Invalid E2E_LOGIN_PORT.');
const manual = spawn(executablePath, [`--user-data-dir=${profile}`, '--no-first-run', '--no-default-browser-check', '--remote-debugging-address=127.0.0.1', `--remote-debugging-port=${port}`, loginUrl], { stdio: 'ignore' });
manual.on('error', error => { console.error(error.message); process.exitCode = 1; });
console.log('Log in manually and leave this dedicated browser open until auth state has been saved.');
let browser;
try {
  for (let attempt = 0; attempt < 60; attempt++) {
    try { browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`); break; }
    catch { if (manual.exitCode !== null) throw new Error('Manual browser exited.'); await delay(500); }
  }
  if (!browser) throw new Error('Could not connect to the dedicated local browser.');
  const context = browser.contexts()[0];
  const page = context.pages().find(page => page.url().startsWith(origin)) || await context.newPage();
  if (!page.url().startsWith(origin)) await page.goto(origin);
  await page.locator('#acct-select').waitFor({ state: 'visible', timeout: 600_000 });
  const state = await context.storageState();
  const hostname = new URL(origin).hostname;
  state.cookies = state.cookies.filter(cookie => {
    const domain = cookie.domain.replace(/^\./, '');
    return hostname === domain || hostname.endsWith(`.${domain}`);
  });
  state.origins = state.origins.filter(entry => entry.origin === origin);
  await mkdir(dirname(output), { recursive: true, mode: 0o700 });
  const { writeFile } = await import('node:fs/promises');
  await writeFile(output, JSON.stringify(state), { mode: 0o600 });
  console.log('FlareArc-only auth state saved locally. No Google/Cloudflare Dashboard cookies were exported.');
} finally {
  if (browser) await browser.close();
  if (manual.exitCode === null) manual.kill('SIGTERM');
}
