import { expect, test } from "vitest";
import { mockInvoke } from "../src/dev/mock";
import { knownFormationName } from "../src/formationNames";
import type { ApplyReport, EditField, StaffDetails, StaffPage } from "../src/types";

test("the two 5-2-3 DM Wide IDs share a name and an unidentified formation stays unnamed", () => {
  expect(knownFormationName(68)).toBe("5-2-3 DM Wide");
  expect(knownFormationName(35)).toBe(knownFormationName(68));
  expect(knownFormationName(69)).toBeUndefined();
});

test("an existing knowledge level follows the nation through a change, stale refusal and undo", async () => {
  const page = await mockInvoke<StaffPage>("search_staff", { query: "", filter: {}, limit: 1 });
  const uid = page.rows[0]!.uid;
  const staff = { entity: "staff", uid };
  const field = "knowledge.769";
  const fields = await mockInvoke<EditField[]>("edit_fields", staff);
  expect(fields.find((f) => f.key === field)).toMatchObject({ mass: false, min: 1, max: 100 });
  const read = async () => (await mockInvoke<StaffDetails>("staff_details", { uid })).knowledge;
  const before = await read();
  const expected = before.find((entry) => entry.nationUid === 769)!.level;
  const apply = (value: number) => mockInvoke<ApplyReport>("apply_edits", { ...staff, edits: [{ field, expected, value }] });
  const result = await apply(95);
  expect(result.applied).toHaveLength(1);
  try {
    expect((await apply(75)).failed).toHaveLength(1);
    expect(await read()).toEqual(before.map((entry) => entry.nationUid === 769 ? { ...entry, level: 95 } : entry));
  } finally {
    await mockInvoke("undo_change", { id: result.applied[0]!.id });
  }
  expect(await read()).toEqual(before);
});
