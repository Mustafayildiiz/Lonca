import { type ChildProcess, spawn, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { mkdtempSync, rmSync } from 'node:fs';
import { type AddressInfo, createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { type Browser, chromium, expect, type Page, test } from '@playwright/test';

const pipe = `lonca-test-${process.pid}`;
let app: ChildProcess;
let browser: Browser;
let page: Page;
let profile: string;

async function freePort(): Promise<number> {
  const server = createServer().listen(0, '127.0.0.1');
  await once(server, 'listening');
  const { port } = server.address() as AddressInfo;
  await once(server.close(), 'close');
  return port;
}

test.beforeAll(async () => {
  // The first WebView2 start on a fresh CI machine is slow.
  test.setTimeout(120_000);
  const port = await freePort();
  profile = mkdtempSync(join(tmpdir(), 'lonca-test-'));
  app = spawn('target/debug/lonca.exe', {
    stdio: 'inherit',
    env: {
      ...process.env,
      LONCA_DEV_PIPE: pipe,
      WEBVIEW2_USER_DATA_FOLDER: profile,
      LONCA_DEV_BROWSER_ARGS: `--remote-debugging-port=${port}`,
    },
  });
  await expect(async () => {
    browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
    const [first] = browser.contexts()[0]?.pages() ?? [];
    if (!first) throw new Error('The Lonca window is not open yet');
    page = first;
  })
    .toPass({ timeout: 90_000 })
    .catch((error) => {
      const list = spawnSync('powershell', [
        '-NoProfile',
        '-Command',
        "whoami /groups | Select-String 'S-1-16-'; Get-CimInstance Win32_Process | Where-Object Name -match 'lonca|webview' | Format-List Name, ProcessId, CommandLine | Out-String -Width 4000",
      ]);
      console.log(`exit=${app.exitCode}`, String(list.stdout));
      throw error;
    });
  // The window may still be on its first navigation; reloading now would abort it.
  await expect(page.getByTestId('dev-events-empty')).toBeVisible();
});

test.afterAll(async () => {
  await browser?.close();
  app?.kill();
  // WebView2 processes release the profile shortly after the app ends.
  rmSync(profile, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
});

test('an event sent with lonca-hook.exe appears without its content, and R51 holds', async () => {
  const outside: string[] = [];
  page.on('request', (request) => {
    const { hostname } = new URL(request.url());
    if (hostname !== 'tauri.localhost' && hostname !== 'ipc.localhost') outside.push(request.url());
  });
  await page.reload();
  await expect(page.getByTestId('dev-events-empty')).toBeVisible();

  const hook = spawnSync('target/debug/lonca-hook.exe', ['CLAUDE_CODE'], {
    env: { ...process.env, LONCA_DEV_PIPE: pipe },
    encoding: 'utf8',
    input: JSON.stringify({
      hook_event_name: 'PreToolUse',
      tool_name: 'Bash',
      tool_input: { command: 'echo SENTINEL' },
    }),
  });
  expect(hook).toMatchObject({ status: 0, stdout: '', stderr: '' });

  const row = page.getByTestId('dev-events-list').getByRole('row').nth(1);
  await expect(row).toContainText('PreToolUse');
  await expect(row).toContainText('Bash');
  await expect(row).toContainText(/\d{1,2}:\d{2}:\d{2}/);
  expect(await page.content()).not.toContain('SENTINEL');

  for (const colorScheme of ['light', 'dark'] as const) {
    await page.emulateMedia({ colorScheme });
    await test.info().attach(colorScheme, {
      body: await page.screenshot({ path: test.info().outputPath(`${colorScheme}.png`) }),
      contentType: 'image/png',
    });
  }
  expect(outside).toEqual([]);
});
