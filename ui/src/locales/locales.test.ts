import { expect, test } from 'vitest';
import en from './en.json';
import tr from './tr.json';

const keys = (value: object): string[] =>
  Object.entries(value).flatMap(([key, child]) =>
    typeof child === 'object' ? keys(child).map((rest) => `${key}.${rest}`) : key,
  );

test('R50: Turkish and English have the same texts', () => {
  expect(keys(tr).sort()).toEqual(keys(en).sort());
});
