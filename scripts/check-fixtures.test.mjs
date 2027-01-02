// @vitest-environment node
import { expect, test } from 'vitest';
import { check } from './check-fixtures.mjs';

const EVENT = 'fixtures/claude-code/2.1.335/a.json';
const SAMPLE = 'fixtures/commands/a.json';
const kinds = (text, file = EVENT, names) => check(file, text, names).map(({ kind }) => kind);

test.each([
  ['C:\\Users\\ayse\\notes.txt', 'user folder'],
  ['"C:\\\\Users\\\\ayse"', 'user folder'],
  ['C:/Users/ayse', 'user folder'],
  ['C:\\Users\\user.PC\\notes.txt', 'user folder'],
  ['cd /c/Users/ayse', 'user folder'],
  ['/mnt/c/Users/ayse', 'user folder'],
  ['"/home/ayse/app"', 'user folder'],
  ['/Users/ayse', 'user folder'],
  ['"\\\\Users\\\\ayse"', 'user folder'],
  ['"\\\\\\\\wsl.localhost\\\\Ubuntu\\\\home\\\\ayse"', 'user folder'],
  ['"first\\n/c/Users/ayse"', 'user folder'],
  ['projects\\\\C--Projeler-App\\\\a.jsonl', 'path in a folder name'],
  ['ayse@mail.example.org', 'email address'],
  // Joined here, so the secret scan of the repository does not find a key.
  [`${'sk-'}ant-api03-abcdefghijkl`, 'key'],
  [`${'gh'}p_abcdefghijklmnop`, 'key'],
  ['"access_token": "abc"', 'key'],
  ['"x-api-key": "abc"', 'key'],
  ['"stdout": "{\\"access_token\\": \\"abc\\"}"', 'key'],
  ['Authorization: Bearer abcdefgh1234', 'key'],
])('finds a leak in %s', (text, kind) => {
  expect(kinds(text)).toEqual([kind]);
  expect(kinds(text, SAMPLE)).toEqual([kind]);
});

test('accepts the placeholders', () => {
  const text = [
    '"C:\\\\Users\\\\user\\\\.claude\\\\projects\\\\C--work-project\\\\a.jsonl"',
    '"C:\\\\work\\\\project\\\\home\\\\page" "src\\\\users\\\\list.ts" src/users/list.ts',
    'C:\\work\\project\\src /c/work/project/src /home/user/app someone@example.com https://example.com/home/page',
    '"token": "REDACTED", "{\\"token\\": \\"REDACTED\\"}" "Authorization": "Bearer REDACTED" "input_tokens": 12, "command": "git log --oneline -5"',
  ].join('\n');
  expect(kinds(text)).toEqual([]);
});

test('other absolute paths are leaks in agent events only', () => {
  expect(kinds('"C:\\\\Projeler\\\\App"')).toEqual(['path']);
  expect(kinds('"first\\r\\nC:\\\\Projeler"')).toEqual(['path']);
  expect(kinds('cd /c/Projeler/App')).toEqual(['path']);
  expect(kinds('cd /mnt/c/Projeler/App')).toEqual(['path']);
  expect(kinds('del C:\\Windows\\System32', SAMPLE)).toEqual([]);
});

test('reports a file it cannot read as UTF-8', () => {
  const text = Buffer.from('C:\\Users\\ayse', 'utf16le').toString('utf8');
  expect(kinds(text)).toEqual(['content that is not UTF-8']);
});

test('reports the place of a known name, never the text', () => {
  expect(check(EVENT, 'first\nhello AYSE', ['ayse'])).toEqual([
    { file: EVENT, line: 2, kind: 'user or computer name' },
  ]);
});
