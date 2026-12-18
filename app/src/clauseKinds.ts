import type { FmDate } from "./types";

/** The kinds of contract clauses whose condition is a percentage. */
export const PERCENT_CLAUSES: ReadonlySet<number> = new Set([3, 4, 5, 8, 9, 14, 15, 20, 21, 24]);

/** The release clauses whose condition is when they run out: days after the contract's start date. */
export const RELEASE_CLAUSES: ReadonlySet<number> = new Set([0, 16, 17, 18, 27, 31]);

/** The two kinds the game only keeps a day for, counted the same way; what they are for is not known. */
export const DATED_CLAUSES: ReadonlySet<number> = new Set([58, 59]);

/** Whether the condition of a clause of `kind` is the day it runs out. */
export const runsOut = (kind: number): boolean => RELEASE_CLAUSES.has(kind) || DATED_CLAUSES.has(kind);

/** The condition that means a clause has none. */
export const NO_CONDITION = 0xffff;

/** The kinds the editor adds, an amount and nothing else: match `addable` in clauses.rs. */
export const ADDABLE_CLAUSES: readonly number[] = [0, 16, 17, 18, 27, 31, 1, 55, 2, 32, 33, 34, 39, 38, 37];

const DAY = 86_400_000;
const utc = (date: FmDate) => Date.UTC(date.year, date.month - 1, date.day);

/** The day a clause runs out; null for other kinds, a clause that does not run out, or no start date. */
export function clauseExpiry(kind: number, condition: number | null, start: FmDate | null): FmDate | null {
  if (!runsOut(kind) || condition === null || condition >= 0x8000 || start === null) return null;
  const day = new Date(utc(start) + condition * DAY);
  return { year: day.getUTCFullYear(), month: day.getUTCMonth() + 1, day: day.getUTCDate() };
}

/** Days from `start` to `date`. */
export const daysBetween = (start: FmDate, date: FmDate): number => Math.round((utc(date) - utc(start)) / DAY);

/** Match the guarded contract operations in clauses.rs. */
export function editableClause(kind: number): boolean {
  return (kind >= 0 && kind <= 34) || (kind >= 37 && kind <= 41) || kind === 55;
}

export function conditionMaximum(kind: number): number | null {
  if (PERCENT_CLAUSES.has(kind)) return 100;
  if (kind === 22) return 3;
  return [10, 11, 13, 19, 40, 41].includes(kind) ? 1_000 : null;
}
