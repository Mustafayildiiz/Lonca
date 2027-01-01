import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { ReceivedEvent } from '../shared/generated/ReceivedEvent';

const MAX_ROWS = 100;

/** Temporary view that proves the hook-to-screen path; issue #22 removes it. */
export function DevEvents() {
  const { t, i18n } = useTranslation();
  const [status, setStatus] = useState<'loading' | 'failed' | 'empty'>('loading');
  const [events, setEvents] = useState<ReceivedEvent[]>([]);

  useEffect(() => {
    const unlisten = listen<ReceivedEvent>('event:added', ({ payload }) =>
      setEvents((previous) => [payload, ...previous].slice(0, MAX_ROWS)),
    );
    unlisten.then(
      () => setStatus('empty'),
      () => setStatus('failed'),
    );
    return () => {
      unlisten.then(
        (stop) => stop(),
        () => {},
      );
    };
  }, []);

  const time = new Intl.DateTimeFormat(i18n.language, { timeStyle: 'medium' });

  return (
    <main className="min-h-screen bg-ground p-6 text-ink">
      <h1 className="font-semibold text-xl">{t('devEvents.title')}</h1>
      <p className="mt-1 text-ink-secondary text-sm">{t('devEvents.description')}</p>
      {events.length === 0 ? (
        <p className="mt-6" role="status" data-testid={`dev-events-${status}`}>
          {t(`devEvents.${status}`)}
        </p>
      ) : (
        <table className="mt-6 w-full text-left text-sm" data-testid="dev-events-list">
          <thead className="text-ink-secondary">
            <tr>
              <th className="py-2 pr-4 font-medium">{t('devEvents.event')}</th>
              <th className="py-2 pr-4 font-medium">{t('devEvents.tool')}</th>
              <th className="py-2 font-medium">{t('devEvents.time')}</th>
            </tr>
          </thead>
          <tbody>
            {events.map((event) => (
              <tr key={event.event_id} className="border-line border-t">
                <td className="break-all py-2 pr-4">{event.hook_event}</td>
                <td className="break-all py-2 pr-4">{event.tool_name ?? t('devEvents.noTool')}</td>
                <td className="whitespace-nowrap py-2 tabular-nums">
                  {time.format(event.received_at)}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </main>
  );
}
