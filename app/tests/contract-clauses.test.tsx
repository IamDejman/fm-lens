import { expect, test } from "vitest";
import { mockInvoke } from "../src/dev/mock";
import type { LoggedChange, PlayerDetails, PlayerPage } from "../src/types";

const read = async (uid: number) => (await mockInvoke<PlayerDetails>("player_details", { uid })).contract?.clauses;

test("a removed clause cannot be edited or removed again after another clause moves into its row", async () => {
  const page = await mockInvoke<PlayerPage>("search_players", { query: "", limit: 50 });
  const uid = page.rows.find((row) => row.contractExpires !== null)!.uid;
  const original = (await read(uid))!;
  const expected = original[0]!;
  const removed = await mockInvoke<LoggedChange>("remove_clause", { uid, expected });
  try {
    const shifted = await read(uid);
    expect(shifted?.[0]).toEqual({ ...original[1], index: 0 });
    await expect(mockInvoke("change_clause", { uid, expected, amount: 25 })).rejects.toMatchObject({ code: "move.changed" });
    await expect(mockInvoke("remove_clause", { uid, expected })).rejects.toMatchObject({ code: "move.changed" });
    expect(await read(uid)).toEqual(shifted);
  } finally {
    await mockInvoke("undo_change", { id: removed.id });
  }
  expect(await read(uid)).toEqual(original);
  const changed = await mockInvoke<LoggedChange>("change_clause", { uid, expected, amount: 25 });
  try {
    await expect(mockInvoke("remove_clause", { uid, expected })).rejects.toMatchObject({ code: "move.changed" });
    expect((await read(uid))?.[0]?.amount).toBe(25);
  } finally {
    await mockInvoke("undo_change", { id: changed.id });
  }
  expect(await read(uid)).toEqual(original);
});

test("undo refuses a later edit to another clause until that change is reversed", async () => {
  const page = await mockInvoke<PlayerPage>("search_players", { query: "", limit: 50 });
  const uid = page.rows.find((row) => row.contractExpires !== null)!.uid;
  const original = (await read(uid))!;
  const edit = (index: number, amount: number) =>
    mockInvoke<LoggedChange>("change_clause", { uid, expected: original[index], amount });
  const first = await edit(0, 25);
  const second = await edit(1, 50);
  try {
    await expect(mockInvoke("undo_change", { id: first.id })).rejects.toMatchObject({ code: "move.changed" });
    expect((await read(uid))!.slice(0, 2).map((clause) => clause.amount)).toEqual([25, 50]);
  } finally {
    await mockInvoke("undo_change", { id: second.id });
    await mockInvoke("undo_change", { id: first.id });
  }
  expect(await read(uid)).toEqual(original);
});

test("a bonus amount changes where it still pays what was shown, and undo puts it back", async () => {
  const page = await mockInvoke<PlayerPage>("search_players", { query: "", limit: 200 });
  const bonuses = async (uid: number) => (await mockInvoke<PlayerDetails>("player_details", { uid })).contract?.competitionBonuses ?? [];
  let uid = 0;
  for (const row of page.rows) {
    if ((await bonuses(row.uid)).some((bonus) => bonus.amount !== null)) {
      uid = row.uid;
      break;
    }
  }
  const before = (await bonuses(uid))[0]!;
  const args = { uid, index: before.index, key: before.key, expected: before.amount, amount: 123_000 };
  const changed = await mockInvoke<LoggedChange>("change_bonus", args);
  expect(changed).toMatchObject({ field: "bonus", old: before.amount, new: 123_000 });
  expect((await bonuses(uid))[0]?.amount).toBe(123_000);
  await expect(mockInvoke("change_bonus", args)).rejects.toMatchObject({ code: "move.changed" });
  await mockInvoke("undo_change", { id: changed.id });
  expect((await bonuses(uid))[0]).toEqual(before);
});
