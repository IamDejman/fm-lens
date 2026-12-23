import { beforeEach, expect, test, vi } from 'vitest';
import { act, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import App from '../src/App';
import { addMenuItems } from '../src/appMenu';
import { rememberEmail } from '../src/emailGiven';

// As in the app, which has an app menu, on the browser preview's data.
vi.mock('../src/api', async (original) => ({ ...(await original<typeof import('../src/api')>()), inTauri: true }));
vi.mock('../src/appMenu', () => ({ addMenuItems: vi.fn(async () => {}) }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }));

// Past the first screen, which asks for an email address, and the introduction, which opens over the page once the app
// has looked for the game.
beforeEach(() => {
  rememberEmail();
  localStorage.setItem('fmlens.tour', 'done');
  localStorage.setItem('fmlens.tour.exercise', 'done');
});

const button = (name: string) => screen.getByRole('button', { name });

/** Closes the dialog called `name`, which has focus, with its button `close`. */
async function close(name: string, close: string) {
  expect(screen.getByRole('dialog', { name }).contains(document.activeElement)).toBe(true);
  await userEvent.click(button(close));
  expect(screen.queryByRole('dialog')).toBeNull();
}

test.each([
  ['Report a problem', 'Report a problem', 'Cancel'],
  ['Wishlist', 'Wishlist', 'Cancel'],
  ['Support FM Lens', 'Say thanks', 'Done'],
])(
  '%s gives focus back to its button once its dialog is closed',
  async (name, title, done) => {
    render(<App />);
    const opener = button(name);
    await userEvent.click(opener);
    await close(title, done);
    expect(document.activeElement).toBe(opener);
    await userEvent.click(opener);
    await userEvent.keyboard('{Escape}');
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(document.activeElement).toBe(opener);
  },
);

test('Support FM Lens opened from Settings gives focus back to the gear', async () => {
  render(<App />);
  const gear = button('Settings');
  await userEvent.click(gear);
  const [inSettings] = screen.getAllByRole('button', { name: 'Support FM Lens' })
    .filter((support) => screen.getByRole('dialog', { name: 'Settings' }).contains(support));
  await userEvent.click(inSettings);
  await close('Say thanks', 'Done');
  expect(document.activeElement).toBe(gear);
});

test('Support FM Lens opened from the app menu gives focus back to what had it, even when chosen twice', async () => {
  render(<App />);
  const { onSupport } = vi.mocked(addMenuItems).mock.lastCall![0];
  const before = button('Wishlist');
  before.focus();
  act(onSupport);
  act(onSupport);
  await close('Say thanks', 'Done');
  expect(document.activeElement).toBe(before);
});
