import { test, expect, openModule, settled, zone } from './support';

const modules = [
  ['Overview', '/'], ['Tunnels', '/tunnels'], ['Pages', '/pages'], ['Workers', '/workers'],
  ['Publish', '/publish'], ['SSH', '/ssh'], ['Remote Access', '/remote-access'],
  ['MCP Server', '/mcp-server'], ['R2 Cloud', '/drive'], ['Databases', '/databases'],
  ['Applications', '/applications'], ['Policies', '/policies'], ['DNS', '/dns'],
  ['Mail', '/mail'], ['Rules', '/rules'], ['Settings', '/settings'],
];

test.beforeEach(async ({ authenticated }) => { void authenticated; });

for (const [name, route] of modules) {
  test(`UI | ${name}: mở qua navigation và tải nội dung`, async ({ page }) => {
    await openModule(page, route);
    await expect(page.locator('#acct-select')).toBeVisible();
    await expect(page.locator('#main')).not.toHaveText(/^\s*$/);
    if (route === '/workers') {
      await expect(page.locator('.ws-content').getByRole('button', { name: 'Create Worker', exact: true }).first()).toBeVisible();
    }
    if (route === '/settings') {
      await expect(page.locator('.about-meta')).toContainText(/v\d+\.\d+\.\d+|dev/);
      await expect(page.locator('.rail__version')).toHaveText((await page.locator('.about-meta').innerText()).match(/v\d+\.\d+\.\d+(?:-[\w.-]+)?|dev/)![0]);
      test.info().annotations.push({ type: 'build', description: (await page.locator('.rail__version').innerText()).trim() });
    }
  });
}

for (const [route, button] of [
  ['/tunnels', 'New tunnel'], ['/applications', 'New application'], ['/policies', 'New policy'],
  ['/dns', 'Add record'], ['/rules', 'New redirect'], ['/databases', 'Create database'],
]) {
  test(`FORM | ${route}: mở và hủy form tạo, không ghi dữ liệu`, async ({ page }) => {
    await openModule(page, route);
    if (route === '/dns' || route === '/rules') await zone(page);
    const create = page.locator('#main').getByRole('button', { name: route === '/databases' ? /^(New|Create) database$/ : button, exact: true }).first();
    test.skip(await create.isDisabled(), 'BLOCKED: chưa có zone/capability để mở form.');
    await create.click();
    const dialog = page.getByRole('dialog').or(page.getByRole('alertdialog')).first();
    await expect(dialog).toBeVisible();
    await expect(dialog.locator('input:not([type="hidden"]), select, textarea').first()).toBeVisible();
    const close = dialog.getByRole('button', { name: /^(Cancel|Close panel)$/ }).first();
    await close.click();
    await expect(dialog).not.toBeVisible();
  });
}

test('FORM | Pages: mở Git import, chưa deploy', async ({ page }) => {
  await openModule(page, '/pages');
  await page.getByRole('button', { name: 'New project', exact: true }).click();
  await expect(page.locator('.fd-import')).toBeVisible();
  await expect(page.locator('.fd-import input').first()).toBeVisible();
});

test('FORM | Remote Access: mở wizard và chọn phương thức, chưa deploy', async ({ page }) => {
  await openModule(page, '/remote-access', false);
  await page.getByRole('button', { name: 'Add device', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Add a remote device', exact: true })).toBeVisible();
  const methods = page.locator('.remote-choice input[type="checkbox"]');
  await expect(methods.first()).toBeVisible();
  await expect(methods).not.toHaveCount(0);
  await methods.last().check();
  await expect(methods.last()).toBeChecked();
  await expect(page.getByRole('button', { name: 'Preview setup', exact: true })).toBeVisible();
});

test('FORM | Publish: form origin và preview hiện diện, chưa deploy', async ({ page }) => {
  await openModule(page, '/publish');
  await expect(page.locator('#main input').first()).toBeVisible();
  await expect(page.getByRole('button', { name: 'Run checks', exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Deploy', exact: true })).toBeVisible();
});

for (const tab of ['OVERVIEW', 'ROUTING', 'SENDING', 'ACTIVITY', 'INTEGRATIONS', 'SETTINGS']) {
  test(`TAB | Mail: ${tab}, chỉ đọc`, async ({ page }) => {
    await openModule(page, '/mail');
    await zone(page);
    const nav = page.locator('.mail-tabs');
    const button = nav.getByRole('tab', { name: tab, exact: true });
    await expect(button).toBeVisible();
    await button.click();
    await expect(button).toHaveAttribute('aria-selected', 'true');
    await settled(page);
  });
}

for (const tab of ['Overview', 'Integrations', 'Agents', 'Approvals', 'Tools', 'Activity']) {
  test(`TAB | MCP: ${tab}, chỉ đọc`, async ({ page }) => {
    await openModule(page, '/mcp-server');
    const button = page.locator('.mcp-tabs').getByRole('button', { name: tab, exact: true });
    await button.click();
    await expect(button).toHaveAttribute('aria-selected', 'true');
    await settled(page);
  });
}

for (const tab of ['All files', 'Recent', 'Starred', 'Trash', 'Transfers', 'API Access', 'Storage']) {
  test(`TAB | R2 Cloud: ${tab}, chỉ đọc`, async ({ page }) => {
    await openModule(page, '/drive');
    const button = page.locator('.drive-nav').getByRole('button', { name: tab, exact: true });
    test.skip(!await button.count(), 'BLOCKED: R2 chưa được bật/cấp quyền hoặc chưa có bucket.');
    await button.click();
    await expect(button).toHaveAttribute('data-active', 'true');
    await settled(page);
  });
}

test('UI | Settings: theme đổi và giữ sau reload', async ({ page }) => {
  await openModule(page, '/settings');
  const initial = await page.evaluate(() => document.documentElement.getAttribute('data-theme') || (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark'));
  await page.locator('.rail__foot-row button[aria-label]').first().click();
  const next = initial === 'dark' ? 'light' : 'dark';
  await expect(page.locator('html')).toHaveAttribute('data-theme', next);
  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-theme', next);
});

test('FORM | Workers: chọn từng template, chưa upload/deploy', async ({ page }) => {
  await openModule(page, '/workers');
  await page.getByRole('button', { name: 'Create Worker', exact: true }).first().click();
  await expect(page.getByLabel('Worker name', { exact: true })).toBeVisible();
  const cards = page.locator('.ws-template');
  await expect(cards).toHaveCount(13);
  const ids = await cards.evaluateAll(nodes => nodes.map(node => node.getAttribute('data-template')));
  for (const id of ids) {
    const card = page.locator(`.ws-template[data-template="${id}"]`);
    const clicked = card.click();
    const confirm = page.getByRole('dialog', { name: 'Leave this draft?', exact: true });
    await Promise.race([expect(card).toHaveAttribute('aria-pressed', 'true'), confirm.waitFor({ state: 'visible' })]);
    if (await confirm.isVisible()) await confirm.getByRole('button', { name: 'Confirm change' }).click();
    await clicked;
    await expect(card).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('.ws-configure h3').first()).toBeVisible();
    await settled(page);
  }
});
