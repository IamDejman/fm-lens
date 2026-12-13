import { expect, test } from "vitest";
import { render, screen } from "@testing-library/react";
import { LoanFacts } from "../src/LoanFacts";
import type { LoanAgreement } from "../src/types";

const terms: LoanAgreement = {
  monthlyPlaying: 7725, monthlyUnused: 15450, position: "aml", role: 104,
  recall: true, cups: true, againstParent: true, againstReserves: false,
  barredAgainstParentInCups: true, cannotTerminate: false,
  condition: { kind: "matches", required: 10, played: 16 },
};

test("shows loan costs, match progress and role without adding edit controls", () => {
  render(<dl><LoanFacts agreement={terms} /></dl>);
  expect(screen.getByText("After 10 matches (16 played)")).toBeTruthy();
  expect(screen.getByText("Winger")).toBeTruthy();
  expect(screen.getByText(/7,725/)).toBeTruthy();
  expect(screen.getByText(/15,450/)).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
});

test("unresolved competitions and unknown roles stay unnamed", () => {
  const view = (name: string | null) => (
    <dl><LoanFacts agreement={{ ...terms, role: 999, condition: { kind: "qualify", competition: { name } } }} /></dl>
  );
  const { rerender } = render(view(null));
  expect(screen.queryByText("Fee condition")).toBeNull();
  expect(screen.queryByText("Preferred role")).toBeNull();
  rerender(view("Europa League"));
  expect(screen.getByText("Qualify for Europa League")).toBeTruthy();
});

test("unverified rules are omitted while known negative rules remain visible", () => {
  render(<dl><LoanFacts agreement={{
    ...terms, recall: null, cups: null, againstParent: null, barredAgainstParentInCups: null,
    againstReserves: true, cannotTerminate: false,
  }} /></dl>);
  expect(screen.getAllByText("No")).toHaveLength(1);
  expect(screen.getAllByText("Yes")).toHaveLength(1);
});
