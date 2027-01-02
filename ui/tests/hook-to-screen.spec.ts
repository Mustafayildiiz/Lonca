import { type ChildProcess, spawn, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { type AddressInfo, createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { type Browser, chromium, expect, type Page, test } from '@playwright/test';

const pipe = `lonca-test-${process.pid}`;
const SCENARIO = 'fixtures/claude-code/2.1.335/safe-command.json';
let app: ChildProcess;
let browser: Browser;
let page: Page;
let home: string;
/** The same isolation as `Sandbox` in crates/lonca-hook/tests/support. */
let env: NodeJS.ProcessEnv;

async function freePort(): Promise<number> {
  const server = createServer().listen(0, '127.0.0.1');
  await once(server, 'listening');
  const { port } = server.address() as AddressInfo;
  await once(server.close(), 'close');
  return port;
}

test.beforeAll(async () => {
  // Leaves room for a first WebView2 start on a fresh machine.
  test.setTimeout(120_000);
  const port = await freePort();
  home = mkdtempSync(join(tmpdir(), 'lonca-test-'));
  const local = join(home, 'AppData/Local');
  mkdirSync(local, { recursive: true });
  env = {
    ...process.env,
    LONCA_DEV_PIPE: pipe,
    USERPROFILE: home,
    LOCALAPPDATA: local,
    APPDATA: join(home, 'AppData/Roaming'),
    TEMP: home,
    TMP: home,
    CLAUDE_CONFIG_DIR: join(home, '.claude'),
    CODEX_HOME: join(home, '.codex'),
    COPILOT_HOME: join(home, '.copilot'),
    WEBVIEW2_USER_DATA_FOLDER: join(local, 'WebView2'),
  };
  app = spawn('target/debug/lonca.exe', {
    stdio: 'inherit',
    env: { ...env, LONCA_DEV_BROWSER_ARGS: `--remote-debugging-port=${port}` },
  });
  await expect(async () => {
    browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
    const [first] = browser.contexts()[0]?.pages() ?? [];
    if (!first) throw new Error('The Lonca window is not open yet');
    page = first;
  }).toPass({ timeout: 90_000 });
  // The window may still be on its first navigation; reloading now would abort it.
  await expect(page.getByTestId('dev-events-empty')).toBeVisible();
});

test.afterAll(async () => {
  await browser?.close();
  // With its WebView2 processes, which would otherwise write to the folder after it is deleted.
  if (app?.pid) spawnSync('taskkill', ['/F', '/T', '/PID', String(app.pid)]);
  rmSync(home, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
});

test('a scenario sent with lonca-hook.exe appears without its content, and R51 holds', async () => {
  const outside: string[] = [];
  page.on('request', (request) => {
    const { hostname } = new URL(request.url());
    if (hostname !== 'tauri.localhost' && hostname !== 'ipc.localhost') outside.push(request.url());
  });
  await page.reload();
  await expect(page.getByTestId('dev-events-empty')).toBeVisible();

  const { steps } = JSON.parse(readFileSync(SCENARIO, 'utf8'));
  for (const { event, expect: expected } of steps) {
    const hook = spawnSync('target/debug/lonca-hook.exe', ['CLAUDE_CODE'], {
      env,
      encoding: 'utf8',
      input: JSON.stringify(event),
    });
    expect(hook).toMatchObject({ status: expected.exit_code, stdout: '', stderr: '' });

    const row = page
      .getByTestId('dev-events-list')
      .getByRole('row')
      .filter({ hasText: event.hook_event_name });
    await expect(row).toContainText(event.tool_name ?? '');
    await expect(row).toContainText(/\d{1,2}:\d{2}:\d{2}/);
  }
  const content = await page.content();
  expect(content).not.toContain('git log');
  expect(content).not.toContain('.claude');

  for (const colorScheme of ['light', 'dark'] as const) {
    await page.emulateMedia({ colorScheme });
    await test.info().attach(colorScheme, {
      body: await page.screenshot({ path: test.info().outputPath(`${colorScheme}.png`) }),
      contentType: 'image/png',
    });
  }
  expect(outside).toEqual([]);
});
