import { useContext, useState } from "react";
import { expect, test, vi } from "vitest";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ClubBrowser } from "../src/ClubBrowser";
import { StadiumBrowser } from "../src/StadiumBrowser";
import { EditorContext } from "../src/useProfileEditing";
import type { ClubDetails, LoggedChange } from "../src/types";
import { mockInvoke } from "../src/dev/mock";

vi.mock("../src/api", async () => {
  const { mockInvoke } = await import("../src/dev/mock");
  return { inTauri: false, call: mockInvoke, watchCommands: vi.fn(() => () => {}) };
});

function Clubs() {
  const editor = useContext(EditorContext);
  const [reveal, setReveal] = useState<{ uid: number; query: string; overview: true } | null>(null);
  const openClubOverview = (uid: number) => setReveal({ uid, query: String(uid), overview: true });
  return (
    <EditorContext.Provider value={{ ...editor, openClubOverview }}>
      <ClubBrowser version={0} game={0} active reveal={reveal} />
    </EditorContext.Provider>
  );
}

test("a tenant opens the other club's overview even across a gender filter, then an affiliate by UID", async () => {
  const user = userEvent.setup();
  render(<Clubs />);
  await screen.findByRole("grid");
  await user.click(screen.getByRole("button", { name: "Filters" }));
  await user.selectOptions(screen.getByRole("combobox", { name: "Clubs to show" }), "women");
  await user.click(await screen.findByRole("row", { name: /Northbridge FC.*Women/ }));
  const summary = await screen.findByText("Clubs playing here");
  await user.click(summary);
  const tenants = within(summary.closest("details")!);
  await user.click(await tenants.findByRole("button", { name: "Northbridge FC" }));
  const heading = await screen.findByText("Affiliated clubs");
  const links = within(heading.closest("section")!);
  expect(links.getByText(/Annual fee.*100,000/)).toBeTruthy();
  expect(links.getByText(/Since.*2024/)).toBeTruthy();
  await user.click(links.getByRole("button", { name: /Kuzey Spor/ }));
  expect(await screen.findByRole("heading", { name: "Kuzey Spor" })).toBeTruthy();
  expect((await screen.findByRole("tab", { name: "Overview" })).getAttribute("aria-selected")).toBe("true");
});

test("stadium links distinguish identically named tenants and the owner", async () => {
  const user = userEvent.setup();
  const openClubOverview = vi.fn();
  function Grounds() {
    const editor = useContext(EditorContext);
    return (
      <EditorContext.Provider value={{ ...editor, openClubOverview }}>
        <StadiumBrowser version={0} active />
      </EditorContext.Provider>
    );
  }
  render(<Grounds />);
  await user.click(await screen.findByRole("row", { name: /Northbridge Park/ }));
  const tenants = within((await screen.findByText("Clubs")).parentElement!);
  await user.click(tenants.getByRole("button", { name: /Northbridge FC.*Women/ }));
  const owner = within(screen.getByText("Owner").parentElement!);
  await user.click(owner.getByRole("button", { name: "Northbridge FC" }));
  expect(openClubOverview.mock.calls).toEqual([[2_000_100_000], [500]]);
});

test("fixture affiliate identity survives renames on both sides", async () => {
  const details = () => mockInvoke<ClubDetails>("club_details", { uid: 500 });
  const link = (await details()).links[0]!;
  const source = await mockInvoke<LoggedChange>("rename_club", { uid: 500, name: "New name" });
  const target = await mockInvoke<LoggedChange>("rename_club", { uid: link.uid, name: "New affiliate" });
  try {
    expect((await details()).links).toMatchObject([{ uid: link.uid, name: "New affiliate" }]);
  } finally {
    await mockInvoke("undo_change", { id: target.id });
    await mockInvoke("undo_change", { id: source.id });
  }
});

test("club agreements keep duplicate types separate and hide missing lists", async () => {
  const user = userEvent.setup();
  render(<Clubs />);
  await screen.findByRole("grid");
  await user.click(screen.getByRole("button", { name: "Filters" }));
  await user.selectOptions(screen.getByRole("combobox", { name: "Clubs to show" }), "women");
  await user.click(await screen.findByRole("row", { name: /Northbridge FC.*Women/ }));
  const heading = await screen.findByRole("heading", { name: "Sponsorships" });
  const deals = within(heading.closest("section")!);
  expect(deals.getByText(/Continental competition.*31 Aug 2028/)).toBeTruthy();
  const membership = deals.getByText("Club membership");
  await user.click(membership);
  expect(within(membership.closest("details")!).getAllByText(/8,300/)).toHaveLength(2);
  expect(deals.getAllByText(/Shirt sleeve/)).toHaveLength(2);
  expect(deals.getByText(/Other.*2028/)).toBeTruthy();
  const first = deals.getByText(/Shirt sleeve.*2030/);
  await user.click(first);
  const agreement = within(first.closest("details")!);
  expect(agreement.getByText(/24,000/)).toBeTruthy();
  expect(agreement.getByText(/72,000/)).toBeTruthy();
  expect(deals.queryByRole("spinbutton")).toBeNull();
  const tenants = await screen.findByText("Clubs playing here");
  await user.click(tenants);
  await user.click(await within(tenants.closest("details")!).findByRole("button", { name: "Northbridge FC" }));
  await screen.findByText("Affiliated clubs");
  expect(screen.queryByRole("heading", { name: "Sponsorships" })).toBeNull();
});

test("club borrowing distinguishes original debt from payments and omits unavailable schedules", async () => {
  const user = userEvent.setup();
  render(<Clubs />);
  await screen.findByRole("grid");
  await user.click(screen.getByRole("button", { name: "Filters" }));
  await user.selectOptions(screen.getByRole("combobox", { name: "Clubs to show" }), "women");
  await user.click(await screen.findByRole("row", { name: /Northbridge FC.*Women/ }));
  const heading = await screen.findByRole("heading", { name: "Club loans" });
  const loans = within(heading.closest("section")!);
  const bank = loans.getByText(/Bank loan.*Original amount.*900,000/);
  await user.click(bank);
  const terms = within(bank.closest("details")!);
  expect(terms.getByText(/8,800/)).toBeTruthy();
  expect(terms.getByText(/1 May 2026/)).toBeTruthy();
  expect(terms.getByText(/1 May 2036/)).toBeTruthy();
  const other = loans.getByText(/Loan.*Original amount.*110,000/);
  await user.click(other);
  expect(within(other.closest("details")!).queryByText("Monthly payment")).toBeNull();
  expect(loans.queryByRole("button")).toBeNull();
});
