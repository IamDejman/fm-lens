import { beforeEach, expect, test, vi } from 'vitest';
import { fireEvent, render, screen, within } from '@testing-library/react';
import { CompetitionBrowser } from '../src/CompetitionBrowser';
import { EditorContext, NO_GAME_ACTIONS, type EditorState } from '../src/useProfileEditing';
import { call } from '../src/api';
import { mockInvoke } from '../src/dev/mock';
import type { CompetitionPage, CompetitionRule } from '../src/types';
vi.mock('../src/api', () => ({ inTauri: false, call: vi.fn(), watchCommands: vi.fn() }));

const editor: EditorState = {
  editable: true,
  readOnlyNote: '',
  onEdited() {},
  gameActions: NO_GAME_ACTIONS,
  injuryKinds: async () => [],
  gameDate: null,
  openPlayer() {},
  openStaff() {},
  findSimilar() {},
};
const LABEL = 'Substitutions allowed';
const FIELD = 'Substitutions';

/** Opens the profile of a competition whose rules can be set, with `rules` as what its season gives. */
const openCompetition = async (rules: CompetitionRule[]) => {
  const page = await mockInvoke<CompetitionPage>('search_competitions', { query: '', offset: 0, limit: 50 });
  const competition = page.rows.find((row) => row.uid % 10 === 0)!;
  vi.mocked(call).mockImplementation(async (command: string, args?: Record<string, unknown>) =>
    command === 'competition_rules' ? rules : mockInvoke(command, args),
  );
  render(
    <EditorContext.Provider value={editor}>
      <CompetitionBrowser version={0} active />
    </EditorContext.Provider>,
  );
  const [cell] = await screen.findAllByText(competition.name);
  fireEvent.click(cell);
  await screen.findByText('Reputation', { selector: 'dt' });
};

beforeEach(() => {
  vi.mocked(call).mockReset();
  // jsdom has no CSS.escape, which the editor uses to focus the clicked value's input.
  vi.stubGlobal('CSS', { escape: (value: string) => value });
});

test('a cup, whose season gives no substitutions, still opens them for editing', async () => {
  await openCompetition([{ key: 'level', value: 0 }]);
  fireEvent.click(await screen.findByRole('button', { name: `Edit ${FIELD}` }));
  const input = await screen.findByRole('combobox', { name: FIELD });
  expect(within(input).getByRole('option', { name: 'Default' })).toBeTruthy();
});

test('a league keeps the one row its season fills', async () => {
  await openCompetition([{ key: 'subs_allowed', value: 5 }]);
  await screen.findByRole('button', { name: `Edit ${FIELD}` });
  expect(screen.getAllByText(LABEL, { selector: 'dt' })).toHaveLength(1);
});
