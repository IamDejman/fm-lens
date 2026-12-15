import { expect, test } from "vitest";
import { choiceLabel, fieldLabel } from "../src/labels";
import { mockInvoke } from "../src/dev/mock";
import type { ApplyReport, ClubDetails, EditField } from "../src/types";

test("board edits are tied to the current manager, date and objective", async () => {
  const club = { entity: "club", uid: 500 };
  const read = async () => (await mockInvoke<ClubDetails>("club_details", club)).vision;
  const before = await read();
  expect(before).toHaveLength(5);
  const fields = await mockInvoke<EditField[]>("edit_fields", club);
  const values = await mockInvoke<Record<string, number>>("read_values", club);
  const other = await mockInvoke<Record<string, number>>("read_values", { ...club, uid: 507 });
  expect(Object.keys(other).some((key) => key.startsWith("vision."))).toBe(false);
  for (const [index, value] of [19, 22, 33, 31, 3].entries()) {
    const row = before![index]!;
    const field = row.key!;
    expect(values[field]).toBe(row.value);
    const def = fields.find((f) => f.key === field)!;
    expect(def.mass).toBe(false);
    const apply = (expected: number, value: number) => mockInvoke<ApplyReport>("apply_edits", {
      ...club, edits: [{ field, expected, value }],
    });
    expect((await apply(row.value, def.max + 1)).failed).toHaveLength(1);
    const result = await apply(row.value, value);
    expect(result.applied).toHaveLength(1);
    try {
      expect(await read()).toEqual(before!.map((t) => t.key === field ? { ...t, value } : t));
      expect((await apply(row.value, row.value)).failed).toHaveLength(1);
    } finally {
      await mockInvoke("undo_change", { id: result.applied[0]!.id });
    }
    expect(await read()).toEqual(before);
  }
});

test("the change history distinguishes contract length from the four age thresholds", () => {
  const keys = ["future", "firstTeam", "oneYear", "twoYears", "minimum"];
  expect(keys.map((name) => fieldLabel("club", `vision.${name}.20270608.42`))).toEqual([
    "Future signings under",
    "First-team signings under",
    "One-year contracts over age",
    "Two-year contracts over age",
    "Minimum first-team deal (years)",
  ]);
});

test("a competition goal and its priority can be applied and undone independently", async () => {
  const club = { entity: "club", uid: 500 };
  const read = async () => (await mockInvoke<ClubDetails>("club_details", club)).board!.find((item) => item.goalKey)!;
  const before = await read();
  const fields = await mockInvoke<EditField[]>("edit_fields", club);
  expect(fields.find((f) => f.key === before.goalKey)).toMatchObject({ choices: [1, 33], mass: false });
  const result = await mockInvoke<ApplyReport>("apply_edits", {
    ...club, edits: [
      { field: before.goalKey, expected: 33, value: 1 },
      { field: before.priorityKey, expected: 1, value: 7 },
    ],
  });
  expect(result.failed).toEqual([]);
  expect(await read()).toEqual({ ...before, goal: 1, priority: 7 });
  await mockInvoke("undo_change", { id: result.applied[0]!.id });
  expect(await read()).toEqual({ ...before, priority: 7 });
  await mockInvoke("undo_change", { id: result.applied[1]!.id });
  expect(await read()).toEqual(before);
});

test("league and cup goals use different board choices", async () => {
  const club = { entity: "club", uid: 500 };
  const fields = await mockInvoke<EditField[]>("edit_fields", club);
  const labels = (prefix: string) => {
    const field = fields.find((f) => f.key.startsWith(prefix))!;
    return field.choices!.map((code) => choiceLabel(field.key, code));
  };
  expect(labels("goal.11.")).toEqual(["Win", "Top half", "Mid-table", "Avoid relegation", "Attempt to avoid relegation"]);
  expect(labels("goal.1301426.")).toEqual(["Win", "Be competitive"]);
  expect(labels("goal.1301394.")).toEqual(["Win", "Challenge for the title", "Reach the latter stages"]);
});

test("competition edits name the competition and preserve unknown IDs", () => {
  expect(fieldLabel("club", "goal.1301426.20280916.20290530.42")).toBe("FA Cup · Goal");
  expect(fieldLabel("club", "importance.11.20280812.20290530.42")).toBe("Premier League · Priority");
  expect(fieldLabel("club", "importance.999.20280812.20290530.42")).toBe("#999 · Priority");
});

test("FA Cup stage goals stay distinct from league and European goals", () => {
  const key = "goal.1301426.20280916.20290428.42.stage";
  expect(fieldLabel("club", key)).toBe("FA Cup · Goal");
  expect(choiceLabel(key, 9)).toBe("Challenge for the FA Cup");
  expect(choiceLabel(key, 10)).toBe("Reach the latter stages");
  expect(choiceLabel("goal.1301394.20280704.20290530.42", 9)).toBe("Challenge for the title");
});

test("an objective can be removed, added back and settled, and none of it undone", async () => {
  const club = { entity: "club", uid: 500 };
  const read = async () => await mockInvoke<ClubDetails>("club_details", club);
  const before = (await read()).vision!;
  const row = before.find((t) => t.kind === 0x51)!;
  const removed = await mockInvoke<{ field: string; new: number; permanent?: boolean }>("remove_objective", {
    uid: 500, id: row.objective, name: "oneYear",
  });
  expect(removed).toMatchObject({ field: "objective.oneYear", new: -1, permanent: true });
  expect(fieldLabel("club", removed.field)).toBe("One-year contracts over age");
  expect((await read()).vision!.some((t) => t.kind === 0x51)).toBe(false);
  await expect(mockInvoke("remove_objective", { uid: 500, id: row.objective, name: "oneYear" })).rejects.toMatchObject({
    code: "objective.changed",
  });
  await mockInvoke("add_objective", { uid: 500, kind: 0x51, value: 34, priority: 5, name: "oneYear" });
  expect((await read()).vision).toEqual(before);
  await expect(mockInvoke("add_objective", { uid: 500, kind: 0x51, value: 34, priority: 5, name: "oneYear" })).rejects
    .toMatchObject({ code: "objective.notAllowed" });
  const cup = (await read()).board!.find((item) => item.goal !== null)!;
  const settled = await mockInvoke<{ field: string; new: number }>("settle_objective", {
    uid: 500, id: cup.objective, status: 2, name: cup.name,
  });
  expect(settled).toMatchObject({ field: `settled.${cup.name}`, new: 2 });
  expect(fieldLabel("club", settled.field)).toBe(cup.name);
  expect((await read()).board!.some((item) => item.priorityKey === cup.priorityKey)).toBe(false);
});
