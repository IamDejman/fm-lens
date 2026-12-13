/** The kinds of contract clauses whose condition is a percentage. */
export const PERCENT_CLAUSES: ReadonlySet<number> = new Set([3, 4, 5, 8, 9, 14, 15, 20, 21, 24]);

/** The release clauses, whose condition the game keeps for a reason not yet known: it is not shown. */
export const RELEASE_CLAUSES: ReadonlySet<number> = new Set([0, 16, 17, 18, 27, 31]);

/** Match the guarded contract operations in clauses.rs. */
export function editableClause(kind: number): boolean {
  return (kind >= 0 && kind <= 34) || (kind >= 37 && kind <= 41) || kind === 55;
}

export function conditionMaximum(kind: number): number | null {
  if (PERCENT_CLAUSES.has(kind)) return 100;
  if (kind === 22) return 3;
  return [10, 11, 13, 19, 40, 41].includes(kind) ? 1_000 : null;
}
