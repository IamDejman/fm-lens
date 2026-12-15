import { expect, test } from "vitest";
import { mockInvoke } from "../src/dev/mock";
import { fieldLabel } from "../src/labels";
import type { ApplyReport, ClubDetails, EditField } from "../src/types";

test("extra places are scoped to the managed club, checked against the baseline and reversible", async () => {
  const club = { entity: "club", uid: 500 };
  const read = async (uid: number) => (await mockInvoke<ClubDetails>("club_details", { uid })).staffPlaces;
  const before = await read(500);
  expect(before).toHaveLength(6);
  expect(await read(507)).toBeNull();
  const field = "places.scouts.42";
  expect(fieldLabel("club", field)).toBe("Scouts");
  const fields = await mockInvoke<EditField[]>("edit_fields", club);
  expect(fields.find((f) => f.key === field)).toMatchObject({ mass: false, min: 0, max: 15 });
  const apply = (value: number) => mockInvoke<ApplyReport>("apply_edits", { ...club, edits: [{ field, expected: 0, value }] });
  expect((await apply(16)).failed).toHaveLength(1);
  const result = await apply(1);
  expect(result.applied).toHaveLength(1);
  try {
    expect((await apply(2)).failed).toHaveLength(1);
    expect(await read(500)).toEqual(before!.map((row) => row.key === field ? { ...row, extra: 1 } : row));
  } finally {
    await mockInvoke("undo_change", { id: result.applied[0]!.id });
  }
  expect(await read(500)).toEqual(before);
});
