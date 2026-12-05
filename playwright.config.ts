import { defineConfig, devices } from '@playwright/test';
import { existsSync } from 'node:fs';

const state = process.env.E2E_AUTH_STATE || 'playwright/.auth/user.json';
if (process.env.E2E_BASE_URL) {
  const url = new URL(process.env.E2E_BASE_URL);
  if (!['http:', 'https:'].includes(url.protocol)) throw new Error('Invalid E2E_BASE_URL.');
}

export default defineConfig({
  testDir: './e2e',
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 60_000,
  expect: { timeout: 15_000 },
  outputDir: process.env.E2E_RESULTS_DIR || 'test-results',
  reporter: [['list'], ['./e2e/report.ts'], ['html', { open: 'never' }]],
  use: {
    baseURL: process.env.E2E_BASE_URL || 'http://127.0.0.1:3334',
    storageState: existsSync(state) ? state : undefined,
    locale: 'en-US',
    viewport: { width: 1440, height: 1000 },
    actionTimeout: 15_000,
    navigationTimeout: 30_000,
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
    video: 'off',
    acceptDownloads: true,
  },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'], viewport: { width: 1440, height: 1000 } } }],
});
