import { beforeEach, expect, test, vi } from 'vitest';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { SquadTab } from '../src/SquadTab';
import { EditorContext, NO_GAME_ACTIONS } from '../src/useProfileEditing';
import { call } from '../src/api';
import { mockInvoke } from '../src/dev/mock';
import type { ClubTeam, FieldValues, LoggedChange, MassReport, PlayerSummary } from '../src/types';
vi.mock('../src/api', () => ({ inTauri: false, call: vi.fn(), watchCommands: vi.fn() }));
beforeEach(() => { vi.mocked(call).mockImplementation(mockInvoke); });

const PANEL = { id: 'squad-panel', labelledBy: 'squad-tab' };

const values = (uid: number) => mockInvoke<FieldValues>('read_values', { entity: 'player', uid });
const log = () => mockInvoke<LoggedChange[]>('change_log');

/** A fixture club with players, and its first team. */
const club = async () => {
  const found = await mockInvoke<{ rows: PlayerSummary[] }>('search_players', { query: '', limit: 500 });
  const uid = found.rows.find((player) => player.clubUid !== null)!.clubUid!;
  const [team] = await mockInvoke<ClubTeam[]>('club_squads', { uid });
  expect(team.players.length).toBeGreaterThan(0);
  return { uid, team };
};

const act = (uid: number, action: string) => mockInvoke<MassReport>('team_action', { club: uid, team: 0, action });

test('Min morale takes the whole team to 1 and Max morale back to 20', async () => {
  const { uid, team } = await club();
  expect((await act(uid, 'minMorale')).failed).toEqual([]);
  for (const player of team.players) {
    expect((await values(player.uid)).morale).toBe(1);
  }
  await act(uid, 'maxMorale');
  for (const player of team.players) {
    expect((await values(player.uid)).morale).toBe(20);
  }
});

test('Min happiness and Min fitness take mood and fitness to the bottom, and Refresh fitness rests the team again', async () => {
  const { uid, team } = await club();
  expect((await act(uid, 'minHappiness')).failed).toEqual([]);
  expect((await act(uid, 'minFitness')).failed).toEqual([]);
  for (const player of team.players) {
    expect(await values(player.uid)).toMatchObject({
      morale: 1,
      'contract.happiness': -100,
      'contract.playing_time_happiness': -100,
      condition: 0,
      match_sharpness: 0,
      jadedness: 1000,
    });
  }
  await act(uid, 'refresh');
  expect(await values(team.players[0].uid)).toMatchObject({ condition: 10_000, match_sharpness: 10_000, jadedness: -500 });
});

// Attributes are stored as shown × 5.
test('Min attributes takes every attribute to its worst', async () => {
  const { uid, team } = await club();
  const report = await act(uid, 'minAttributes');
  expect(report.failed).toEqual([]);
  const now = await values(team.players[0].uid);
  expect(now['attribute.finishing']).toBe(5);
  expect(now['attribute.injury_proneness']).toBe(100);
  expect(now['attribute.dirtiness']).toBe(100);
});

test('Min tactics and Min cohesion log a fall to 0 for each player and do nothing a second time', async () => {
  const { uid, team } = await club();
  for (const [action, field] of [['minTactics', 'tactics'], ['minCohesion', 'cohesion']] as const) {
    await act(uid, action.replace('min', 'max'));
    const report = await act(uid, action);
    expect(report.failed).toEqual([]);
    // A fixture player the game has given no familiarity with the club has nothing to lower.
    expect(report.applied).toBeGreaterThan(team.players.length / 2);
    const mine = (await log()).filter((change) => change.batch === report.batch);
    expect(mine).toHaveLength(report.applied);
    expect(mine.every((change) => change.field === field && change.old === 100 && change.new === 0)).toBe(true);
    expect((await act(uid, action)).applied).toBe(0);
  }
});

test('the More menu lists the Max actions, then the Min ones, and Min attributes asks first', async () => {
  const { uid } = await club();
  render(
    <EditorContext.Provider
      value={{
        editable: true,
        readOnlyNote: '',
        onEdited() {},
        gameActions: { ...NO_GAME_ACTIONS, maxTactics: true, minTactics: true },
        injuryKinds: async () => [],
        gameDate: null,
        openPlayer() {},
        openStaff() {},
        findSimilar() {},
      }}
    >
      <SquadTab clubUid={uid} version={0} panel={PANEL} />
    </EditorContext.Provider>,
  );
  await userEvent.click(await screen.findByRole('button', { name: 'More' }));
  const names = (await screen.findAllByRole('menuitem')).map((item) => item.textContent);
  expect(names).toEqual([
    'Max morale',
    'Max tactics',
    'Max cohesion',
    'Max attributes…',
    'Min morale',
    'Min happiness',
    'Min fitness',
    'Min tactics',
    'Min cohesion',
    'Min attributes…',
  ]);

  await userEvent.click(screen.getByRole('menuitem', { name: 'Min attributes…' }));
  const asked = () => vi.mocked(call).mock.calls.filter(([command]) => command === 'team_action');
  expect(asked()).toEqual([]);
  const dialog = await screen.findByRole('alertdialog');
  await userEvent.click(within(dialog).getByRole('button', { name: 'Min attributes' }));
  expect(asked()).toEqual([['team_action', { club: uid, team: 0, action: 'minAttributes' }]]);
});
