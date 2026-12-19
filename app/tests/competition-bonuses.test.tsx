import { expect, test } from 'vitest';
import { fireEvent, render, screen, within } from '@testing-library/react';
import { ClauseList } from '../src/ClauseList';
import { EditorContext, NO_GAME_ACTIONS } from '../src/useProfileEditing';
import type { Clause, CompetitionBonus } from '../src/types';

const appearance: Clause = { index: 0, kind: 32, amount: 68_998, condition: null };

function group(clauses: Clause[], bonuses: CompetitionBonus[], room = 0) {
  render(<EditorContext.Provider value={{ editable: true, readOnlyNote: '', onEdited() {}, gameActions: NO_GAME_ACTIONS, injuryKinds: async () => [], gameDate: null, openPlayer() {}, openStaff() {} }}>
    <ClauseList uid={1} name="Declan Rice" clauses={clauses} room={room} start={{ year: 2027, month: 7, day: 4 }} end={{ year: 2030, month: 6, day: 30 }} bonuses={bonuses} />
  </EditorContext.Provider>);
}

test('competition bonuses are listed under the clauses, by competition, with their amounts', () => {
  group([appearance], [
    { index: 0, key: 637, competition: 'Premier League', amount: 850_975 },
    { index: 1, key: 9_999, competition: null, amount: null },
  ]);
  const terms = screen.getAllByRole('term').map((term) => term.textContent);
  expect(terms).toEqual(['Appearance fee', 'Premier League bonus', 'Unknown competition bonus']);
  const row = screen.getByText('Premier League bonus').closest('div')!;
  expect(within(row).getByRole('definition').textContent).toBe('£850,975');
  // One without an amount still shows that it is there.
  expect(within(screen.getByText('Unknown competition bonus').closest('div')!).getByRole('definition').textContent).toBe('✓');
});

test('a contract with only competition bonuses does not say it has none', () => {
  group([], [{ index: 0, key: 637, competition: 'Premier League', amount: 850_975 }]);
  expect(screen.queryByText('No bonuses or clauses')).toBeNull();
  expect(screen.getByText('Premier League bonus')).toBeTruthy();
});

test('league conditions distinguish the target competition and fall back when unresolved', () => {
  const league = { key: 7, competition: 'Premier League', amount: 416562 };
  group([], [
    { ...league, index: 0, condition: 'win' },
    { ...league, index: 1, condition: 'avoidRelegation' },
    { ...league, index: 2, condition: 'qualify', qualification: 'UEFA Champions League' },
    { ...league, index: 3, condition: 'qualify' },
  ]);
  expect(screen.getAllByRole('term').map((term) => term.textContent)).toEqual([
    'Win Premier League', 'Avoid relegation from Premier League',
    'Qualify for UEFA Champions League via Premier League', 'Premier League bonus',
  ]);
});

test('reaching the league phase is distinct from winning the cup', () => {
  group([], [{ index: 0, key: 2945, competition: 'UEFA Conference League', condition: 'leaguePhase', amount: 107378 }]);
  const row = screen.getByText('Reach the UEFA Conference League league phase').closest('div')!;
  expect(within(row).getByRole('definition').textContent).toBe('£107,378');
});

test('promotion names the source league', () => {
  group([], [{ index: 0, key: 8, competition: 'Sky Bet Championship', condition: 'promotion', amount: 300000 }]);
  const row = screen.getByText('Promotion from Sky Bet Championship').closest('div')!;
  expect(within(row).getByRole('definition').textContent).toBe('£300,000');
});

test('the contract dialog separates percent and year limits and keeps unknown clauses read-only', async () => {
  group([
    { index: 0, kind: 3, amount: null, condition: 10 },
    { index: 1, kind: 22, amount: null, condition: 1 },
    { index: 2, kind: 56, amount: 36312892, condition: null },
  ], []);
  fireEvent.click(screen.getByRole('button', { name: 'Change' }));
  const dialog = within(await screen.findByRole('dialog'));
  const check = (label: RegExp, valid: string, invalid: string) => {
    const input = dialog.getByRole('textbox', { name: label });
    const save = within(input.closest('li')!).getByRole('button', { name: 'Save' }) as HTMLButtonElement;
    for (const value of ['0', '1e0', invalid]) {
      fireEvent.change(input, { target: { value } });
      expect(input.getAttribute('aria-invalid')).toBe('true');
      expect(save.disabled).toBe(true);
    }
    fireEvent.change(input, { target: { value: valid } });
    expect(save.disabled).toBe(false);
  };
  check(/Yearly wage rise/, '100', '101');
  check(/Optional contract extension/, '3', '4');
  const unknown = within(dialog.getByText('£36,312,892').closest('li')!);
  expect(unknown.queryByRole('button')).toBeNull();
  expect(unknown.queryByRole('textbox')).toBeNull();
});

test('a release clause shows the day it runs out, and the dialog offers the kinds the contract lacks', () => {
  // 578 days after 4 Jul 2027.
  group([{ index: 0, kind: 0, amount: 5_000_000, condition: 578 }, appearance], [], 1);
  const row = screen.getByText('Minimum fee release clause').closest('div')!;
  expect(within(row).getByRole('definition').textContent).toBe('£5,000,000, expires 1 Feb 2029');
  fireEvent.click(screen.getByRole('button', { name: 'Change' }));
  const dialog = screen.getByRole('dialog');
  const expiry = within(dialog).getByLabelText('Expiry date of Minimum fee release clause') as HTMLInputElement;
  expect(expiry.value).toBe('2029-02-01');
  const kinds = within(within(dialog).getByLabelText('Clause to add')).getAllByRole('option').map((o) => o.textContent);
  expect(kinds).not.toContain('Minimum fee release clause');
  expect(kinds).not.toContain('Appearance fee');
  expect(kinds).toContain('Goal bonus');
});

test('a bonus with an amount can be changed in the dialog, and one without cannot', () => {
  group([], [
    { index: 0, key: 637, competition: 'Premier League', amount: 850_975 },
    { index: 1, key: 9_999, competition: null, amount: null },
  ]);
  fireEvent.click(screen.getByRole('button', { name: 'Change' }));
  const dialog = within(screen.getByRole('dialog'));
  const input = dialog.getByLabelText('Amount of Premier League bonus') as HTMLInputElement;
  const save = within(input.closest('li')!).getByRole('button', { name: 'Save' }) as HTMLButtonElement;
  expect(input.value).toBe('850975');
  expect(save.disabled).toBe(true);
  fireEvent.change(input, { target: { value: '0' } });
  expect(save.disabled).toBe(true);
  fireEvent.change(input, { target: { value: '900000' } });
  expect(save.disabled).toBe(false);
  const fixed = within(dialog.getByText('Unknown competition bonus').closest('li')!);
  expect(fixed.queryByRole('textbox')).toBeNull();
  expect(fixed.queryByRole('button')).toBeNull();
});

test('a bonus with choices takes another condition, and one without keeps its own', () => {
  group([], [
    { index: 0, key: 7, competition: 'Premier League', condition: 'win', choices: ['win', 'avoidRelegation'], amount: 416_562 },
    { index: 1, key: 2945, competition: 'UEFA Conference League', condition: 'leaguePhase', amount: 107_378 },
  ]);
  fireEvent.click(screen.getByRole('button', { name: 'Change' }));
  const dialog = within(screen.getByRole('dialog'));
  const condition = dialog.getByLabelText('Condition of Win Premier League') as HTMLSelectElement;
  const save = within(condition.closest('li')!).getByRole('button', { name: 'Save' }) as HTMLButtonElement;
  expect(within(condition).getAllByRole('option').map((o) => o.textContent)).toEqual(['Win', 'Avoid relegation']);
  expect(save.disabled).toBe(true);
  fireEvent.change(condition, { target: { value: 'avoidRelegation' } });
  expect(save.disabled).toBe(false);
  const fixed = within(dialog.getByText('Reach the UEFA Conference League league phase').closest('li')!);
  expect(fixed.queryByRole('combobox')).toBeNull();
});

test('the two dated kinds show their day and stay read-only', () => {
  // 578 days after 4 Jul 2027.
  group([{ index: 0, kind: 58, amount: null, condition: 578 }], []);
  expect(screen.getByRole('definition').textContent).toBe('expires 1 Feb 2029');
  fireEvent.click(screen.getByRole('button', { name: 'Change' }));
  const row = within(within(screen.getByRole('dialog')).getByText('expires 1 Feb 2029').closest('li')!);
  expect(row.queryByRole('button')).toBeNull();
  expect(row.queryByRole('textbox')).toBeNull();
});
