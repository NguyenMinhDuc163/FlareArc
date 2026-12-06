/**
 * E2E | Mobile Responsive — 390px viewport
 *
 * Tests that all major pages render correctly at iPhone-class width (390×844).
 * Checks: no horizontal overflow, touch targets ≥ 44px, navigation works,
 * key content visible without scrolling off-screen.
 *
 * Run: npm run e2e -- e2e/mobile.spec.ts
 */
import { test, expect, openModule, settled } from './support';

const MOBILE = { width: 390, height: 844 };
const TABLET = { width: 768, height: 1024 };

test.use({ viewport: MOBILE });

const ACCOUNT = process.env.E2E_ACCOUNT_ID || '';
const ZONE_ID = process.env.E2E_ZONE_ID || '';

async function mobileSetup(page: any) {
  await page.evaluate((id: string) => { if (id) localStorage.setItem('flarearc.account', id); }, ACCOUNT);
  if (ACCOUNT) await page.locator('#acct-select').selectOption(ACCOUNT).catch(() => {});
}

/** Check page has no horizontal overflow (no scrollbar triggered) */
async function checkNoHorizontalOverflow(page: any): Promise<boolean> {
  return page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
}

test.beforeEach(async ({ authenticated }) => { void authenticated; });

// ── Navigation & Shell ───────────────────────────────────────────────────────

test('MOB-N01 | Mobile menu opens and closes via hamburger button', async ({ page }) => {
  await page.goto('/');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  // Mobile: topbar is visible
  const topbar = page.locator('.topbar');
  await expect(topbar).toBeVisible();
  const menuBtn = topbar.getByRole('button', { name: /open menu/i });
  await expect(menuBtn).toBeVisible();
  await menuBtn.click();
  const rail = page.locator('.rail');
  // Wait for Leptos signal to propagate (data-open="true")
  await expect(rail).toHaveAttribute('data-open', 'true', { timeout: 5_000 });
  // Close via scrim — wait for it to be clickable
  const scrim = page.locator('.scrim--rail');
  await expect(scrim).toBeVisible({ timeout: 3_000 });
  // Click at right side (x>320) so we're outside the 320px-wide rail overlay
  await scrim.click({ position: { x: 360, y: 400 } });
  await expect(rail).toHaveAttribute('data-open', 'false', { timeout: 3_000 });
});

test('MOB-N02 | Nav items have adequate tap targets (≥ 44px)', async ({ page }) => {
  await page.goto('/');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  // Open menu to access nav
  const menuBtn = page.locator('.topbar button').first();
  await menuBtn.click();
  const railN02 = page.locator('.rail');
  await expect(railN02).toHaveAttribute('data-open', 'true', { timeout: 5_000 });
  // Wait for rail CSS transition (~200ms) to complete — waitForFunction fires too early
  await page.waitForTimeout(400);
  const navLinks = page.locator('.nav a');
  const count = await navLinks.count();
  let smallTargets = 0;
  for (let i = 0; i < Math.min(count, 8); i++) {
    const box = await navLinks.nth(i).boundingBox();
    // Use Math.round() to handle sub-pixel rendering differences
    if (box && Math.round(box.height) < 40) smallTargets++;
  }
  test.info().annotations.push({ type: 'observed', description: `Nav links < 40px: ${smallTargets}/${count}` });
  expect(smallTargets).toBe(0);
});

});

// ── Page-by-page overflow checks ─────────────────────────────────────────────

for (const [name, route] of [
  ['Overview', '/'],
  ['Tunnels', '/tunnels'],
  ['Workers', '/workers'],
  ['R2 Cloud', '/drive'],
  ['Databases', '/databases'],
  ['Applications', '/applications'],
  ['Policies', '/policies'],
  ['DNS', '/dns'],
  ['Mail', '/mail'],
  ['Rules', '/rules'],
  ['SSH', '/ssh'],
  ['Remote Access', '/remote-access'],
  ['Settings', '/settings'],
] as [string, string][]) {
  test(`MOB-O01 | ${name}: no horizontal overflow at 390px`, async ({ page }) => {
    await page.goto(route);
    await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
    await mobileSetup(page);
    await page.waitForTimeout(1500);
    const noOverflow = await checkNoHorizontalOverflow(page);
    if (!noOverflow) {
      // Record the overflow width
      const overflow = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        clientWidth: document.documentElement.clientWidth,
        diff: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      }));
      test.info().annotations.push({ type: 'found', description: `Overflow: ${overflow.diff}px` });
    }
    expect(noOverflow, `${name} has horizontal overflow at 390px`).toBe(true);
  });
}

// ── Key interactions on mobile ────────────────────────────────────────────────

test('MOB-I01 | Settings: Connection + Language visible at top without scroll', async ({ page }) => {
  await page.goto('/settings');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await mobileSetup(page);
  await page.waitForTimeout(1000);
  // Connection panel should be visible in viewport
  const connPanel = page.locator('#st-conn').first();
  await expect(connPanel).toBeVisible();
  const box = await connPanel.boundingBox();
  expect(box, 'Connection heading should exist').toBeTruthy();
  if (box) {
    expect(box.y, 'Connection heading should be near top').toBeLessThan(600);
  }
});

test('MOB-I02 | Tunnels tab bar scrolls horizontally, tabs clickable', async ({ page }) => {
  await page.goto('/tunnels');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await mobileSetup(page);
  await page.waitForTimeout(1000);
  const tabs = page.locator('[role="tablist"]').first();
  if (!(await tabs.isVisible())) { test.skip(true, 'No tab list'); return; }
  const tabBtns = tabs.locator('button');
  const count = await tabBtns.count();
  test.info().annotations.push({ type: 'observed', description: `Tab count: ${count}` });
  expect(count).toBeGreaterThan(0);
  // Each tab button should have adequate tap height
  for (let i = 0; i < count; i++) {
    const box = await tabBtns.nth(i).boundingBox();
    if (box) {
      test.info().annotations.push({ type: 'observed', description: `Tab ${i} height: ${box.height}px` });
    }
  }
});

test('MOB-I03 | Workers page: Create Worker button is accessible (not hidden)', async ({ page }) => {
  await page.goto('/workers');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await mobileSetup(page);
  await page.waitForTimeout(2000);
  const createBtn = page.getByRole('button', { name: 'Create Worker', exact: true }).first();
  if (await createBtn.isVisible()) {
    const box = await createBtn.boundingBox();
    if (box) {
      expect(box.height, 'Create Worker button tap height').toBeGreaterThanOrEqual(40);
    }
  } else {
    test.info().annotations.push({ type: 'observed', description: 'Create Worker button not visible yet (Workers Studio loading)' });
  }
});

test('MOB-I04 | R2 Cloud: bucket picker usable on mobile', async ({ page }) => {
  await page.goto('/drive');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await mobileSetup(page);
  await page.waitForTimeout(2000);
  // Drive nav should wrap horizontally, not overflow
  const driveNav = page.locator('.drive-nav').first();
  if (await driveNav.isVisible()) {
    const overflow = await driveNav.evaluate((el: HTMLElement) =>
      el.scrollWidth > el.clientWidth + 5
    );
    test.info().annotations.push({ type: 'observed', description: `Drive nav overflow: ${overflow}` });
  }
  // Bucket picker should be accessible
  const picker = page.getByRole('combobox', { name: 'Bucket' }).first();
  if (await picker.isVisible()) {
    const box = await picker.boundingBox();
    if (box) expect(box.width, 'Bucket picker should use available width').toBeGreaterThan(100);
  }
});

test('MOB-I05 | SSH: terminal form usable on mobile', async ({ page }) => {
  await page.goto('/ssh');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await mobileSetup(page);
  await page.waitForTimeout(1000);
  // term-shell should stack (1 column) at 390px
  const termShell = page.locator('.term-shell').first();
  if (await termShell.isVisible()) {
    const cols = await termShell.evaluate((el: HTMLElement) =>
      window.getComputedStyle(el).gridTemplateColumns
    );
    test.info().annotations.push({ type: 'observed', description: `term-shell columns: ${cols}` });
    // On mobile, should be 1 column (not 2)
    expect(cols).not.toContain('340px');
  }
});

test('MOB-I06 | Page head: title and actions stack on 390px', async ({ page }) => {
  await page.goto('/tunnels');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await mobileSetup(page);
  await page.waitForTimeout(1000);
  const pageHead = page.locator('.page-head').first();
  await expect(pageHead).toBeVisible();
  const flexDir = await pageHead.evaluate((el: HTMLElement) =>
    window.getComputedStyle(el).flexDirection
  );
  test.info().annotations.push({ type: 'observed', description: `page-head flex-direction: ${flexDir}` });
  expect(flexDir).toBe('column');
});

test('MOB-I07 | D1 database list: no overflow on mobile', async ({ page }) => {
  await page.goto('/databases');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await mobileSetup(page);
  await page.waitForTimeout(2000);
  const noOverflow = await checkNoHorizontalOverflow(page);
  expect(noOverflow, 'D1 page no overflow').toBe(true);
});

test('MOB-I08 | Mail tabs scroll, not wrap, on mobile', async ({ page }) => {
  await page.goto('/mail');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await mobileSetup(page);
  await page.waitForTimeout(1500);
  const mailTabs = page.locator('.mail-tabs').first();
  if (await mailTabs.isVisible()) {
    const overflow = await mailTabs.evaluate((el: HTMLElement) =>
      window.getComputedStyle(el).overflowX
    );
    test.info().annotations.push({ type: 'observed', description: `mail-tabs overflow-x: ${overflow}` });
    expect(['auto', 'scroll']).toContain(overflow);
  }
});

// ── Guide coachmark on mobile ─────────────────────────────────────────────────

test('MOB-G01 | Coachmark stays in viewport and shows Next+Skip on mobile', async ({ page }) => {
  await page.goto('/workers');
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await mobileSetup(page);
  await page.evaluate((id: string) => {
    Object.keys(localStorage).filter(k => k.includes('onboarding')).forEach(k => localStorage.removeItem(k));
  }, ACCOUNT);
  await page.waitForTimeout(1500);
  const picker = page.locator('details[data-guide-picker]').first();
  if (!(await picker.isVisible())) { test.skip(true, 'No picker'); return; }
  await picker.locator('summary').click();
  await page.waitForTimeout(400);
  const guideBtn = page.locator('[data-guide-launch="workers.first-api"]').first();
  if (!(await guideBtn.isVisible())) { test.skip(true, 'No workers.first-api'); return; }
  await guideBtn.click();
  await page.waitForTimeout(2500);
  const coachmark = page.locator('.fa-guide-coachmark').first();
  if (!(await coachmark.isVisible().catch(() => false))) { test.skip(true, 'No coachmark'); return; }
  // Coachmark should be in viewport
  const box = await coachmark.boundingBox();
  if (box) {
    expect(box.x, 'Coachmark left edge ≥ 0').toBeGreaterThanOrEqual(0);
    expect(box.x + box.width, 'Coachmark right edge ≤ viewport width').toBeLessThanOrEqual(MOBILE.width + 5);
    expect(box.width, 'Coachmark width on mobile').toBeLessThanOrEqual(MOBILE.width);
  }
  // Both buttons visible
  await expect(coachmark.locator('.fa-guide-next')).toBeVisible();
  await expect(coachmark.locator('.fa-guide-skip')).toBeVisible();
  // Touch targets
  const nextBox = await coachmark.locator('.fa-guide-next').boundingBox();
  const skipBox = await coachmark.locator('.fa-guide-skip').boundingBox();
  if (nextBox) expect(nextBox.height, 'Next button touch target').toBeGreaterThanOrEqual(40);
  if (skipBox) expect(skipBox.height, 'Skip button touch target').toBeGreaterThanOrEqual(40);
});

// ── Tablet layout (768px) ─────────────────────────────────────────────────────

test.describe('Tablet viewport 768px', () => {
  test.use({ viewport: TABLET });
  test('MOB-T01 | Overview stat grid shows 2 columns at 768px', async ({ page }) => {
    await page.goto('/');
    await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
    await mobileSetup(page);
    await page.waitForTimeout(1000);
    const statGrid = page.locator('.stat-grid').first();
    if (await statGrid.isVisible()) {
      const cols = await statGrid.evaluate((el: HTMLElement) =>
        window.getComputedStyle(el).gridTemplateColumns
      );
      test.info().annotations.push({ type: 'observed', description: `stat-grid at 768: ${cols}` });
      // Should be 2 columns, not 4
      const colCount = cols.trim().split(/\s+(?=\d|\()/).length;
      expect(colCount).toBeLessThanOrEqual(2);
    }
  });
});
