import { listen } from '@tauri-apps/api/event';
import { act, cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import type { ReceivedEvent } from '../shared/generated/ReceivedEvent';
import '../shared/i18n';
import { DevEvents } from './DevEvents';

vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));
afterEach(cleanup);

test('shows loading until Lonca is reachable', () => {
  vi.mocked(listen).mockReturnValue(new Promise(() => {}));
  render(<DevEvents />);
  screen.getByTestId('dev-events-loading');
});

test('shows an error when listening fails', async () => {
  vi.mocked(listen).mockRejectedValue(new Error('denied'));
  render(<DevEvents />);
  await screen.findByTestId('dev-events-failed');
});

test('shows the empty state, then events with the newest first', async () => {
  vi.mocked(listen).mockResolvedValue(() => {});
  render(<DevEvents />);
  await screen.findByTestId('dev-events-empty');

  const onEvent = vi.mocked(listen).mock.lastCall?.[1];
  const receive = (payload: ReceivedEvent) =>
    act(() => onEvent?.({ event: 'event:added', id: 1, payload }));
  receive({ event_id: '1', hook_event: 'SessionStart', tool_name: null, received_at: 0 });
  receive({ event_id: '2', hook_event: 'PreToolUse', tool_name: 'Bash', received_at: 1000 });

  const rows = screen.getAllByRole('row').map((row) => row.textContent);
  expect(rows).toHaveLength(3);
  expect(rows[1]).toContain('PreToolUseBash');
  expect(rows[2]).toContain('SessionStartNo tool');
});
