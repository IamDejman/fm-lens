import { beforeEach, expect, test, vi } from 'vitest';
import { act, renderHook, waitFor } from '@testing-library/react';

const { check, call } = vi.hoisted(() => ({ check: vi.fn(), call: vi.fn() }));
vi.mock('@tauri-apps/plugin-updater', () => ({ check }));
vi.mock('../src/api', () => ({ inTauri: true, call, watchCommands: () => () => {} }));
vi.mock('../src/usage', () => ({ track: vi.fn() }));

const VERSION = '9.9.9';
const READY = { phase: 'ready', version: VERSION };

/** A newer version, as the updater's `check` answers with one. */
const newer = () => ({ rid: 7, version: VERSION, download: vi.fn(async () => {}), install: vi.fn(async () => {}), downloadAndInstall: vi.fn(async () => {}) });

/** The hook as a window opens with it on macOS or Windows: update.ts keeps what it found, so each test loads it anew. */
async function opened(mac: boolean) {
  vi.resetModules();
  vi.doMock('../src/keys', () => ({ MAC: mac }));
  const { useUpdate } = await import('../src/update');
  return renderHook(() => useUpdate());
}

const calls = (command: string) => call.mock.calls.filter(([name]) => name === command);

beforeEach(() => {
  check.mockReset();
  call.mockReset();
  call.mockImplementation(async (command: string) => command === 'can_self_update');
});

test('on macOS an update waits for Relaunch, and never replaces the app while it runs', async () => {
  const found = newer();
  check.mockResolvedValue(found);
  const { result } = await opened(true);
  await waitFor(() => expect(result.current.update).toEqual(READY));
  expect(calls('download_update')).toEqual([['download_update', { rid: 7, timeout: 600_000 }]]);
  expect(found.downloadAndInstall).not.toHaveBeenCalled();
  expect(found.install).not.toHaveBeenCalled();
  expect(calls('restart_app')).toHaveLength(0);
  act(() => result.current.relaunch(VERSION));
  expect(calls('restart_app')).toHaveLength(1);
});

test('an update that cannot be put in place says why, and can be tried again', async () => {
  check.mockResolvedValue(newer());
  const { result } = await opened(true);
  await waitFor(() => expect(result.current.update).toEqual(READY));
  call.mockRejectedValueOnce('No space left on device');
  act(() => result.current.relaunch(VERSION));
  await waitFor(() => expect(result.current.update).toEqual({ phase: 'failed', version: VERSION, reason: 'No space left on device' }));
  await act(() => result.current.checkNow());
  expect(result.current.update).toEqual(READY);
  expect(calls('download_update')).toHaveLength(1);
});

test('a download that fails is reported, and no update waits', async () => {
  check.mockResolvedValue(newer());
  call.mockImplementation(async (command: string) => {
    if (command === 'download_update') throw 'timed out';
    return true;
  });
  const { result } = await opened(true);
  await waitFor(() => expect(result.current.update).toEqual({ phase: 'failed', version: VERSION, reason: 'timed out' }));
});

test('on Windows the installer runs on Relaunch', async () => {
  const found = newer();
  check.mockResolvedValue(found);
  const { result } = await opened(false);
  await waitFor(() => expect(result.current.update).toEqual(READY));
  expect(found.download).toHaveBeenCalledTimes(1);
  expect(found.install).not.toHaveBeenCalled();
  act(() => result.current.relaunch(VERSION));
  expect(found.install).toHaveBeenCalledTimes(1);
  expect(calls('download_update').concat(calls('restart_app'))).toHaveLength(0);
});
