import { expect, test, vi } from "vitest";
import * as editing from "../src/editing";
import { fieldTable, forgetFieldTables } from "../src/fieldTables";
import { mockInvoke } from "../src/dev/mock";
import type { EditField } from "../src/types";

test("the FA Cup goal opens and closes independently of priority within one connection", async () => {
  const fields = await mockInvoke<EditField[]>("edit_fields", { entity: "club", uid: 500 });
  const goal = fields.find((field) => field.key.startsWith("goal.1301426."))!;
  const priority = fields.find((field) => field.key.startsWith("importance.1301426."))!;
  expect(goal.choices).toEqual([1, 33]);
  expect(priority).toBeDefined();
  forgetFieldTables();
  vi.spyOn(editing, "editFields")
    .mockResolvedValueOnce([priority])
    .mockResolvedValueOnce([priority, goal])
    .mockResolvedValueOnce([priority]);
  expect(await fieldTable("club")).toEqual([priority]);
  expect(await fieldTable("club")).toEqual([priority, goal]);
  expect(await fieldTable("club")).toEqual([priority]);
});
