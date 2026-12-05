import { test, expect, openModule, settled, field, zone, mutations, resourceName, resetFailures } from './support';

test.beforeEach(async ({ authenticated }) => { void authenticated; });

test('CRUD | Tunnels: tạo, xem các tab, đổi tên, reload và xóa tunnel thử', async ({ page }) => {
  mutations();
  test.setTimeout(150_000);
  const name = resourceName();
  const renamed = `${name}-updated`;
  test.info().annotations.push({ type: 'resource', description: `Tunnel ${name} / ${renamed}; không chạy connector hoặc publish hostname.` });
  await openModule(page, '/tunnels');
  let attempted = false;
  try {
    await page.getByRole('button', { name: 'New tunnel', exact: true }).click();
    const create = page.getByRole('dialog', { name: 'New tunnel', exact: true });
    await field(create, 'Tunnel name').fill(name);
    attempted = true;
    await create.getByRole('button', { name: 'Create tunnel', exact: true }).click();
    const detail = page.getByRole('dialog', { name, exact: true });
    await expect(detail).toBeVisible({ timeout: 30_000 });
    for (const tab of ['Install', 'Published routes', 'Connectors', 'Manage']) {
      await detail.getByRole('tab', { name: tab, exact: true }).click();
      await expect(detail.getByRole('tab', { name: tab, exact: true })).toHaveAttribute('aria-selected', 'true');
      await settled(page);
    }
    await field(detail, 'Tunnel name').fill(renamed);
    await detail.getByRole('button', { name: 'Rename', exact: true }).click();
    await expect(page.locator('.toasts')).toContainText('Tunnel renamed');
    await page.goto('/tunnels');
    await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
    await page.getByRole('searchbox', { name: 'Search tunnels', exact: true }).fill(name);
    await expect(page.locator('tbody tr').filter({ hasText: renamed })).toHaveCount(1);
  } finally {
    if (attempted) {
      resetFailures(page);
      await page.goto('/tunnels');
      await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
      await settled(page);
      await page.getByRole('searchbox', { name: 'Search tunnels', exact: true }).fill(name);
      const row = page.locator('tbody tr').filter({ hasText: name });
      if (await row.count() === 1) {
        const actualName = (await row.locator('.row-link').innerText()).trim();
        expect([name, renamed].includes(actualName), 'Chỉ dọn tunnel của ca test').toBe(true);
        await row.locator('.row-link').click();
        const detail = page.getByRole('dialog', { name: actualName, exact: true });
        await detail.getByRole('tab', { name: 'Manage', exact: true }).click();
        await detail.getByRole('button', { name: 'Delete', exact: true }).click();
        const confirm = page.getByRole('alertdialog', { name: 'Delete this tunnel?', exact: true });
        await confirm.locator('input').fill(actualName);
        await expect(confirm.getByText('Checking what depends on it…', { exact: true })).not.toBeVisible();
        await confirm.getByRole('button', { name: 'Delete tunnel', exact: true }).click();
        await expect(detail).not.toBeVisible();
        await expect(page.locator('tbody tr').filter({ hasText: name })).toHaveCount(0);
      }
    }
  }
});

test('CRUD | Policies: tạo Block policy riêng, sửa tên và xóa, không attach vào app', async ({ page }) => {
  mutations();
  const name = resourceName();
  const renamed = `${name}-updated`;
  test.info().annotations.push({ type: 'resource', description: `Standalone Access policy ${name} / ${renamed}; không attach vào application đang dùng.` });
  await openModule(page, '/policies');
  let attempted = false;
  try {
    await page.getByRole('button', { name: 'New policy', exact: true }).click();
    const create = page.getByRole('dialog', { name: 'New policy', exact: true });
    await field(create, 'Policy name').fill(name);
    await field(create, 'Action').selectOption('deny');
    const include = create.locator('.sel-group').filter({ has: page.getByText('Include', { exact: true }) });
    await include.getByRole('button', { name: 'Add rule', exact: true }).click();
    await include.getByRole('combobox', { name: 'Rule type', exact: true }).selectOption('email');
    await include.getByRole('textbox', { name: 'Value', exact: true }).fill('flarearc-e2e@example.com');
    attempted = true;
    await create.getByRole('button', { name: 'Save policy', exact: true }).click();
    await expect(create).not.toBeVisible();
    const row = page.locator('tbody tr').filter({ hasText: name });
    await expect(row).toHaveCount(1);
    await row.getByRole('button', { name: 'Edit policy', exact: true }).click();
    const edit = page.getByRole('dialog', { name: 'Edit policy', exact: true });
    await field(edit, 'Policy name').fill(renamed);
    await edit.getByRole('button', { name: 'Save policy', exact: true }).click();
    await expect(edit).not.toBeVisible();
    await page.reload();
    await expect(page.locator('tbody tr').filter({ hasText: renamed })).toHaveCount(1);
  } finally {
    if (attempted) {
      resetFailures(page);
      await page.goto('/policies');
      await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
      await settled(page);
      const row = page.locator('tbody tr').filter({ hasText: name });
      if (await row.count() === 1) {
        await row.getByRole('button', { name: 'Delete policy', exact: true }).click();
        await page.getByRole('alertdialog', { name: 'Delete this policy?', exact: true }).getByRole('button', { name: 'Delete policy', exact: true }).click();
        await expect(row).toHaveCount(0);
      }
    }
  }
});

test('CRUD | Rules: tạo redirect tắt, sửa đích, preview và xóa rule thử', async ({ page }) => {
  mutations('E2E_ZONE_ID', 'E2E_ZONE_NAME');
  const name = resourceName();
  const hostname = `${name}.${process.env.E2E_ZONE_NAME}`;
  test.info().annotations.push({ type: 'resource', description: `Disabled redirect ${name}; hostname chưa được publish, không đổi thứ tự rule cũ.` });
  await openModule(page, '/rules');
  await zone(page);
  let attempted = false;
  try {
    await page.getByRole('button', { name: 'New redirect', exact: true }).click();
    const create = page.getByRole('dialog', { name: 'New redirect', exact: true });
    await field(create, 'Name (optional)').fill(name);
    await field(create, 'Source host').fill(hostname);
    await field(create, 'Destination URL').fill('https://example.com/flarearc-e2e');
    await create.getByRole('checkbox', { name: 'Enabled', exact: true }).uncheck();
    attempted = true;
    await create.getByRole('button', { name: 'Save redirect', exact: true }).click();
    await expect(create).not.toBeVisible();
    const row = page.locator('tbody tr').filter({ hasText: name });
    await expect(row).toHaveCount(1);
    await row.getByRole('button', { name: 'Edit rule', exact: true }).click();
    const edit = page.getByRole('dialog', { name: 'Edit redirect', exact: true });
    await field(edit, 'Destination URL').fill('https://example.com/flarearc-e2e-updated');
    await edit.getByRole('button', { name: 'Save redirect', exact: true }).click();
    await expect(edit).not.toBeVisible();
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
    await zone(page);
    await expect(page.locator('tbody tr').filter({ hasText: name })).toContainText('flarearc-e2e-updated');
  } finally {
    if (attempted) {
      resetFailures(page);
      await page.goto('/rules');
      await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
      await zone(page);
      await settled(page);
      const row = page.locator('tbody tr').filter({ hasText: name });
      if (await row.count() === 1) {
        await row.getByRole('button', { name: 'Delete rule', exact: true }).click();
        await page.getByRole('alertdialog', { name: 'Delete this redirect?', exact: true }).getByRole('button', { name: 'Delete redirect', exact: true }).click();
        await expect(row).toHaveCount(0);
      }
    }
  }
});
