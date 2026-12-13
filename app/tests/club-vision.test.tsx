import { expect, test } from "vitest";
import { mockInvoke } from "../src/dev/mock";
import type { ClubDetails, EditField } from "../src/types";

test("the board's two signing targets are readable but never offered as writable fields", async () => {
  const club = { entity: "club", uid: 500 };
  const details = await mockInvoke<ClubDetails>("club_details", { uid: club.uid });
  expect(details.vision).toEqual([
    { kind: 0x69, value: 18, start: 20270608 },
    { kind: 0x68, value: 23, start: 20270608 },
  ]);
  const fields = await mockInvoke<EditField[]>("edit_fields", club);
  expect(fields.some((f) => f.key.startsWith("vision."))).toBe(false);
  const values = await mockInvoke<Record<string, number>>("read_values", club);
  expect(Object.keys(values).some((key) => key.startsWith("vision."))).toBe(false);
  expect((await mockInvoke<ClubDetails>("club_details", { uid: 507 })).vision).toBeNull();
});
