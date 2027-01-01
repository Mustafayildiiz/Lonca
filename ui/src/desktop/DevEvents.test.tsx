import { emit } from '@tauri-apps/api/event';
import { mockIPC } from '@tauri-apps/api/mocks';
import { act, cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';
import type { ReceivedEvent } from '../shared/generated/ReceivedEvent';
import '../shared/i18n';
import { DevEvents } from './DevEvents';

afterEach(cleanup);

test('shows loading until Lonca is reachable', () => {
  mockIPC(() => new Promise(() => {}));
  render(<DevEvents />);
  screen.getByTestId('dev-events-loading');
});

test('shows an error when listening fails', async () => {
  mockIPC(() => {
    throw new Error('denied');
  });
  render(<DevEvents />);
  await screen.findByTestId('dev-events-failed');
});

test('shows the empty state, then events with the newest first', async () => {
  mockIPC(() => {}, { shouldMockEvents: true });
  render(<DevEvents />);
  await screen.findByTestId('dev-events-empty');

  const receive = (payload: ReceivedEvent) => act(() => emit('event:added', payload));
  await receive({ event_id: '1', hook_event: 'SessionStart', tool_name: null, received_at: 0 });
  await receive({ event_id: '2', hook_event: 'PreToolUse', tool_name: 'Bash', received_at: 1000 });

  const rows = screen.getAllByRole('row').map((row) => row.textContent);
  expect(rows).toHaveLength(3);
  expect(rows[1]).toContain('PreToolUseBash');
  expect(rows[2]).toContain('SessionStartNo tool');
});
