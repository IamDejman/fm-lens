import { beforeEach, expect, test } from 'vitest';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import App from '../src/App';
import { rememberEmail } from '../src/emailGiven';

// Past the first screen, which asks for an email address.
beforeEach(() => rememberEmail());

// The dialog is not in a menu, so its own button gets focus back, however it is closed.
test.each(['Report a problem', 'Wishlist'])('%s gives focus back to its button once its dialog is closed', async (name) => {
  render(<App />);
  const button = screen.getByRole('button', { name });
  await userEvent.click(button);
  expect(screen.getByRole('dialog', { name }).contains(document.activeElement)).toBe(true);
  await userEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(document.activeElement).toBe(button);
  await userEvent.click(button);
  await userEvent.keyboard('{Escape}');
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(document.activeElement).toBe(button);
});
