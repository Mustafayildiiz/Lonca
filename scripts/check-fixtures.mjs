// Fails when a file under fixtures/ still holds a user name, a path or a key.
// Usage: node scripts/check-fixtures.mjs
import { readdirSync, readFileSync } from 'node:fs';
import { hostname, userInfo } from 'node:os';
import { join } from 'node:path';

// The allowed placeholders are listed in fixtures/README.md. A separator may repeat, because JSON
// doubles the backslash, and a path may directly follow an escaped line break.
const RULES = [
  [
    'user folder',
    /(?:(?<![\w.])|(?<=\\[nrt]))(?:\/?[a-z]:[\\/]+|[\\/]+wsl[\w.$]*[\\/]+[\w.-]+[\\/]+|(?:\/mnt)?\/(?:[a-z]\/)?|(?<!\\)\\+)(?:users|home)[\\/]+(?!user\b(?![.-])|public\b)[^\\/\s"'<>|]/i,
  ],
  ['path in a folder name', /(?<![\w-])[a-z]--(?!work-project\b)\w[\w-]*/i],
  ['email address', /[\w.+-]+@(?!example\.com\b)[\w-]+(?:\.[\w-]+)+/i],
  ['key', /\b(?:sk-|gh[opsur]_|github_pat_|xox[a-z]-|AKIA|AIza|eyJ)[\w-]{10,}|PRIVATE KEY-----/],
  [
    'key',
    /(?:token|secret|password|api[_-]?key|authorization|cookie)\\*"\s*:\s*\\*"(?!(?:bearer\s+)?REDACTED\b)[^"\\]/i,
  ],
  ['key', /\bbearer\s+(?!REDACTED\b)[\w.~+/-]{8,}/i],
];
// Shell samples need other paths, but an agent event has only its own computer's.
const AGENT_RULES = [
  [
    'path',
    /(?:(?<![\w.])|(?<=\\[nrt]))(?:[a-z]:|(?:\/mnt)?\/[a-z](?=\/))[\\/]+(?!users[\\/]|work[\\/]+project\b)\w/i,
  ],
];
const AGENT_FOLDER = /^fixtures[\\/](?:claude-code|codex|copilot)[\\/]/;

/** Findings name the place and the kind only: CI logs are public. */
export function check(file, text, names = []) {
  // PowerShell 5.1 writes UTF-16, in which no pattern would match.
  if (/[\0\ufffd]/.test(text)) return [{ file, line: 1, kind: 'content that is not UTF-8' }];
  const rules = AGENT_FOLDER.test(file) ? [...RULES, ...AGENT_RULES] : RULES;
  return text.split('\n').flatMap((content, index) => {
    const kinds = rules.filter(([, pattern]) => pattern.test(content)).map(([kind]) => kind);
    const lower = content.toLowerCase();
    if (names.some((name) => lower.includes(name.toLowerCase())))
      kinds.push('user or computer name');
    return [...new Set(kinds)].map((kind) => ({ file, line: index + 1, kind }));
  });
}

if (import.meta.main) {
  // CI runs under an account name that is an ordinary word.
  const names = process.env.CI ? [] : [userInfo().username, hostname()];
  const files = readdirSync('fixtures', { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name));
  if (files.length === 0) throw new Error('No fixtures were found');

  const findings = files.flatMap((file) => check(file, readFileSync(file, 'utf8'), names));
  for (const { file, line, kind } of findings) {
    console.log(
      process.env.CI
        ? `::warning file=${file},line=${line}::Possible ${kind} in a fixture (see fixtures/README.md)`
        : `${file}:${line}: ${kind}`,
    );
  }
  process.exitCode = findings.length ? 1 : 0;
}
