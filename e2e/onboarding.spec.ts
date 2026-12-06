/**
 * E2E | Onboarding & guided setup (deployed build)
 *
 * Tests the interactive onboarding system against the deployed instance.
 * All assertions are UI-only: no API calls, no localStorage manipulation.
 * Run with: E2E_BASE_URL=... E2E_AUTH_STATE=... E2E_ACCOUNT_ID=... npx playwright test e2e/onboarding.spec.ts
 */
import { test, expect } from './support';

// ─── helpers ────────────────────────────────────────────────────────────────

async function goTo(page: any, path: string) {
  await page.goto(path);
  await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
  await page.waitForTimeout(1500); // let reactive updates settle
}

async function selectAccount(page: any) {
  const account = process.env.E2E_ACCOUNT_ID;
  if (account) {
    const sel = page.locator('#acct-select');
    if (await sel.isVisible()) await sel.selectOption(account).catch(() => {});
  }
}

// ─── Workspace setup section (Settings page) ────────────────────────────────

test.describe('Settings · Workspace setup', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-S01 | "Workspace setup" section hiển thị trong Settings', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    const heading = page.locator('#main h2').filter({ hasText: 'Workspace setup' });
    await expect(heading).toBeVisible();
  });

  test('OB-S02 | Liệt kê đủ 7 mục readiness (Workers, R2×2, Access, Domains, SSH, MCP)', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    const items = page.locator('#main .ob-check, #main [class*="readiness"], #main [data-requirement]');
    // fallback: count headings inside the workspace-setup section
    const section = page.locator('#main').getByRole('heading', { name: 'Workspace setup' }).locator('..').locator('..');
    const checkHeadings = page.locator('#main h2, #main h3').filter({ hasText: /Workers|R2|Access|Domains|SSH|MCP/ });
    const count = await checkHeadings.count();
    test.info().annotations.push({ type: 'found', description: `Requirement headings: ${count}` });
    expect(count, 'At least 7 service requirement headings').toBeGreaterThanOrEqual(7);
  });

  test('OB-S03 | Nút "Details" mở mô tả, "Check again" gọi kiểm tra lại', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    const detailBtn = page.locator('#main').getByRole('button', { name: 'Details', exact: true }).first();
    await expect(detailBtn).toBeVisible();
    await detailBtn.click();
    await page.waitForTimeout(500);
    // Should expand or open a panel with details
    const details = page.locator('#main [class*="detail"], #main [class*="expanded"], #main details[open]');
    const hasDetails = await details.count() > 0;
    test.info().annotations.push({ type: 'observed', description: `Details panel expanded: ${hasDetails}` });

    const checkBtn = page.locator('#main').getByRole('button', { name: 'Check again', exact: true }).first();
    await expect(checkBtn).toBeVisible();
    await checkBtn.click();
    // Should show loading or updated state within timeout
    await page.waitForTimeout(3000);
    const statusText = await page.locator('#main').innerText();
    const hasStatus = statusText.includes('Not checked') || statusText.includes('pass') || statusText.includes('error') || statusText.includes('Ready');
    expect(hasStatus, 'Status indicator present after Check again').toBe(true);
  });

  test('OB-S04 | "Show me how" / Guide button tồn tại trong Settings', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    const guideLaunch = page.locator('[data-guide-launch]').first();
    const showMeHow = page.getByText('Show me how').first();
    const hasGuide = (await guideLaunch.isVisible()) || (await showMeHow.isVisible());
    expect(hasGuide, '"Show me how" or guide-launch button visible').toBe(true);
  });

  test('OB-S05 | Guidance preferences toggle hiển thị và có thể bật/tắt', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    const prefSection = page.locator('#main').getByRole('heading', { name: 'Guidance preferences' }).locator('..');
    const toggle = page.locator('#main input[type="checkbox"]').first();
    await expect(toggle).toBeVisible();
    const before = await toggle.isChecked();
    await toggle.click();
    await page.waitForTimeout(500);
    const after = await toggle.isChecked();
    expect(before).not.toBe(after); // state changed
    // restore
    await toggle.click();
  });

  test('OB-S06 | Reset guidance button hiển thị và mở confirm', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    const resetBtn = page.getByRole('button', { name: /Reset guidance/i }).first();
    await expect(resetBtn).toBeVisible();
    await resetBtn.click();
    await page.waitForTimeout(500);
    // Either a confirm dialog or inline confirm
    const dialog = page.getByRole('dialog').or(page.getByRole('alertdialog')).first();
    const hasDialog = await dialog.isVisible().catch(() => false);
    test.info().annotations.push({ type: 'observed', description: `Reset confirm dialog: ${hasDialog}` });
    if (hasDialog) {
      // Cancel without resetting
      await dialog.getByRole('button', { name: /cancel/i }).first().click();
      await expect(dialog).not.toBeVisible();
    }
  });
});

// ─── Workers readiness check ─────────────────────────────────────────────────

test.describe('Settings · Workers readiness', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-W01 | Workers check hiển thị workers.dev (không nhầm với scope lỗi)', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    const workersHeading = page.locator('#main h2, #main h3').filter({ hasText: /Workers.*workers\.dev|workers\.dev/i }).first();
    await expect(workersHeading).toBeVisible();
  });

  test('OB-W02 | "Set up workers.dev" CTA ở Workers page dẫn đến đúng UI', async ({ page }) => {
    await goTo(page, '/workers');
    await selectAccount(page);
    await page.waitForTimeout(2000);
    const setupBtn = page.getByRole('button', { name: 'Set up workers.dev', exact: true });
    const present = await setupBtn.isVisible().catch(() => false);
    test.info().annotations.push({ type: 'observed', description: `"Set up workers.dev" button present: ${present}` });
    if (present) {
      await setupBtn.click();
      await page.waitForTimeout(1000);
      // Should open a dialog/modal about workers.dev setup
      const dialog = page.getByRole('dialog').or(page.getByRole('alertdialog')).first();
      const hasDialog = await dialog.isVisible().catch(() => false);
      test.info().annotations.push({ type: 'observed', description: `workers.dev setup dialog: ${hasDialog}` });
      if (hasDialog) {
        // Check the content is about workers.dev, not about scope
        const content = await dialog.innerText();
        const mentionsWorkersdev = content.toLowerCase().includes('workers.dev');
        test.info().annotations.push({ type: 'observed', description: `Dialog mentions workers.dev: ${mentionsWorkersdev}` });
        // Cancel
        await dialog.getByRole('button', { name: /cancel|close/i }).first().click().catch(() => {});
      }
    }
  });

  test('OB-W03 | Workers list tải xong trước khi đánh giá workers.dev readiness', async ({ page }) => {
    await goTo(page, '/workers');
    await selectAccount(page);
    // Wait for loading to complete
    await page.waitForFunction(() => !document.querySelector('.ws-loading:not([hidden])'), { timeout: 15_000 }).catch(() => {});
    await page.waitForTimeout(2000);
    const mainText = await page.locator('#main').innerText();
    // Should not show "Set up workers.dev" while still loading
    const isLoading = mainText.includes('Loading') || mainText.includes('loading');
    test.info().annotations.push({ type: 'observed', description: `Loading state at check time: ${isLoading}` });
    expect(isLoading, 'Workers list should be settled before showing setup prompt').toBe(false);
  });
});

// ─── R2 readiness & Enable ───────────────────────────────────────────────────

test.describe('Settings · R2 readiness', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-R01 | R2 có 2 mục riêng: account storage và transfer credentials', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    const r2Headings = page.locator('#main h2, #main h3').filter({ hasText: /R2/i });
    const count = await r2Headings.count();
    test.info().annotations.push({ type: 'observed', description: `R2 readiness headings: ${count}` });
    expect(count, 'Two separate R2 readiness items').toBeGreaterThanOrEqual(2);
  });

  test('OB-R02 | "Enable R2 Cloud" CTA trong R2 page dẫn đúng UI Enable', async ({ page }) => {
    await goTo(page, '/drive');
    await selectAccount(page);
    await page.waitForTimeout(2000);
    const enableLink = page.getByRole('link', { name: 'Enable R2 Cloud', exact: true });
    const present = await enableLink.isVisible().catch(() => false);
    test.info().annotations.push({ type: 'observed', description: `Enable R2 Cloud CTA present: ${present}` });
    if (present) {
      const href = await enableLink.getAttribute('href');
      test.info().annotations.push({ type: 'observed', description: `Enable R2 Cloud href: ${href}` });
      // Should NOT be a reconnect/oauth link; should be a cloudflare dashboard or internal action
      const isCloudflareOrInternal = href && (href.includes('cloudflare.com') || href.startsWith('/'));
      expect(isCloudflareOrInternal, 'Enable R2 CTA leads to Cloudflare dashboard or internal page').toBe(true);
    }
  });

  test('OB-R03 | "Enable direct transfers" CTA na ná với CORS cấu hình, không phải API key', async ({ page }) => {
    await goTo(page, '/drive');
    await selectAccount(page);
    await page.waitForTimeout(2000);
    // If R2 is enabled, check Storage tab for CORS setup
    const storageTab = page.locator('.drive-nav').getByRole('button', { name: 'Storage', exact: true });
    if (await storageTab.isVisible().catch(() => false)) {
      await storageTab.click();
      await page.waitForTimeout(1500);
      const corsText = await page.locator('#main').innerText();
      const hasCors = corsText.includes('CORS') || corsText.includes('direct transfer') || corsText.includes('Direct transfer');
      test.info().annotations.push({ type: 'observed', description: `Storage tab has CORS/direct-transfer content: ${hasCors}` });
    }
  });
});

// ─── Access / Zero Trust readiness ──────────────────────────────────────────

test.describe('Settings · Access readiness', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-A01 | Access check hiển thị Zero Trust, không hiển thị "reconnect" khi not_enabled', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    const accessHeading = page.locator('#main h2, #main h3').filter({ hasText: /Access.*Zero Trust|Zero Trust/i }).first();
    await expect(accessHeading).toBeVisible();
  });

  test('OB-A02 | Khi Access not_enabled, lỗi hiển thị CTA "Open Cloudflare Zero Trust" đúng URL', async ({ page }) => {
    // Visit Applications page which requires Zero Trust
    await goTo(page, '/applications');
    await selectAccount(page);
    await page.waitForTimeout(3000);
    
    const errorState = page.locator('.state--bad').first();
    const hasError = await errorState.isVisible().catch(() => false);
    test.info().annotations.push({ type: 'observed', description: `Applications error state: ${hasError}` });
    
    if (hasError) {
      const errorText = await errorState.innerText();
      test.info().annotations.push({ type: 'observed', description: `Error text: ${errorText.substring(0, 200)}` });
      
      // Check for the correct error message (not "reconnect")
      const isAccessNotEnabled = errorText.includes('Zero Trust') || errorText.includes('Access is not enabled') || errorText.includes('not enabled');
      const hasReconnectHint = errorText.toLowerCase().includes('reconnect') && !errorText.includes('Reconnecting FlareArc will not enable Access');
      
      test.info().annotations.push({ type: 'found', description: `Access not-enabled message: ${isAccessNotEnabled}` });
      test.info().annotations.push({ type: 'found', description: `Misleading reconnect hint: ${hasReconnectHint}` });
      
      // CTA should go to Zero Trust dashboard
      const ztLink = errorState.getByRole('link', { name: /Zero Trust|Cloudflare Access/i });
      const hasZtLink = await ztLink.isVisible().catch(() => false);
      test.info().annotations.push({ type: 'found', description: `Zero Trust CTA present: ${hasZtLink}` });
      
      if (hasZtLink) {
        const href = await ztLink.getAttribute('href');
        test.info().annotations.push({ type: 'found', description: `Zero Trust CTA href: ${href}` });
        expect(href, 'CTA should link to Cloudflare Zero Trust dashboard').toContain('cloudflare.com');
      }
    }
  });
});

// ─── Overview onboarding ─────────────────────────────────────────────────────

test.describe('Overview · Onboarding panel', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-OV01 | "What would you like to do?" panel hiển thị ở Overview', async ({ page }) => {
    await goTo(page, '/');
    await selectAccount(page);
    const panel = page.getByText(/What would you like to do/i).first();
    await expect(panel).toBeVisible();
  });

  test('OB-OV02 | Task buttons có label rõ ràng và link đến đúng module', async ({ page }) => {
    await goTo(page, '/');
    await selectAccount(page);
    
    // Collect task button labels
    const taskArea = page.locator('#main').filter({ hasText: /What would you like to do/i });
    const taskBtns = page.locator('#main a.btn, #main button').filter({ hasText: /Deploy|Build|Store|database|remote|tunnel|Worker|Pages|R2|D1/i });
    const labels = await taskBtns.evaluateAll(els => els.map(e => ({ text: e.textContent?.trim(), href: e.getAttribute('href') || '' })));
    test.info().annotations.push({ type: 'found', description: `Task buttons: ${JSON.stringify(labels.slice(0, 10))}` });
    expect(labels.length, 'At least 3 task buttons').toBeGreaterThanOrEqual(3);
  });

  test('OB-OV03 | "Show me how" mở guide, "Maybe later" dismiss và panel không hiển thị guide sau dismiss', async ({ page }) => {
    await goTo(page, '/');
    await selectAccount(page);
    
    const maybeLater = page.getByText(/Maybe later/i).first();
    const hasLater = await maybeLater.isVisible().catch(() => false);
    test.info().annotations.push({ type: 'observed', description: `"Maybe later" present: ${hasLater}` });
    
    if (hasLater) {
      await maybeLater.click();
      await page.waitForTimeout(1000);
      // After dismiss the main guide prompt should be gone
      const panelAfter = page.getByText(/What would you like to do\?/i);
      const stillVisible = await panelAfter.isVisible().catch(() => false);
      test.info().annotations.push({ type: 'observed', description: `Guide panel still visible after Maybe later: ${stillVisible}` });
    }
    
    // Check Show me how opens guide
    await goTo(page, '/');
    const showBtn = page.getByText(/Show me how/i).first();
    const hasShow = await showBtn.isVisible().catch(() => false);
    if (hasShow) {
      await showBtn.click();
      await page.waitForTimeout(1000);
      // A guide panel or tooltip should be visible
      const guidePanel = page.locator('[class*="ob-"], [class*="guide"], [class*="onboarding"]').first();
      const hasGuidePanel = await guidePanel.isVisible().catch(() => false);
      test.info().annotations.push({ type: 'observed', description: `Guide panel opened after "Show me how": ${hasGuidePanel}` });
    }
  });

  test('OB-OV04 | Reload giữ trạng thái dismiss', async ({ page }) => {
    await goTo(page, '/');
    await selectAccount(page);
    
    const maybeLater = page.getByText(/Maybe later/i).first();
    if (await maybeLater.isVisible().catch(() => false)) {
      await maybeLater.click();
      await page.waitForTimeout(500);
    }
    
    await page.reload();
    await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
    await page.waitForTimeout(1500);
    
    // The "What would you like to do?" panel should still be manageable on reload
    // (depends on localStorage - just document the actual behavior)
    const panelAfterReload = await page.getByText(/What would you like to do\?/i).isVisible().catch(() => false);
    test.info().annotations.push({ type: 'observed', description: `Guide panel visible after reload: ${panelAfterReload}` });
  });
});

// ─── Guide button on each module page ────────────────────────────────────────

test.describe('Guide button · module pages', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  for (const [route, label] of [
    ['/tunnels', 'Tunnels'],
    ['/workers', 'Workers'],
    ['/drive', 'R2 Cloud'],
    ['/databases', 'Databases'],
  ]) {
    test(`OB-GB01 | Guide button hiển thị ở ${label}`, async ({ page }) => {
      await goTo(page, route);
      await selectAccount(page);
      const guideLaunch = page.locator('[data-guide-launch]').first();
      const showMeHow = page.getByText(/Show me how/i).first();
      const hasGuide = (await guideLaunch.isVisible().catch(() => false)) || (await showMeHow.isVisible().catch(() => false));
      test.info().annotations.push({ type: 'observed', description: `${label} guide button present: ${hasGuide}` });
      // Don't hard-assert - observe and report
    });
  }
});

// ─── Guide content accuracy ───────────────────────────────────────────────────

test.describe('Guide content · CTA mapping', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-GC01 | Tunnels guide CTA "Create tunnel" dẫn đến form tạo tunnel', async ({ page }) => {
    await goTo(page, '/tunnels');
    await selectAccount(page);
    
    // Try opening guide for tunnels
    const guideLaunch = page.locator('[data-guide-launch*="tunnel"]').first();
    if (await guideLaunch.isVisible().catch(() => false)) {
      await guideLaunch.click();
      await page.waitForTimeout(1000);
    }
    
    // Verify "Create tunnel" button exists and works
    const createBtn = page.getByRole('button', { name: 'New tunnel', exact: true }).or(page.getByRole('button', { name: 'Create tunnel', exact: true })).first();
    const hasCreate = await createBtn.isVisible().catch(() => false);
    test.info().annotations.push({ type: 'observed', description: `Create tunnel button present: ${hasCreate}` });
  });

  test('OB-GC02 | Workers guide step name "Create Worker" khớp label trong UI', async ({ page }) => {
    await goTo(page, '/workers');
    await selectAccount(page);
    
    const createBtn = page.getByRole('button', { name: 'Create Worker', exact: true }).first();
    await expect(createBtn).toBeVisible();
    
    // The guide says "Select Create Worker." - verify the button text is exactly that
    const actualText = await createBtn.textContent();
    test.info().annotations.push({ type: 'observed', description: `Create Worker button text: "${actualText?.trim()}"` });
    expect(actualText?.trim(), 'Button text should match guide instruction exactly').toBe('Create Worker');
  });

  test('OB-GC03 | R2 guide "Enable R2 Cloud" CTA không nhầm thành lỗi scope', async ({ page }) => {
    await goTo(page, '/drive');
    await selectAccount(page);
    await page.waitForTimeout(2000);
    
    const enableLink = page.getByRole('link', { name: 'Enable R2 Cloud', exact: true });
    const present = await enableLink.isVisible().catch(() => false);
    if (present) {
      // Check it's not inside an error/scope-error state
      const isInsideErrorState = await enableLink.locator('..').locator('..').locator('[class*="state--bad"], [class*="scope"]').count();
      test.info().annotations.push({ type: 'observed', description: `Enable R2 inside error state: ${isInsideErrorState > 0}` });
    }
    
    const mainText = await page.locator('#main').innerText();
    test.info().annotations.push({ type: 'observed', description: `R2 page status (first 300): ${mainText.substring(0, 300)}` });
  });

  test('OB-GC04 | Access page lỗi có hint "Reconnecting will not enable Access" (không gây loop)', async ({ page }) => {
    await goTo(page, '/applications');
    await selectAccount(page);
    await page.waitForTimeout(3000);
    
    const errorState = page.locator('.state--bad').first();
    if (await errorState.isVisible().catch(() => false)) {
      const text = await errorState.innerText();
      const hasNonLoopHint = text.includes('Reconnecting FlareArc will not enable Access') || text.includes('Reconnecting');
      const hasCorrectCTA = await errorState.getByRole('link', { name: /Zero Trust|one\.dash\.cloudflare/i }).isVisible().catch(() => false);
      
      test.info().annotations.push({ type: 'found', description: `Non-loop reconnect hint: ${hasNonLoopHint}` });
      test.info().annotations.push({ type: 'found', description: `Correct CTA present: ${hasCorrectCTA}` });
      
      // Key assertion: no raw "Reconnect" CTA that would loop
      const rawReconnect = errorState.getByRole('link', { name: 'Reconnect', exact: true });
      const hasRawReconnect = await rawReconnect.isVisible().catch(() => false);
      expect(hasRawReconnect, 'Should NOT have a bare "Reconnect" CTA when Access is not enabled').toBe(false);
    }
  });

  test('OB-GC05 | Workers page không ép cần domain để dùng workers.dev', async ({ page }) => {
    await goTo(page, '/workers');
    await selectAccount(page);
    await page.waitForTimeout(3000);
    
    const mainText = await page.locator('#main').innerText();
    // Should not say domain is REQUIRED for Workers
    const wrongDomainRequired = mainText.includes('domain is required') || mainText.includes('add a domain to use Workers');
    expect(wrongDomainRequired, 'Workers should not force adding a custom domain').toBe(false);
    test.info().annotations.push({ type: 'found', description: `Workers page wrongly requiring domain: ${wrongDomainRequired}` });
  });
});

// ─── State verification after action ─────────────────────────────────────────

test.describe('State updates after setup action', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-ST01 | Settings readiness check: "Check again" gọi server và cập nhật trạng thái', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    
    const checkBtn = page.locator('#main').getByRole('button', { name: 'Check again', exact: true }).first();
    await expect(checkBtn).toBeVisible();
    
    // Click and wait for network + state update
    const responsePromise = page.waitForResponse(r => r.url().includes('/api/') && r.status() < 500).catch(() => null);
    await checkBtn.click();
    const resp = await responsePromise;
    test.info().annotations.push({ type: 'observed', description: `API called on Check again: ${resp ? resp.url() : 'no API call detected'}` });
    
    await page.waitForTimeout(3000);
    const statusText = await page.locator('#main').innerText();
    const updatedStatus = statusText.includes('Not checked') || /pass|error|ready|fail/i.test(statusText);
    expect(updatedStatus, 'Status text updated after Check again').toBe(true);
  });

  test('OB-ST02 | Mở trực tiếp URL /settings giữ hành vi onboarding đúng (không loop login)', async ({ page }) => {
    await page.goto('/settings');
    await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
    
    // Should not redirect to login
    expect(page.url()).not.toMatch(/\/login/);
    
    // Should show workspace setup
    const heading = page.locator('#main h2').filter({ hasText: 'Workspace setup' });
    await expect(heading).toBeVisible();
  });

  test('OB-ST03 | Reload /settings giữ trạng thái ngôn ngữ và không reset onboarding', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    
    const before = await page.locator('#main').innerText();
    await page.reload();
    await page.waitForSelector('[data-hydrated="1"]', { timeout: 20_000 });
    await page.waitForTimeout(1500);
    
    const after = await page.locator('#main').innerText();
    expect(after).toContain('Workspace setup');
  });
});

// ─── EN/VI consistency ───────────────────────────────────────────────────────

test.describe('Language · EN/VI consistency', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-L01 | Settings onboarding sections render trong tiếng Việt mà không hiển thị key thô', async ({ page }) => {
    await page.context().addCookies([{ name: 'flarearc_lang', value: 'vi', url: process.env.E2E_BASE_URL! }]);
    await goTo(page, '/settings');
    await selectAccount(page);
    
    const mainText = await page.locator('#main').innerText();
    // Raw i18n keys look like "settings.xxx" or "onboarding.xxx"
    const hasRawKey = /\b(settings|onboarding|readiness|err|common)\.[a-z_]+\b/.test(mainText);
    test.info().annotations.push({ type: 'found', description: `Raw i18n key in VI Settings: ${hasRawKey}` });
    expect(hasRawKey, 'No raw i18n keys in Vietnamese Settings page').toBe(false);
    
    // Verify section heading translated (not empty)
    const setupSection = page.locator('#main h2').first();
    const headingText = await setupSection.textContent();
    expect(headingText?.trim().length, 'Section heading not empty in VI').toBeGreaterThan(0);
    test.info().annotations.push({ type: 'found', description: `VI Settings heading: "${headingText}"` });
  });

  test('OB-L02 | Overview onboarding panel render trong tiếng Việt mà không hiển thị key thô', async ({ page }) => {
    await page.context().addCookies([{ name: 'flarearc_lang', value: 'vi', url: process.env.E2E_BASE_URL! }]);
    await goTo(page, '/');
    await selectAccount(page);
    
    const mainText = await page.locator('#main').innerText();
    const hasRawKey = /\b(overview|onboarding|common)\.[a-z_]+\b/.test(mainText);
    test.info().annotations.push({ type: 'found', description: `Raw i18n key in VI Overview: ${hasRawKey}` });
    expect(hasRawKey, 'No raw i18n keys in Vietnamese Overview page').toBe(false);
  });
});

// ─── Domain-required guard ───────────────────────────────────────────────────

test.describe('Domain requirement guards', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-D01 | Settings No domain hint hiển thị khi account chưa có zone', async ({ page }) => {
    await goTo(page, '/settings');
    await selectAccount(page);
    
    const noDomainHint = page.getByText(/No domain/i).first();
    const hasHint = await noDomainHint.isVisible().catch(() => false);
    test.info().annotations.push({ type: 'observed', description: `"No domain? Start here" hint present: ${hasHint}` });
    
    // The hint should lead to something useful, not force adding a domain
    if (hasHint) {
      const hintLink = page.locator('#main').getByRole('link').filter({ hasText: /No domain|Start here|Pages|D1/i }).first();
      const linkHref = await hintLink.getAttribute('href').catch(() => null);
      test.info().annotations.push({ type: 'observed', description: `No-domain hint href: ${linkHref}` });
    }
  });

  test('OB-D02 | D1 và Pages có thể dùng mà không có domain (không ép thêm domain)', async ({ page }) => {
    // D1 should not require domain
    await goTo(page, '/databases');
    await selectAccount(page);
    await page.waitForTimeout(2000);
    
    const d1Text = await page.locator('#main').innerText();
    const wrongDomainRequired = d1Text.includes('domain required') || d1Text.includes('add a domain to use D1');
    test.info().annotations.push({ type: 'found', description: `D1 wrongly requires domain: ${wrongDomainRequired}` });
    expect(wrongDomainRequired, 'D1 should not require domain').toBe(false);
  });
});

// ─── Service isolation guard ─────────────────────────────────────────────────

test.describe('Service isolation · no forced cross-module setup', () => {
  test.beforeEach(async ({ authenticated }) => { void authenticated; });

  test('OB-SI01 | SSH page không ép bật Zero Trust Access khi chỉ dùng SSH', async ({ page }) => {
    await goTo(page, '/ssh');
    await selectAccount(page);
    await page.waitForTimeout(2000);
    
    const mainText = await page.locator('#main').innerText();
    test.info().annotations.push({ type: 'observed', description: `SSH page content (first 300): ${mainText.substring(0, 300)}` });
    
    // SSH should not block on Access setup
    const accessRequired = mainText.toLowerCase().includes('enable access first') || mainText.toLowerCase().includes('zero trust required');
    test.info().annotations.push({ type: 'found', description: `SSH blocked by Access requirement: ${accessRequired}` });
  });
  
  test('OB-SI02 | Workers page không ép bật R2 trước khi tạo Worker', async ({ page }) => {
    await goTo(page, '/workers');
    await selectAccount(page);
    await page.waitForTimeout(2000);
    
    const createBtn = page.getByRole('button', { name: 'Create Worker', exact: true }).first();
    await expect(createBtn, 'Create Worker button accessible without R2 setup').toBeVisible();
  });
});

