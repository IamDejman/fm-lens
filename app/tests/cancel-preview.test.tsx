import { expect, test, vi } from "vitest";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { CancelTransferButton } from "../src/ReleaseDialog";
import { call } from "../src/api";

vi.mock("../src/api", () => ({ inTauri: false, call: vi.fn(), watchCommands: vi.fn() }));

test("confirmation shows all refreshed offers and submits only the reviewed preview", async () => {
  const user = userEvent.setup();
  const player = { uid: 7, name: "Test player", club: "Old destination", clubUid: 5 };
  vi.mocked(call).mockResolvedValueOnce({
    id: 33, uid: 7,
    transfers: [
      { offer: 12, clubUid: 6, club: "West", joins: { year: 2028, month: 7, day: 1 }, undoable: true },
      { offer: 13, clubUid: 9, club: "East", joins: { year: 2029, month: 1, day: 1 }, undoable: false },
    ],
  }).mockResolvedValueOnce([]);
  render(<CancelTransferButton player={player} />);
  await user.click(screen.getByRole("button", { name: "Cancel transfer" }));
  const dialog = within(screen.getByRole("dialog"));
  expect(await dialog.findByText("West")).toBeTruthy();
  expect(dialog.getByText("East")).toBeTruthy();
  expect(dialog.queryByText("Old destination")).toBeNull();
  expect(dialog.getAllByText(/can't be undone/)).toHaveLength(1);
  await user.click(dialog.getByRole("button", { name: "Cancel transfer" }));
  expect(call).toHaveBeenCalledWith("cancel_future_transfers", { uid: 7, preview: 33 });
});
