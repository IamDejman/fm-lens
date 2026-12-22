import { beforeEach, expect, test, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { ChangesView, useChangeLog } from '../src/ChangesView';
import { mockInvoke } from '../src/dev/mock';
import { call } from '../src/api';
import type { EditLogStatus, Failure } from '../src/types';
vi.mock('../src/api', () => ({ inTauri: false, call: vi.fn(), watchCommands: vi.fn() }));

const PATH = '/exports/edit-log-0a1b2c3d4e5f.log';

/** Answers the log's commands; the rest come from the fixtures. */
function answer(status: EditLogStatus | null, exported: () => Promise<string> = async () => PATH) {
  vi.mocked(call).mockImplementation(async (command, args) => {
    if (command === 'edit_log_status') return status as never;
    if (command === 'export_edit_log') return (await exported()) as never;
    return mockInvoke(command, args);
  });
}

const status = (more: Partial<EditLogStatus> = {}): EditLogStatus => ({ entries: 3, brokenAt: null, failedWrites: 0, ...more });
const calls = () => vi.mocked(call).mock.calls;

function Changes() {
  const { log, error, reload } = useChangeLog();
  return <ChangesView log={log} error={error} reload={reload} onUndone={() => void reload()} />;
}

beforeEach(() => { vi.mocked(call).mockReset(); });

test('the full log exports with no change this session, and its copy is shown', async () => {
  answer(status());
  render(<Changes />);
  await userEvent.click(await screen.findByRole('button', { name: 'Export full log' }));
  await vi.waitFor(() => expect(calls()).toContainEqual(['show_export', { path: PATH }]));
  expect(screen.queryByRole('alert')).toBeNull();
});

test('there is no export before the first change, or without a log', async () => {
  for (const none of [status({ entries: 0 }), null]) {
    answer(none);
    const { unmount } = render(<Changes />);
    await screen.findByText('No changes yet.');
    await vi.waitFor(() => expect(calls().some(([command]) => command === 'edit_log_status')).toBe(true));
    expect(screen.queryByRole('button', { name: 'Export full log' })).toBeNull();
    unmount();
  }
});

test('an altered log and changes missing from it are both said', async () => {
  answer(status({ brokenAt: 1, failedWrites: 2 }));
  render(<Changes />);
  const alerts = await screen.findAllByRole('alert');
  expect(alerts.map((alert) => alert.textContent)).toEqual([
    'The full log was altered outside FM Lens, from entry 2.',
    "2 changes couldn't be saved to the full log.",
  ]);
});

test('an export that fails says why, and can be tried again', async () => {
  const failure: Failure = { code: 'export.failed', message: 'disk full', params: { reason: 'disk full' } };
  answer(status(), async () => { throw failure; });
  render(<Changes />);
  const button = await screen.findByRole('button', { name: 'Export full log' });
  await userEvent.click(button);
  expect((await screen.findByRole('alert')).textContent).toBe("Couldn't save the file: disk full");
  expect((button as HTMLButtonElement).disabled).toBe(false);
  expect(calls().some(([command]) => command === 'show_export')).toBe(false);
});
