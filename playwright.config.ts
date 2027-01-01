import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: 'ui/tests',
  globalSetup: './ui/tests/build-app.ts',
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
});
