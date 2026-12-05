import { test, expect } from './support';

test.use({ storageState: { cookies: [], origins: [] } });

test('PUBLIC-01 | Login: tải trang và đổi ngôn ngữ bằng browser', async ({ page, context }) => {
  await context.addCookies([{ name: 'flarearc_lang', value: 'en', url: new URL(process.env.E2E_BASE_URL!).origin }]);
  const response = await page.goto('/login');
  expect(response?.status()).toBe(200);
  await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
  await expect(page.locator('h1')).toBeVisible();
  await expect(page.locator('a[href="/auth/login"]').first()).toBeVisible();
  await page.getByRole('button', { name: 'Tiếng Việt', exact: true }).click();
  await expect(page.locator('html')).toHaveAttribute('lang', 'vi');
  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
  await expect(page.locator('html')).toHaveAttribute('lang', 'vi');
  await page.getByRole('button', { name: 'English', exact: true }).click();
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
});

test('PUBLIC-02 | Chưa login: màn hình bảo vệ quay về Login', async ({ page }) => {
  await page.goto('/settings');
  await expect(page).toHaveURL(/\/login(?:\?|$)/);
  await expect(page.locator('a[href="/auth/login"]').first()).toBeVisible();
});
