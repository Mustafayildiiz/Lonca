// Fails when a package shipped with the app has a license that is not on this list.
// Usage: pnpm licenses list --prod --json | node scripts/check-npm-licenses.mjs
import { readFileSync } from 'node:fs';

const ALLOWED = new Set(['Apache-2.0', 'Apache-2.0 OR MIT', 'BSD-3-Clause', 'ISC', 'MIT']);

const packages = Object.entries(JSON.parse(readFileSync(0, 'utf8')));
if (packages.length === 0) throw new Error('No packages were listed');

const rejected = packages.filter(([license]) => !ALLOWED.has(license));
for (const [license, items] of rejected) {
  console.error(`${license}: ${items.map(({ name }) => name).join(', ')}`);
}
process.exitCode = rejected.length ? 1 : 0;
