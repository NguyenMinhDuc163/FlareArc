import { test, expect, openModule, settled, field, zone, mutations, resourceName, resetFailures } from './support';

test.beforeEach(async ({ authenticated }) => { void authenticated; });

test('CRUD | DNS: tạo TXT, đọc lại, sửa và xóa record thử', async ({ page }) => {
  mutations('E2E_ZONE_ID');
  const name = resourceName();
  test.info().annotations.push({ type: 'resource', description: `DNS TXT ${name}; chỉ xóa đúng tên này.` });
  await openModule(page, '/dns');
  await zone(page);
  const search = async () => {
    await page.getByRole('searchbox', { name: 'Search records', exact: true }).fill(name);
    await page.getByRole('button', { name: 'Search', exact: true }).click();
    await settled(page);
  };
  let attempted = false;
  try {
    await page.getByRole('button', { name: 'Add record', exact: true }).click();
    const dialog = page.getByRole('dialog', { name: 'Add record', exact: true });
    await field(dialog, 'Type').selectOption('TXT');
    await field(dialog, 'Name').fill(name);
    await field(dialog, 'Content').fill(`flarearc-e2e-${name}`);
    attempted = true;
    await dialog.getByRole('button', { name: 'Save record', exact: true }).click();
    await expect(dialog).not.toBeVisible();
    await search();
    const row = page.locator('tbody tr').filter({ hasText: name });
    await expect(row).toHaveCount(1);
    await row.getByRole('button', { name: 'Edit record', exact: true }).click();
    const edit = page.getByRole('dialog', { name: 'Edit record', exact: true });
    await field(edit, 'Content').fill(`updated-${name}`);
    await edit.getByRole('button', { name: 'Save record', exact: true }).click();
    await expect(edit).not.toBeVisible();
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
    await zone(page);
    await search();
    await expect(page.locator('tbody tr').filter({ hasText: name })).toContainText(`updated-${name}`);
  } finally {
    if (attempted) {
      resetFailures(page);
      await page.goto('/dns');
      await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
      await zone(page);
      await search();
      const owned = page.locator('tbody tr').filter({ hasText: name });
      if (await owned.count() === 1) {
        await owned.getByRole('button', { name: 'Delete record', exact: true }).click();
        await page.getByRole('alertdialog').getByRole('button', { name: 'Delete record', exact: true }).click();
        await expect(owned).toHaveCount(0);
      }
    }
  }
});

test('CRUD | Workers: deploy Hello World, gọi endpoint, xem Code và xóa Worker thử', async ({ page }) => {
  mutations();
  test.setTimeout(150_000);
  const name = resourceName();
  test.info().annotations.push({ type: 'resource', description: `Worker ${name}; nếu upload timeout cần kiểm tra provider trước khi retry.` });
  await openModule(page, '/workers');
  await expect(page.getByLabel('Search Workers', { exact: true })).toBeVisible();
  test.skip(await page.getByRole('button', { name: 'Set up workers.dev', exact: true }).count() > 0,
    'BLOCKED: account chưa có workers.dev; test không tự đặt subdomain account.');
  let attempted = false;
  try {
    await page.getByRole('button', { name: 'Create Worker', exact: true }).first().click();
    await page.getByLabel('Worker name', { exact: true }).fill(name);
    await page.getByRole('button', { name: 'Deploy', exact: true }).click();
    const confirm = page.getByRole('dialog', { name: 'Deploy Worker?', exact: true });
    await expect(confirm).toBeVisible();
    attempted = true;
    await confirm.getByRole('button', { name: 'Confirm change', exact: true }).click();
    await expect(page.locator('.ws-workspace-head h2')).toHaveText(name, { timeout: 60_000 });
    const endpoint = page.locator('.ws-workspace-head').getByRole('link', { name: 'Open endpoint', exact: true });
    await expect(endpoint).toBeVisible();
    const url = await endpoint.getAttribute('href');
    expect(new URL(url!).hostname).toMatch(/\.workers\.dev$/);
    const endpointPage = await page.context().newPage();
    try {
      const response = await endpointPage.goto(new URL('/health', url!).href);
      expect(response?.status()).toBe(200);
      await expect(endpointPage.locator('body')).toContainText('ok');
    } finally { await endpointPage.close(); }
    await page.getByRole('tab', { name: 'Code', exact: true }).click();
    await expect(page.locator('.monaco-editor').first()).toBeVisible();
    await page.getByRole('tab', { name: 'Deployments', exact: true }).click();
    await expect(page.locator('.ws-panel')).toContainText('Active deployment');
  } finally {
    if (attempted) {
      resetFailures(page);
      await page.goto('/workers');
      await expect(page.getByLabel('Search Workers', { exact: true })).toBeVisible();
      await page.getByLabel('Search Workers', { exact: true }).fill(name);
      const owned = page.locator('.ws-worker-row').filter({ hasText: name });
      if (await owned.count() === 1) {
        await owned.getByRole('button', { name: 'Delete Worker', exact: true }).click();
        const confirm = page.getByRole('dialog', { name: 'Delete Worker?', exact: true });
        await confirm.getByLabel(`Type ${name}`, { exact: true }).fill(name);
        await confirm.getByRole('button', { name: 'Confirm change', exact: true }).click();
        await expect(page.locator('.ws-notices')).toContainText('Worker deletion confirmed');
        await expect(page.locator('.ws-worker-row').filter({ hasText: name })).toHaveCount(0);
      }
    }
  }
});

test('CRUD | D1: tạo database thử, SQL ghi/đọc và xóa database', async ({ page }) => {
  mutations();
  test.setTimeout(150_000);
  const name = resourceName();
  test.info().annotations.push({ type: 'resource', description: `D1 database ${name}; chỉ dùng database được tạo bởi ca này.` });
  await openModule(page, '/databases');
  let attempted = false;
  const query = async (sql: string, write: boolean) => {
    const editor = page.locator('.d1-sql .cm-content[contenteditable="true"]');
    await editor.fill(sql);
    await page.getByRole('button', { name: 'Run SQL', exact: true }).click();
    if (write) {
      const confirm = page.getByRole('alertdialog', { name: 'Run write SQL?', exact: true });
      await expect(confirm).toBeVisible();
      await confirm.getByRole('button', { name: 'Run confirmed SQL', exact: true }).click();
    }
    await expect(page.getByRole('button', { name: 'Run SQL', exact: true })).toBeEnabled();
    await expect(page.locator('.d1-sql .inline-note--bad')).toHaveCount(0);
  };
  try {
    await page.getByRole('button', { name: /^(New|Create) database$/ }).first().click();
    const create = page.getByRole('alertdialog', { name: 'Create a D1 database', exact: true });
    await field(create, 'Database name').fill(name);
    attempted = true;
    await create.getByRole('button', { name: 'Create database', exact: true }).click();
    await expect(page.locator('.d1-tabs')).toBeVisible({ timeout: 45_000 });
    await page.locator('.d1-tabs').getByRole('button', { name: 'SQL', exact: true }).click();
    await query("CREATE TABLE e2e_items (id INTEGER PRIMARY KEY, value TEXT); INSERT INTO e2e_items VALUES (1, 'flarearc-e2e-created');", true);
    await query('SELECT value FROM e2e_items WHERE id = 1;', false);
    await expect(page.locator('.d1-results')).toContainText('flarearc-e2e-created');
    await query("UPDATE e2e_items SET value = 'flarearc-e2e-updated' WHERE id = 1;", true);
    await query('SELECT value FROM e2e_items WHERE id = 1;', false);
    await expect(page.locator('.d1-results')).toContainText('flarearc-e2e-updated');
  } finally {
    if (attempted) {
      resetFailures(page);
      await page.goto('/databases');
      await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
      await settled(page);
      const owned = page.locator('.d1-db-row').filter({ hasText: name });
      if (await owned.count() === 1) {
        await owned.click();
        await page.locator('.d1-tabs').getByRole('button', { name: 'Settings', exact: true }).click();
        await page.locator('.d1-danger-zone').getByRole('button').click();
        const confirm = page.getByRole('alertdialog', { name: 'Delete this D1 database?', exact: true });
        await field(confirm, 'Type the database name or UUID').fill(name);
        await confirm.getByRole('button', { name: 'Delete database permanently', exact: true }).click();
        await expect(page.locator('.d1-tabs')).not.toBeVisible();
        await expect(page.locator('.d1-db-row').filter({ hasText: name })).toHaveCount(0);
      }
    }
  }
});

test('CRUD | R2: upload, download đúng nội dung và xóa file thử', async ({ page }) => {
  mutations('E2E_R2_BUCKET');
  test.setTimeout(120_000);
  const name = resourceName() + '.txt';
  const payload = `FlareArc browser E2E ${name}\n`;
  test.info().annotations.push({ type: 'resource', description: `R2 object ${name}; managed bucket có thể giữ bản trong Trash.` });
  await page.evaluate(({ account, bucket }) => {
    localStorage.setItem(`flarearc.drive.bucket.${account}`, bucket);
  }, { account: process.env.E2E_ACCOUNT_ID!, bucket: process.env.E2E_R2_BUCKET! });
  await openModule(page, '/drive', false);
  await page.getByRole('combobox', { name: 'Bucket', exact: true }).selectOption(process.env.E2E_R2_BUCKET!);
  await settled(page);
  let attempted = false;
  const owned = () => page.locator('tbody tr, .drive-file').filter({ hasText: name });
  try {
    attempted = true;
    await page.locator('input[type="file"]').setInputFiles({ name, mimeType: 'text/plain', buffer: Buffer.from(payload) });
    await expect(owned()).toHaveCount(1, { timeout: 60_000 });
    await owned().getByRole('button', { name: 'Details', exact: true }).click();
    const detail = page.getByRole('dialog', { name, exact: true });
    await expect(detail).toBeVisible();
    const download = page.waitForEvent('download');
    await detail.getByRole('button', { name: 'Download', exact: true }).click();
    const stream = await (await download).createReadStream();
    const chunks: Buffer[] = [];
    for await (const chunk of stream!) chunks.push(Buffer.from(chunk));
    expect(Buffer.concat(chunks).toString()).toBe(payload);
  } finally {
    if (attempted) {
      resetFailures(page);
      await page.goto('/settings');
      await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
      await openModule(page, '/drive', false);
      await page.getByRole('combobox', { name: 'Bucket', exact: true }).selectOption(process.env.E2E_R2_BUCKET!);
      await settled(page);
      if (await owned().count() === 1) {
        await owned().getByRole('button', { name: 'Details', exact: true }).click();
        await page.getByRole('dialog', { name, exact: true }).getByRole('button', { name: 'Delete', exact: true }).click();
        await page.getByRole('alertdialog', { name: 'Delete this object?', exact: true }).getByRole('button', { name: 'Delete object', exact: true }).click();
        await expect(owned()).toHaveCount(0);
      }
    }
  }
});
