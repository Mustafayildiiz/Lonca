import { execSync } from 'node:child_process';

/** Builds what the flow tests run: the app with its UI embedded, and the hook program. */
export default function buildApp() {
  execSync('cargo build -p lonca-hook', { stdio: 'inherit' });
  execSync('pnpm tauri build --debug --no-bundle', { stdio: 'inherit' });
}
